import test from 'node:test';
import assert from 'node:assert/strict';
import { prepareInventory } from './inventory-pages.mjs';

test('correspondence inventory paginates all review and verified links without loading detail metadata', async () => {
  for (const base of ['/', '/ecspect/']) {
    const body = '# Correspondances\n\nSens non certifié ; conditions dans les fiches.\n\n| Correspondance | Source | Cible | État |\n| --- | --- | --- | --- |\n' +
      Array.from({length:121}, (_, id) => `| [${id}](correspondences/rows/${id}.md) | source.${id} | target.${id} | ${id === 120 ? 'À revoir' : 'Chemin vérifié'} |`).join('\n');
    const result = await prepareInventory({title:'Correspondances',url:`${base}correspondences/`,sourceUrl:`${base}okf/correspondences.md`,body}, {base});
    assert.ok(result, 'correspondence table must use bounded inventory presentation');
    assert.deepEqual(result.pages.map(page => page.count), [50,50,21]);
    assert.equal(result.search.length, 121);
    assert.ok(result.pages[2].html.includes('À revoir'));
    assert.ok(!result.pages[0].html.includes('source.120'));
    assert.ok(result.pages.every(page => !page.html.includes('source_identities')));
    assert.equal(result.search[120].label, '120');
  }
});
