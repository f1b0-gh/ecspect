import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { registeredPairs } from './release-pairs.mjs';

export function mappingScope(pairs = registeredPairs()) {
  const versions = new Map();
  for (const pair of pairs) {
    if (!pair.mapping_exclusions_sha256) continue;
    const bytes = readFileSync(join(pair.directory, 'mapping-exclusions.json'));
    if (createHash('sha256').update(bytes).digest('hex') !== pair.mapping_exclusions_sha256) {
      throw new Error('Mapping exclusions differ from their registered digest for ' + pair.pair);
    }
    const report = JSON.parse(bytes);
    if (report.format_version !== 2 || !/^[a-f0-9]{40}$/.test(report.native_commit)) {
      throw new Error('Unsupported mapping exclusions report for ' + pair.pair);
    }
    for (const version of [pair.from_version,pair.to_version]) {
      const row = report.releases[version];
      if (!row || !/^[a-f0-9]{64}$/.test(row.field_csv_sha256)) throw new Error('Missing CSV evidence for ' + version);
      if (!row.mapped_attributes || !Object.values(row.mapped_attributes).every(count => Number.isSafeInteger(count) && count > 0) ||
          Object.keys(row.owners).some(key => Object.hasOwn(row.mapped_attributes,key))) {
        throw new Error('Invalid mapped attribute evidence for ' + version);
      }
      const prior = versions.get(version);
      if (prior && (JSON.stringify(prior.owners) !== JSON.stringify(row.owners) || JSON.stringify(prior.mapped) !== JSON.stringify(row.mapped_attributes))) {
        throw new Error('Inconsistent whole-owner mapping scope for ' + version);
      }
      versions.set(version,{owners:row.owners, mapped:row.mapped_attributes, exampleRow:row.authentication_ip_example, nativeCommit:report.native_commit});
    }
  }
  return versions;
}
