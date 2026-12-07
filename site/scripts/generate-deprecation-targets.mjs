import { createHash } from 'node:crypto';
import { mkdtempSync, readFileSync, renameSync, rmSync, writeFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { pathToFileURL } from 'node:url';

export const sha256 = value => createHash('sha256').update(value).digest('hex');
export const pointerSegments = pointer => {
  if (typeof pointer !== 'string' || !pointer.startsWith('/') || /~(?![01])/.test(pointer)) throw new Error('Invalid JSON pointer: ' + pointer);
  return pointer.slice(1).split('/').map(part => part.replaceAll('~1', '/').replaceAll('~0', '~'));
};

function valueAt(schema, pointer) {
  let value = schema;
  for (const key of pointerSegments(pointer)) {
    if (!value || typeof value !== 'object' || !Object.hasOwn(value, key) || Array.isArray(value) && !/^(?:0|[1-9]\d*)$/.test(key)) throw new Error('Missing compiled pointer: ' + pointer);
    value = value[key];
  }
  return value;
}

function canonical(value) {
  return JSON.stringify(value, (_, item) => {
    if (Number.isInteger(item) && !Number.isSafeInteger(item)) throw new Error('Compiled target contains an integer outside the exact JavaScript range');
    return item && typeof item === 'object' && !Array.isArray(item)
      ? Object.fromEntries(Object.keys(item).sort().map(key => [key, item[key]])) : item;
  });
}

export function projectTargets(manifest, schemas, digests) {
  const values = new Map();
  const releases = {};
  for (const [index, side] of ['before', 'after'].entries()) {
    const pointers = new Set();
    for (const entry of manifest.entries) {
      for (const target of entry[side + '_successors']) if (target.pointer !== null) pointers.add(target.pointer);
      if (side === 'before' && entry.prior_dictionary_pointer) pointers.add(entry.prior_dictionary_pointer);
    }
    const targets = {};
    for (const pointer of [...pointers].sort()) {
      const serialized = canonical(valueAt(schemas[index], pointer));
      const hash = sha256(serialized);
      values.set(hash, JSON.parse(serialized));
      targets[pointer] = hash;
    }
    releases[manifest[side + '_version']] = { compiled_sha256: digests[index], targets };
  }
  return { format_version: 1, releases, values: Object.fromEntries([...values].sort(([a],[b]) => a.localeCompare(b))) };
}

if (process.argv[1] && import.meta.url === pathToFileURL(resolve(process.argv[1])).href) {
  const [before, after, manifestFile, pinsFile, output] = process.argv.slice(2);
  if (!output) throw new Error('Usage: node generate-deprecation-targets.mjs BEFORE AFTER DEPRECATIONS RELEASE_PINS OUTPUT');
  const manifest = JSON.parse(readFileSync(manifestFile, 'utf8'));
  const pins = JSON.parse(readFileSync(pinsFile, 'utf8'));
  const digests = [];
  const schemas = [before, after].map((file, i) => {
    const version = i === 0 ? manifest.before_version : manifest.after_version;
    const bytes = readFileSync(file);
    const digest = sha256(bytes);
    const schema = JSON.parse(bytes.toString('utf8'));
    if (digest !== pins.releases[version]?.compiled_sha256 || schema.version !== version) throw new Error('Compiled schema differs from release ' + version);
    digests.push(digest);
    return schema;
  });
  const bytes = JSON.stringify(projectTargets(manifest, schemas, digests)) + '\n';
  const temporary = mkdtempSync(join(dirname(resolve(output)), '.deprecation-targets-'));
  try {
    const staged = join(temporary, 'targets.json');
    writeFileSync(staged, bytes);
    renameSync(staged, output);
  } finally { rmSync(temporary, {recursive:true,force:true}); }
}
