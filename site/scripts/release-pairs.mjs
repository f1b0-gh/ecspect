import {readFileSync} from 'node:fs';
import {resolve} from 'node:path';

export const isVersion = value => typeof value === 'string' && /^\d+\.\d+\.\d+(?:-[a-zA-Z0-9.-]+)?$/.test(value);

/** @returns {{from_version:string,to_version:string,pair:string,directory:string,mapping_review_sha256:string|null,mapping_exclusions_sha256:string|null}[]} */
export function readPairRegistry(file, migrationRoot) {
  const {format_version, pairs} = JSON.parse(readFileSync(file, 'utf8'));
  if (format_version !== 1 || !Array.isArray(pairs) || !pairs.length) throw new Error('Empty or unsupported OCSF pair registry');
  const directories = new Set();
  const ids = new Set();
  return pairs.map(({from_version, to_version, directory, mapping_review_sha256 = null, mapping_exclusions_sha256 = null}) => {
    if (!isVersion(from_version) || !isVersion(to_version) || from_version === to_version) throw new Error('Invalid comparison versions');
    if (typeof directory !== 'string' || !/^[a-zA-Z0-9][a-zA-Z0-9._-]*$/.test(directory) || directories.has(directory)) throw new Error('Invalid comparison directory: ' + directory);
    const pair = `ocsf-${from_version}-to-${to_version}`;
    if (ids.has(pair)) throw new Error('Repeated comparison pair: ' + pair);
    ids.add(pair);
    if (mapping_review_sha256 !== null &&
        (typeof mapping_review_sha256 !== 'string' || !/^[0-9a-f]{64}$/.test(mapping_review_sha256))) {
      throw new Error('Invalid mapping review digest: ' + pair);
    }
    if (mapping_exclusions_sha256 !== null &&
        (typeof mapping_exclusions_sha256 !== 'string' || !/^[a-f0-9]{64}$/.test(mapping_exclusions_sha256))) {
      throw new Error('Invalid mapping exclusions digest: ' + pair);
    }
    directories.add(directory);
    return {from_version, to_version, pair, directory:resolve(migrationRoot,directory),mapping_review_sha256,mapping_exclusions_sha256};
  });
}
let cache;
export const registeredPairs = () => cache ??= readPairRegistry(resolve('ocsf-comparisons.json'),resolve('../migration'));
