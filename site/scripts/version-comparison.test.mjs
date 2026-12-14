import test from 'node:test';
import assert from 'node:assert/strict';
import { mkdtempSync, writeFileSync, rmSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { readComparison } from './version-comparison.mjs';

test('version navigation and JSON downloads cover the complete pinned patch', () => {
  const report = readComparison('../migration/ocsf-1.10.0/comparison');
  assert.equal(report.pair, 'ocsf-1.9.0-to-1.10.0');
  assert.equal(report.manifest.total, 1369);
  const changes = report.bySection.flatMap(section => section.changes);
  assert.equal(new Set(changes.map(row => row.id)).size, report.manifest.total);
  assert.equal(report.bySection.flatMap(s => s.groups.flatMap(g => g.changes)).length, changes.length);
  for (const [file, bytes] of report.files) {
    assert.equal(bytes, readFileSync('../migration/ocsf-1.10.0/comparison/' + file, 'utf8'));
  }
  assert.equal(report.bySection.find(s => s.key === 'observables').changes.length, 3);
});

test('refuses traversal, duplicate pointers, incorrect totals and missing before/after values', () => {
  const tmp = mkdtempSync(join(process.env.ECSPECT_TEST_RUN, 'version-comparison-'));
  try {
    const manifest = { format_version: 1, from_version: '1.9.0', to_version: '1.10.0',
      before_sha256: 'a'.repeat(64), after_sha256: 'b'.repeat(64), total: 1,
      sections: { classes: { total: 1, ops: { add: 1, remove: 0, replace: 0 }, kinds: {schema: 1, editorial: 0}, files: ['classes-0001.json'] } } };
    const save = (name, value) => writeFileSync(join(tmp,name), JSON.stringify(value));
    const valid = { op: 'add', kind: 'schema', path: '/classes/new', after: null };
    save('manifest.json',manifest);save('classes-0001.json',[valid]);
    assert.equal(readComparison(tmp).bySection[0].changes[0].after, null);
    save('classes-0001.json',[valid,valid]);assert.throws(() => readComparison(tmp),/change/);
    save('classes-0001.json',[{ ...valid, op: 'replace' }]);assert.throws(() => readComparison(tmp),/change/);
    save('classes-0001.json',[{ ...valid, kind: 'editorial' }]);assert.throws(() => readComparison(tmp),/counts/);
    manifest.sections.classes.files = ['../classes-0001.json'];save('manifest.json',manifest);
    assert.throws(() => readComparison(tmp),/filename/);
  } finally { rmSync(tmp,{recursive: true,force: true}); }
});
