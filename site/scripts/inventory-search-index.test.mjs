import test from 'node:test';
import assert from 'node:assert/strict';
import { packInventoryIndex, inventoryEntries, searchInventoryIndex } from './inventory-search-index.mjs';

const root = '/ecspect/targets/';
function entries(count) {
  return Array.from({ length: count }, (_, i) => {
    const label = `event.ecspect.repeated.context.field_${i}`;
    return { label, text: `${label} keyword source Ω 18446744073709551615`,
      href: `${root}${i < 50 ? '' : `page/${Math.floor(i / 50) + 1}/`}#entry-${i}` };
  });
}

test('compact encoding preserves every label, searchable value and destination', () => {
  const original = entries(251);
  const packed = packInventoryIndex(original, root);
  const decoded = [...inventoryEntries(JSON.parse(JSON.stringify(packed)))];
  assert.deepEqual(decoded, original);
  assert.ok(Buffer.byteLength(JSON.stringify(packed)) < Buffer.byteLength(JSON.stringify(original)) / 2);
});

test('search counts the entire inventory but returns only the requested bounded page', () => {
  const original = entries(121);
  const index = packInventoryIndex(original, root);
  const result = searchInventoryIndex(index, ' KEYWORD ', 50);
  assert.equal(result.total, 121);
  assert.deepEqual(result.items, original.slice(50, 100));
  assert.deepEqual(searchInventoryIndex(index, 'field_120').items, [original[120]]);
  assert.equal(searchInventoryIndex(index, 'Ω 18446744073709551615').total, 121);
  assert.deepEqual(searchInventoryIndex(index, 'absent'), { total: 0, items: [] });
});

test('Unicode prefix boundaries, markup characters and empty inventories are lossless', () => {
  const original = entries(2);
  for (const [i, label] of ['😀.id', '😁.id'].entries()) {
    original[i].label = label;
    original[i].text = `${label} <script> & \\ exact`;
  }
  assert.deepEqual([...inventoryEntries(JSON.parse(JSON.stringify(packInventoryIndex(original, root))))], original);
  assert.deepEqual([...inventoryEntries(packInventoryIndex([], root))], []);
});

test('invalid and foreign routes cannot be introduced by packed metadata', () => {
  const original = entries(1);
  assert.throws(() => packInventoryIndex(original, '//foreign.example/'), /root/);
  assert.throws(() => packInventoryIndex([{ ...original[0], href: 'https://foreign.example/' }], root), /destination/);
  assert.throws(() => [...inventoryEntries({ version: 1, root, tails: [''], rows: [[99, 'bad', 0]] })], /prefix/);
  assert.throws(() => [...inventoryEntries({ version: 1, root, tails: [''], rows: [[0, 'bad', 2]] })], /tail/);
  assert.throws(() => searchInventoryIndex(packInventoryIndex(original, root), 'field', -1), /offset/);
});

test('large searches release the UI thread and abandon a superseded query', async () => {
  const { searchInventoryIndexAsync } = await import('./inventory-search-index.mjs');
  const index = packInventoryIndex(entries(16000), root);
  let current = true;
  const typing = new Promise(resolve => setTimeout(() => { current = false; resolve(); }, 0));
  const result = await searchInventoryIndexAsync(index, 'absent', 0, () => current);
  await typing;
  assert.equal(result, null);
  assert.deepEqual(await searchInventoryIndexAsync(index, 'field_12', 50, () => true),
    searchInventoryIndex(index, 'field_12', 50));
});

test('repeat searches preserve matches across cell boundaries and Unicode casing', () => {
  const rows = entries(2);
  rows[0] = { ...rows[0], label: 'ΟΣ', text: 'ΟΣ group' };
  rows[1] = { ...rows[1], label: 'x', text: 'xDelta' };
  const index = packInventoryIndex(rows, root);
  for (const term of ['ς g', 'group', 'xdelta', 'grou', 'absent']) {
    assert.deepEqual(searchInventoryIndex(index, term).items,
      rows.filter(row => row.text.toLocaleLowerCase().includes(term)));
  }
});

test('block boundaries never synthesize matches and embedded nulls remain searchable', async () => {
  const { searchInventoryIndexAsync } = await import('./inventory-search-index.mjs');
  const rows = entries(540);
  rows[237].text = rows[237].label + '\0literal';
  rows[238].text = rows[238].label + 'İΣΩ';
  const index = packInventoryIndex(rows, root);
  for (const term of ['\0literal', 'literal\0event', 'i\u0307σω', 'keyword', 'field_5', '', 'absent']) {
    const expected = rows.filter(row => row.text.toLocaleLowerCase().includes(term));
    const actual = await searchInventoryIndexAsync(index, term, 0, () => true);
    assert.deepEqual(actual, { total: expected.length, items: expected.slice(0, 50) });
  }
});

test('numbered mapping inventories preserve all terms, page anchors and older wire formats', async () => {
  const { inventorySize, searchInventoryIndexAsync } = await import('./inventory-search-index.mjs');
  const original = entries(1100).map((row, i) => ({
    ...row, label: String(i),
    text: `${i} class:évent.field_${i % 37} ecspect.target.項_${i % 11} ${i % 2 ? 'Sens à qualifier' : 'relève Ω'}`,
  }));
  const wire = JSON.parse(JSON.stringify(packInventoryIndex(original, root)));
  assert.equal(wire.version, 3);
  assert.equal(inventorySize(wire), original.length);
  assert.deepEqual([...inventoryEntries(wire)], original);
  for (const query of ['7 class:', 'FIELD_3 ECSPECT', 'qualifier', '項_1', 'absent']) {
    const expected = original.filter(r => r.text.toLocaleLowerCase().includes(query.toLocaleLowerCase()));
    assert.deepEqual(await searchInventoryIndexAsync(wire, query, 50, () => true),
      { total: expected.length, items: expected.slice(50, 100) });
  }
  assert.equal(packInventoryIndex([{ ...original[0], text: '0 unusual' }, ...original.slice(1)], root).version, 1);
  const broken = structuredClone(wire);
  for (const invalid of [-100000, null, false]) {
    broken.columns[0][9] = invalid;
    assert.throws(() => [...inventoryEntries(broken)], /reference/);
  }
});

test('version two mapping indexes remain readable after path component encoding', () => {
  const prior = { version: 2, root, terms: [[0, 'class:auth.x'], [0, 'ecs.x'], [0, 'À revoir']], columns: [[0], [0], [0]] };
  assert.deepEqual([...inventoryEntries(prior)], [{ label: '0', text: '0 class:auth.x ecs.x À revoir', href: root + '#entry-0' }]);
});

test('rejects a path reference to itself without walking an invalid tree', () => {
  const rows = entries(1100).map((row, i) => ({ ...row, label: String(i), text: i + ' class:α..port target.port verified' }));
  const index = JSON.parse(JSON.stringify(packInventoryIndex(rows, root)));
  assert.equal(index.version, 3);
  index.terms[0].parents[0] = 1;
  assert.throws(() => [...inventoryEntries(index)], /reference/);
});

test('field path dictionaries preserve original searchable tails and paginated link targets', () => {
  const original = entries(1100);
  original[9].label = 'event:context..field';
  original[9].text = original[9].label + ' Original tail';
  const wire = JSON.parse(JSON.stringify(packInventoryIndex(original, root)));
  assert.equal(wire.version, 4);
  assert.deepEqual([...inventoryEntries(wire)], original);
  assert.deepEqual(searchInventoryIndex(wire, '..FIELD Original').items, [original[9]]);
  assert.deepEqual(searchInventoryIndex(wire, 'keyword source', 1050).items, original.slice(1051));
});
