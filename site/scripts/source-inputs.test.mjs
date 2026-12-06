import test from 'node:test';
import { fileURLToPath } from 'node:url';
import assert from 'node:assert/strict';
import { mkdtempSync, mkdirSync, writeFileSync, rmSync, symlinkSync } from 'node:fs';
import { join } from 'node:path';
import { createHash } from 'node:crypto';
import { spawnSync } from 'node:child_process';
const inputModule = process.env.ECSPECT_INPUT_MODULE || fileURLToPath(new URL('./inputs.mjs', import.meta.url));
const hash = bytes => createHash('sha256').update(bytes).digest('hex');
const order = (a,b) => Buffer.compare(Buffer.from(a),Buffer.from(b));
function fixture(action) {
  const root=mkdtempSync(join(process.env.ECSPECT_TEST_RUN,'source-input-'));
  try {
    const inputs={'catalogue/object.ncl':'{large=9007199254740993,value=import "shared.ncl"}\n',
                  'catalogue/shared.ncl':'{value=42}\n','catalogue/é.ncl':'{text="é"}\n'};
    const sources=Object.fromEntries(Object.entries(inputs).sort(([a],[b])=>order(a,b)).map(([name,raw])=>[name,hash(raw)]));
    const files={'index.md':hash('# Catalogue\n')};
    mkdirSync(join(root,'knowledge/sources/catalogue'),{recursive:true});
    writeFileSync(join(root,'knowledge/index.md'),'# Catalogue\n');
    for(const [name,raw] of Object.entries(inputs)){
      writeFileSync(join(root,'knowledge/sources',name),raw);files['sources/'+name]=hash(raw);
    }
    const receipt={format_version:2,source_sha256:hash(JSON.stringify(sources)),source_files:3,
      source_bytes:Object.values(inputs).reduce((sum,raw)=>sum+Buffer.byteLength(raw),0),
      pages:1,files,summary:{semantic_equivalence:'not_certified'}};
    const save=()=>writeFileSync(join(root,'export.json'),JSON.stringify(receipt));save();
    const run=()=>spawnSync(process.execPath,[inputModule],
      {env:{...process.env,ECSPECT_SITE_EXPORT:root},encoding:'utf8'});
    action({root,receipt,save,run});
  } finally {rmSync(root,{recursive:true,force:true});}
}
test('accepts byte-exact assets with separate page count and UTF-8 snapshot identity',()=>fixture(({run})=>{
  const result=run();assert.equal(result.status,0,result.stderr);
}));
test('refuses altered, omitted and undeclared source assets',()=>{
  for(const mode of ['changed','missing','added'])fixture(({root,run})=>{
    const path=join(root,'knowledge/sources/catalogue/shared.ncl');
    if(mode==='changed')writeFileSync(path,'{value=43}\n');
    if(mode==='missing')rmSync(path);
    if(mode==='added')writeFileSync(join(root,'knowledge/sources/catalogue/unlisted.ncl'),'null');
    assert.notEqual(run().status,0,mode);
  });
});
test('refuses a false snapshot digest even when individual assets have valid hashes',()=>fixture(({receipt,save,run})=>{
  receipt.source_sha256='b'.repeat(64);save();assert.notEqual(run().status,0);
}));
test('refuses inaccurate page, source and byte counts',()=>{
  for(const [key,value] of [['pages',4],['source_files',2],['source_bytes',0],['source_bytes',1.5]])
    fixture(({receipt,save,run})=>{receipt[key]=value;save();assert.notEqual(run().status,0,key);});
});
test('refuses hidden sources and symlinks that Astrok would omit',()=>{
  for(const mode of ['hidden','symlink'])fixture(({root,receipt,save,run})=>{
    const dir=join(root,'knowledge/sources/catalogue');
    if(mode==='symlink')symlinkSync('shared.ncl',join(dir,'alias.ncl'));
    else {
      const raw='{}';writeFileSync(join(dir,'.hidden.ncl'),raw);
      receipt.files['sources/catalogue/.hidden.ncl']=hash(raw);receipt.source_files++;receipt.source_bytes+=raw.length;save();
    }
    assert.notEqual(run().status,0,mode);
  });
});
test('accepts a retained version-1 preview without inventing source downloads',()=>fixture(({root,receipt,save,run})=>{
  rmSync(join(root,'knowledge/sources'),{recursive:true});receipt.format_version=1;
  receipt.files={'index.md':receipt.files['index.md']};delete receipt.source_files;delete receipt.source_bytes;save();
  const result=run();assert.equal(result.status,0,result.stderr);
}));
