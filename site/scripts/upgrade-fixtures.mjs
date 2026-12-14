import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import { join, relative, resolve } from 'node:path';
import { loadDeprecationHistory } from './deprecations.mjs';
import { registeredPairs } from './release-pairs.mjs';
import { mappingScope } from './schema-mapping-scope.mjs';
import { officialReferences } from './schema-dictionary.mjs';
import { loadComparisons } from './version-comparison.mjs';

// Run from site/ so these readers validate the same history the renderer will load.
const root = resolve('..');
const files = new Map();
function record(path, pin) {
  const name = relative(root, path);
  const digest = createHash('sha256').update(readFileSync(path)).digest('hex');
  if (pin !== undefined && digest !== pin) throw new Error('Fixture digest differs: ' + name);
  files.set(name, digest);
}

record(resolve('ocsf-comparisons.json'));
const pairs = registeredPairs();
const comparisons = loadComparisons(pairs);
loadDeprecationHistory(pairs);
mappingScope(pairs);
for (const [index, pair] of pairs.entries()) {
  if (pair.mapping_exclusions_sha256) {
    record(join(pair.directory, 'mapping-exclusions.json'), pair.mapping_exclusions_sha256);
  }
  for (const file of comparisons[index].files.keys()) {
    const directory = file === 'mapping-review.json' ? pair.directory : join(pair.directory, 'comparison');
    record(join(directory, file));
  }
  for (const file of ['ocsf-versions.json', 'deprecations.json', 'deprecation-targets.json']) {
    record(join(pair.directory, file));
  }
}
for (const [version, digest] of officialReferences()) {
  record(join(root, 'reference', 'ocsf', version + '.ncl'), digest);
}
process.stdout.write(JSON.stringify(Object.fromEntries(files)));
