import assert from 'node:assert/strict';
import test from 'node:test';
import { pathToFileURL } from 'node:url';
const moduleUrl = process.env.ECSPECT_INVENTORY_MODULE
  ? pathToFileURL(process.env.ECSPECT_INVENTORY_MODULE).href : new URL('./inventory-pages.mjs', import.meta.url).href;
const { prepareInventory } = await import(moduleUrl);

test('source downloads are paginated without losing files, hashes or deployment prefixes', async () => {
  for (const base of ['/', '/ecspect/']) {
    const names = Array.from({length:121}, (_,i) => `catalogue/module_${i}.ncl`);
    const rows = names.map((name,i) => `| [${name.replaceAll('_','&#95;')}](${base}raw/sources/${name}) | \`${String(i).padStart(64,'0')}\` |`);
    const document = {url:`${base}sources/`, sourceUrl:`${base}raw/sources.md`, title:'Sources et exports',
      body:'# Sources et exports\n\nLes imports restent nécessaires.\n\n| Source Nickel | SHA-256 |\n| --- | --- |\n'+rows.join('\n')+'\n'};
    const result = await prepareInventory(document, {base});
    assert.ok(result, 'source inventory bypasses bounded loading');
    assert.deepEqual(result.pages.map(page => page.count), [50,50,21]);
    assert.deepEqual(result.search.map(row => row.label), names);
    assert.equal(result.pages.reduce((total,page) => total + (page.html.match(/<tr id="entry-/g)?.length ?? 0),0),121);
    for (const [i,page] of result.pages.entries()) {
      assert.equal(page.url,i ? `${base}sources/page/${i+1}/` : `${base}sources/`);
      assert.ok(page.html.includes('Les imports restent nécessaires.'));
      assert.ok(page.html.includes(`${base}raw/sources/catalogue/module_${i*50}.ncl`));
      assert.ok(page.html.includes(String(i*50).padStart(64,'0')));
    }
    assert.ok(!result.pages[0].html.includes('module_50.ncl'), 'first page contains deferred downloads');
    assert.equal(result.search[120].href,`${base}sources/page/3/#entry-120`);
    assert.equal(await prepareInventory({...document,url:`${base}sources/module.ncl/`},{base}),null,
      'an individual source must not become an inventory');
  }
});
