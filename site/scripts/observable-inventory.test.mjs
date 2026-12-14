import test from 'node:test';
import assert from 'node:assert/strict';
import { prepareInventory } from './inventory-pages.mjs';

for (const route of ['observables/', 'observables-ocsf/']) {
  test(`${route} preserves all rows, descriptions and links across bounded pages`, async () => {
    for (const base of ['/', '/ecspect/']) {
      const input = { title: 'Observables', url: `${base}${route}`, sourceUrl: `${base}okf/${route.slice(0, -1)}.md`,
        body: '# Observables\n\nSource : Nickel. Aucune conversion certifiée.\n\n' +
          '| Observable | Champs | Description |\n| --- | --- | --- |\n' +
          Array.from({ length: 61 }, (_, i) =>
            `| [recipe-${i}](${base}observables/recipe-${i}/) | source.field_${i} | Description Ω ${i} |`).join('\n') +
          '\n\nConditions et provenance conservées.\n' };
      const before = JSON.stringify(input);
      const result = await prepareInventory(input, { base });
      assert.ok(result, 'observable inventory must use bounded rendering');
      assert.deepEqual(result.pages.map(page => page.count), [50, 11]);
      assert.equal(result.search.length, 61);
      for (let i = 0; i < 61; i++) {
        const page = result.pages[Math.floor(i / 50)];
        assert.equal(result.search[i].label, `recipe-${i}`);
        assert.equal(result.search[i].href, `${page.url}#entry-${i}`);
        assert.ok(result.search[i].text.includes(`source.field_${i}`));
        assert.ok(result.search[i].text.includes(`Description Ω ${i}`));
        assert.ok(page.html.includes(`href="${base}observables/recipe-${i}/"`));
      }
      for (const page of result.pages) {
        assert.ok(page.html.includes('Aucune conversion certifiée.'));
        assert.ok(page.html.includes('Conditions et provenance conservées.'));
      }
      assert.equal(JSON.stringify(input), before);
    }
  });
}

test('the native no-observables notice remains an ordinary unfragmented page', async () => {
  const document = { url: '/observables/', body: '# Observables\n\nAucune déclaration d’observable dans ce catalogue.\n' };
  assert.equal(await prepareInventory(document, { base: '/' }), null);
});

test('observable inventory with two tables is refused instead of losing one', async () => {
  const document = { url: '/observables/', body: '# Observables\n\n| A |\n| --- |\n| a |\n\n| B |\n| --- |\n| b |\n' };
  await assert.rejects(prepareInventory(document, { base: '/' }), /one inventory table/);
});

test('recipe and OCSF type details keep their complete conditions', async () => {
  for (const url of ['/observables/cve-id/', '/ocsf-observables/1/']) {
    assert.equal(await prepareInventory({ url, body: '# Conditions\n\n| A |\n| --- |\n| B |\n' }, { base: '/' }), null);
  }
});
