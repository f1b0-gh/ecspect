import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import {isDeepStrictEqual} from 'node:util';
import {registeredPairs} from './release-pairs.mjs';
import { sha256, pointerSegments } from './generate-deprecation-targets.mjs';

/** @typedef {{since:string,message:string,superseded_by?:string[]}} Annotation */
/** @typedef {{reference:string,pointer:string|null}} Successor */
/** @typedef {'definition'|'attribute'|'enum'|'other'} Kind */
/** @typedef {'retained'|'changed'|'newly_deprecated'|'added_occurrence'|'annotation_lifted'|'item_removed'} Status */
/** @typedef {{pointer:string,id:string,kind:Kind,status:Status,history:{from:string,to:string,pair:string,status:Status,prior_dictionary_pointer?:string}[],annotation:Annotation|null,successors:Successor[],prior_dictionary_pointer?:string}} Occurrence */
/** @typedef {{pointer:string,id:string,value:unknown,digest:string}} Target */
/** @typedef {{version:string,other:string,neighbors:string[],pair:string,compiled_sha256:string,active:Occurrence[],entries:Map<string,Occurrence>,owners:Map<string,Occurrence[]>,targets:Map<string,Target>}} Release */
export const kindLabels = {definition:'Definition', attribute:'Attribute', enum:'Enum value', other:'Other schema item'};
export const statusLabels = {retained:'Retained annotation',changed:'Changed annotation',newly_deprecated:'Newly deprecated',
  added_occurrence:'New occurrence of an existing deprecation',annotation_lifted:'Deprecation annotation lifted',item_removed:'Item removed'};
export const deprecationRoot = (base, version) => `${base}versions/ocsf-${version}/deprecations/`;
export const itemUrl = (base, version, pointer) => `${deprecationRoot(base,version)}items/${sha256(pointer)}/`;
export const targetUrl = (base, version, pointer) => `${deprecationRoot(base,version)}targets/${sha256(pointer)}/`;
export const manifestPath = 'versions/deprecations.json';
export const pageSize = 40;
export const pageUrl = (root, page) => page === 1 ? root : `${root}page/${page}/`;
export const successorMessage = annotation => !Object.hasOwn(annotation, 'superseded_by') ? 'The source does not specify a successor.'
  : annotation.superseded_by.length === 0 ? 'The source explicitly lists no successor.' : undefined;
/** @param {string} message @returns {{code?:string,text?:string}[]} */
export const messageParts = message => message.split(/(<code>[\s\S]*?<\/code>)/).filter(Boolean).map(part =>
  part.startsWith('<code>') && part.endsWith('</code>') ? {code:part.slice(6,-7)} : {text:part});

/** @returns {{raw:string, before:string, after:string, releases:Release[], release:(version:string)=>Release}} */
export function readDeprecations(root = registeredPairs().at(-1).directory) {
  const raw = readFileSync(join(root,'deprecations.json'),'utf8');
  const manifest = JSON.parse(raw);
  const projected = JSON.parse(readFileSync(join(root,'deprecation-targets.json'),'utf8'));
  const pins = JSON.parse(readFileSync(join(root,'ocsf-versions.json'),'utf8'));
  if (manifest.format_version !== 1 || projected.format_version !== 1) throw new Error('Unsupported deprecation sources');
  const versions = [manifest.before_version,manifest.after_version];
  const pair = `ocsf-${versions[0]}-to-${versions[1]}`;
  const statusCounts = new Map();
  const releases = versions.map((version, index) => {
    const side = index === 0 ? 'before' : 'after';
    const projection = projected.releases[version];
    if (!projection || projection.compiled_sha256 !== pins.releases[version]?.compiled_sha256) throw new Error('Deprecation target source differs: ' + version);
    const targets = new Map();
    for (const [pointer, digest] of Object.entries(projection.targets)) {
      pointerSegments(pointer);
      const value = projected.values[digest];
      if (!Object.hasOwn(projected.values,digest) || sha256(JSON.stringify(value)) !== digest) throw new Error('Changed deprecation target: ' + pointer);
      targets.set(pointer, {pointer, id:sha256(pointer), value, digest});
    }
    const entries = new Map();
    const owners = new Map();
    const active = [];
    for (const item of manifest.entries) {
      const segments = pointerSegments(item.pointer);
      if (entries.has(item.pointer) || !Object.hasOwn(kindLabels,item.kind) || !Object.hasOwn(statusLabels,item.status)) throw new Error('Invalid deprecation item: ' + item.pointer);
      if (index === 0) statusCounts.set(item.status,(statusCounts.get(item.status) || 0) + 1);
      const annotation = item[side];
      const successors = item[side + '_successors'];
      const refs = annotation?.superseded_by;
      if (annotation !== null && (typeof annotation?.since !== 'string' || typeof annotation?.message !== 'string') ||
          refs !== undefined && (!Array.isArray(refs) || refs.some(ref => typeof ref !== 'string')) ||
          !Array.isArray(successors) || successors.length !== (refs?.length ?? 0) ||
          successors.some((s,i) => s.reference !== refs[i] || s.pointer !== null && !targets.has(s.pointer))) throw new Error('Invalid deprecation annotation or successor: ' + item.pointer);
      const entry = {pointer:item.pointer, id:sha256(item.pointer), kind:item.kind, status:item.status,
        history:[{from:versions[0],to:versions[1],pair,status:item.status,prior_dictionary_pointer:item.prior_dictionary_pointer}],
        annotation, successors, prior_dictionary_pointer:item.prior_dictionary_pointer};
      entries.set(entry.pointer,entry);
      if (annotation === null) continue;
      active.push(entry);
      if (['classes','objects'].includes(segments[0]) && segments.length >= 2) {
        const owner = segments[0] + '/' + segments[1];
        if (!owners.has(owner)) owners.set(owner,[]);
        owners.get(owner).push(entry);
      }
    }
    if (active.length !== manifest.summary[side]) throw new Error('Deprecation total differs: ' + version);
    return {version, pair, neighbors:[versions[1-index]], other:versions[1-index], compiled_sha256:projection.compiled_sha256, active, entries, targets, owners};
  });
  for (const item of manifest.entries) {
    if (item.prior_dictionary_pointer && !releases[0].entries.get(item.prior_dictionary_pointer)?.annotation) throw new Error('Missing historical dictionary deprecation: ' + item.pointer);
  }
  for (const status of new Set([...statusCounts.keys(),...Object.keys(manifest.summary.by_status)])) {
    if ((statusCounts.get(status) ?? 0) !== (manifest.summary.by_status[status] ?? 0)) throw new Error('Deprecation status count differs: ' + status);
  }
  return {raw, before:manifest.before_version, after:manifest.after_version, releases, release(version) {
    const release = releases.find(r => r.version === version);
    if (!release) throw new Error('Unknown OCSF deprecation release: ' + version);
    return release;
  }};
}

/** @param {ReturnType<typeof registeredPairs>} pairs @returns {{raw:string,before:string,after:string,reports:{pair:string,raw:string}[],releases:Release[],release:(version:string)=>Release}} */
export function loadDeprecationHistory(pairs) {
  /** @type {Map<string,Release>} */
  const releases = new Map();
  const reports = pairs.map(({pair, directory, from_version, to_version}) => {
    const report = readDeprecations(directory);
    if (report.before !== from_version || report.after !== to_version) throw new Error('Registered pair differs from deprecation report: ' + pair);
    for (const incoming of report.releases) {
      const current = releases.get(incoming.version);
      if (!current) {
        releases.set(incoming.version, incoming);
        continue;
      }
      if (current.compiled_sha256 !== incoming.compiled_sha256 || current.active.length !== incoming.active.length)
        throw new Error('Conflicting deprecation release: ' + incoming.version);
      for (const entry of incoming.entries.values()) {
        const existing = current.entries.get(entry.pointer);
        if (!existing) {
          if (entry.annotation) throw new Error('Conflicting deprecation coverage: ' + entry.pointer);
          current.entries.set(entry.pointer,entry);
          continue;
        }
        if (existing.kind !== entry.kind || !isDeepStrictEqual(existing.annotation,entry.annotation) || !isDeepStrictEqual(existing.successors,entry.successors))
          throw new Error('Conflicting deprecation annotation: ' + entry.pointer);
        existing.history.push(...entry.history);
      }
      for (const [pointer,target] of incoming.targets) {
        if (current.targets.has(pointer) && current.targets.get(pointer).digest !== target.digest) throw new Error('Conflicting successor value: ' + pointer);
        current.targets.set(pointer,target);
      }
      if (!current.neighbors.includes(incoming.other)) current.neighbors.push(incoming.other);
    }
    return {pair, raw:report.raw};
  });
  return {raw:reports[0].raw, before:pairs[0].from_version, after:pairs[0].to_version, reports, releases:[...releases.values()], release(version) {
    const release = releases.get(version);
    if (!release) throw new Error('Unknown OCSF deprecation release: ' + version);
    return release;
  }};
}

/** @type {ReturnType<typeof loadDeprecationHistory> | undefined} */
let cache;
export const deprecations = () => cache ??= loadDeprecationHistory(registeredPairs());
export const pairManifest = pair => `versions/${pair}/deprecations.json`;

export function nativeOccurrences(base, url, version) {
  const owner = decodeURIComponent(url.slice(base.length).replace(/\/$/, ''));
  if (!version || !/^(?:classes|objects)\//.test(owner)) return [];
  return deprecations().releases.find(release => release.version === version)?.owners.get(owner) ?? [];
}

export function deprecationLinks(rows, base, version) {
  const links = new Map();
  for (const row of rows) {
    const parts = pointerSegments(row.pointer);
    if (parts[2] !== 'attributes' || !parts[3]) continue;
    if (!links.has(parts[3])) links.set(parts[3], []);
    const label = row.kind === 'enum' ? `Deprecated enum value ${parts.at(-1)}` : 'Deprecated attribute';
    links.get(parts[3]).push({href:itemUrl(base,version,row.pointer), label});
  }
  return links;
}

export function markDeprecatedRows() {
  return (tree, file) => {
    const links = file.data.astro?.frontmatter?.deprecationLinks;
    if (!links?.size) return;
    const text = node => node.type === 'text' ? node.value : (node.children ?? []).map(text).join('');
    function visit(node) {
      if (node.tagName === 'tr') {
        const field = node.children.find(cell => cell.tagName === 'td');
        if (!field) return;
        for (const link of links.get(text(field).trim()) ?? []) {
          field.children.push({type:'text',value:' '},{type:'element',tagName:'a',properties:{href:link.href, className:['deprecated-field']},
            children:[{type:'text',value:link.label}]});
        }
      } else for (const child of node.children ?? []) visit(child);
    }
    visit(tree);
  };
}
