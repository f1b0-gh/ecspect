import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import {registeredPairs, isVersion} from './release-pairs.mjs';
import { createHash } from 'node:crypto';

/** @typedef {'classes'|'objects'|'profiles'|'dictionary'|'categories'|'extensions'|'observables'|'metadata'} SectionKey */
/** @typedef {'add'|'remove'|'replace'} Operation */
/** @typedef {'editorial'|'schema'} ChangeKind */
/** @typedef {{path:string, op:Operation, kind:ChangeKind, before?:unknown, after?:unknown, id:string, definition:string, file:string}} Change */
/** @typedef {{pointer:string, label:string, id:string, file:string, changes:Change[]}} Definition */
/** @typedef {{total:number, ops:Record<Operation, number>, kinds:Record<ChangeKind, number>, files:string[]}} Summary */
/** @typedef {{key:SectionKey, info:Summary, groups:Definition[], changes:Change[]}} Section */
/** @typedef {{format_version:number, from_version:string, to_version:string, before_sha256:string, after_sha256:string, total:number, sections:Partial<Record<SectionKey,Summary>>}} Manifest */

/** @type {SectionKey[]} */
const sections = ['classes', 'objects', 'profiles', 'dictionary', 'categories', 'extensions', 'observables', 'metadata'];
const ops = ['add', 'remove', 'replace'];
const kinds = ['editorial', 'schema'];
const digest = value => createHash('sha256').update(value).digest('hex');
const segment = s => s.replaceAll('~1', '/').replaceAll('~0', '~');

function definitionFor(pointer) {
  const parts = pointer.slice(1).split('/');
  const definition = parts.slice(0, parts[0] === 'dictionary' && parts[1] === 'attributes' ? 3 : 2);
  return '/' + definition.join('/');
}

/** @returns {{manifest:Manifest, pair:string, bySection:Section[], files:Map<string,string>}} */
export function readComparison(root = join(registeredPairs().at(-1).directory, 'comparison')) {
  const files = new Map();
  function read(name) {
    const raw = readFileSync(join(root, name), 'utf8');
    files.set(name, raw);
    return JSON.parse(raw);
  }
  const manifest = read('manifest.json');
  if (manifest.format_version !== 1 || !isVersion(manifest.from_version) || !isVersion(manifest.to_version) ||
      ![manifest.before_sha256, manifest.after_sha256].every(s => typeof s === 'string' && /^[a-f0-9]{64}$/.test(s)) ||
      Object.keys(manifest.sections).some(key => !sections.includes(key))) throw new Error('Unsupported OCSF comparison manifest');
  const pair = `ocsf-${manifest.from_version}-to-${manifest.to_version}`;
  const seen = new Set();
  const bySection = [];
  for (const key of sections) {
    const info = manifest.sections[key] ?? { total: 0, ops: { add: 0, remove: 0, replace: 0 },
      kinds: { editorial: 0, schema: 0 }, files: [] };
    const groups = new Map();
    const changes = [];
    const counts = { add: 0, remove: 0, replace: 0, editorial: 0, schema: 0 };
    for (const file of info.files) {
      if (!new RegExp('^' + key + '-[0-9]{4}\\.json$').test(file) || files.has(file)) throw new Error('Invalid comparison filename: ' + file);
      const page = read(file);
      if (!Array.isArray(page) || !page.length || page.length > 100) throw new Error('Invalid comparison page: ' + file);
      for (const change of page) {
        const { path, op, kind } = change;
        if (typeof path !== 'string' || !path.startsWith('/') || /~(?![01])/.test(path) || seen.has(path) ||
            !ops.includes(op) || !kinds.includes(kind) || Object.hasOwn(change, 'before') !== (op !== 'add') ||
            Object.hasOwn(change, 'after') !== (op !== 'remove')) throw new Error('Invalid comparison change: ' + path);
        seen.add(path);
        counts[op]++;
        counts[kind]++;
        const pointer = definitionFor(path);
        if (!groups.has(pointer)) groups.set(pointer, {
          pointer, label: segment(pointer.split('/').at(-1)), id: digest(pointer), file, changes: [],
        });
        const group = groups.get(pointer);
        const row = { ...change, id: digest(path), definition: group.id, file };
        group.changes.push(row);
        changes.push(row);
      }
    }
    if (changes.length !== info.total || ops.some(op => info.ops[op] !== counts[op]) ||
        kinds.some(kind => info.kinds[kind] !== counts[kind])) throw new Error('Comparison counts disagree: ' + key);
    bySection.push({ key, info, groups: [...groups.values()], changes });
  }
  if (seen.size !== manifest.total) throw new Error('Comparison total disagrees with the section files');
  return { manifest, pair, bySection, files };
}

/** @param {ReturnType<typeof registeredPairs>} pairs @returns {ReturnType<typeof readComparison>[]} */
export function loadComparisons(pairs) {
  const digests = new Map();
  return pairs.map(({pair, directory, mapping_review_sha256}) => {
    const report = readComparison(join(directory,'comparison'));
    if (report.pair !== pair) throw new Error('Registered pair differs from comparison manifest: ' + pair);
    const {from_version, to_version, before_sha256, after_sha256} = report.manifest;
    for (const [version, digest] of [[from_version,before_sha256],[to_version,after_sha256]]) {
      if (digests.has(version) && digests.get(version) !== digest) throw new Error('Comparison source digest differs: ' + version);
      digests.set(version,digest);
    }
    if (mapping_review_sha256) {
      const file = 'mapping-review.json';
      const raw = readFileSync(join(directory, file), 'utf8');
      if (createHash('sha256').update(raw).digest('hex') !== mapping_review_sha256) {
        throw new Error('Mapping review digest differs: ' + pair);
      }
      if (JSON.parse(raw).ocsf_version !== to_version) throw new Error('Mapping review release differs: ' + pair);
      report.files.set(file, raw);
    }
    return report;
  });
}

/** @type {ReturnType<typeof readComparison>[] | undefined} */
let cached;
/** @returns {ReturnType<typeof readComparison>[]} */
export const comparisons = () => cached ??= loadComparisons(registeredPairs());
/** @param {string|undefined} [pair] @returns {ReturnType<typeof readComparison>} */
export function comparison(pair = comparisons().at(-1).pair) {
  const report = comparisons().find(item => item.pair === pair);
  if (!report) throw new Error('Unknown OCSF comparison: ' + pair);
  return report;
}

export const sectionNames = { classes: 'Classes', objects: 'Objects', profiles: 'Profiles', dictionary: 'Dictionary',
  categories: 'Categories', extensions: 'Extensions', observables: 'OCSF observables', metadata: 'Metadata' };
export const operationNames = { add: 'Addition', remove: 'Removal', replace: 'Replacement' };
export const kindNames = { schema: 'Schema', editorial: 'Editorial' };
