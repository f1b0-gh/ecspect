import test from 'node:test';
import assert from 'node:assert/strict';
import { mkdtempSync, mkdirSync, writeFileSync, rmSync } from 'node:fs';
import { join } from 'node:path';
import { createHash } from 'node:crypto';
import { spawnSync } from 'node:child_process';
test('refuses changed pages before rendering', () => {
  if (!process.env.ECSPECT_TEST_RUN) throw new Error('ECSPECT_TEST_RUN required');
  const root = mkdtempSync(join(process.env.ECSPECT_TEST_RUN, 'web-input-'));
  try {
    mkdirSync(join(root, 'knowledge'));
    const page = '# Catalogue\n\n- source\n';
    writeFileSync(join(root,'knowledge/index.md'), page);
    writeFileSync(join(root,'export.json'), JSON.stringify({format_version:1, source_sha256:'a'.repeat(64),pages:1,files:{'index.md':createHash('sha256').update(page).digest('hex')},summary:{semantic_equivalence:'not_certified'}}));
    const run = () => spawnSync(process.execPath, ['scripts/inputs.mjs'], {env:{...process.env,ECSPECT_SITE_EXPORT:root},encoding:'utf8'});
    assert.equal(run().status, 0);
    writeFileSync(join(root,'knowledge/index.md'), '# Changed\n<img src=x onerror=alert(1)>');
    assert.notEqual(run().status, 0);
  } finally { rmSync(root,{recursive:true,force:true}); }
});
