import test from 'node:test';
import assert from 'node:assert/strict';
import { prepareInventory } from './inventory-pages.mjs';

function document(count, base = '/ecspect/') {
  return { title: 'Champs ECSpect', url: `${base}targets/`, sourceUrl: `${base}okf/targets.md`,
    body: '# Champs ECSpect\n\nProvenance et limites conservées.\n\n| Champ | Type | Définition |\n| --- | --- | --- |\n' +
      Array.from({ length: count }, (_, i) => `| field.${i} | keyword | source.${i} |`).join('\n') +
      '\n\nValeur exacte : 18446744073709551615.\n' };
}

test('large inventories render bounded pages with every row accessible exactly once', async () => {
  const input = document(121);
  const original = JSON.stringify(input);
  const result = await prepareInventory(input, { base: '/ecspect/' });
  assert.equal(result.pages.length, 3);
  assert.deepEqual(result.pages.map(page => page.count), [50, 50, 21]);
  assert.deepEqual(result.pages.map(page => page.url),
    ['/ecspect/targets/', '/ecspect/targets/page/2/', '/ecspect/targets/page/3/']);
  assert.equal(result.search.length, 121);
  for (let i = 0; i < 121; i++) {
    const row = result.search[i];
    const page = result.pages[Math.floor(i / 50)];
    assert.equal(row.label, `field.${i}`);
    assert.equal(row.href, `${page.url}#entry-${i}`);
    assert.ok(page.html.includes(`id="entry-${i}"`));
  }
  assert.ok(!result.pages[0].html.includes('field.120'));
  for (const page of result.pages) {
    assert.ok(page.html.includes('Provenance et limites conservées.'));
    assert.ok(page.html.includes('18446744073709551615'));
    assert.equal(page.sourceUrl, input.sourceUrl);
  }
  assert.equal(JSON.stringify(input), original);
});

test('decoded search text and rendered values preserve escaping, Unicode and links', async () => {
  const input = document(0, '/');
  input.body = '# Champs\n\n| Champ | Définition |\n| --- | --- |\n' +
    '| process.parent&#95;pid | [Ω &amp; &lt;script&gt;](../objects/process/) |\n';
  const result = await prepareInventory(input, { base: '/' });
  assert.equal(result.search[0].label, 'process.parent_pid');
  assert.ok(result.search[0].text.includes('Ω & <script>'));
  assert.ok(result.pages[0].html.includes('href="../objects/process/"'));
  assert.ok(!result.pages[0].html.includes('<script>'));
});

test('detail pages and observable conditions are not split into independent rows', async () => {
  const input = document(121);
  input.url = '/ecspect/observables/cve-id/';
  assert.equal(await prepareInventory(input, { base: '/ecspect/' }), null);
});

test('empty and exactly full inventory pages keep their headings and source', async () => {
  for (const count of [0, 50]) {
    const result = await prepareInventory(document(count), { base: '/ecspect/' });
    assert.equal(result.pages.length, 1);
    assert.equal(result.pages[0].count, count);
    assert.equal(result.search.length, count);
    assert.ok(result.pages[0].html.includes('<th>Champ</th>'));
  }
});

test('unexpected inventory structures fail instead of dropping content', async () => {
  const input = document(1);
  input.body += '\n| Autre |\n| --- |\n| valeur |\n';
  await assert.rejects(prepareInventory(input, { base: '/ecspect/' }), /one inventory table/);
});

test('native inventory text retains exact punctuation in large table cells', async () => {
  const input = document(0, '/');
  const value = 'A. ' + 'lower '.repeat(70000) + '"exact"';
  input.body = '| Field | Source |\n| --- | --- |\n| source | ' + value + ' |\n';
  const result = await prepareInventory(input, {base:'/'});
  assert.equal(result.search[0].text, 'source ' + value);
  assert.ok(result.pages[0].html.includes(value));
});
