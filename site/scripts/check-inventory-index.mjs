// Exercise compact search using all searchable cells of the retained native export.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { createHash } from 'node:crypto';
import { gzipSync } from 'node:zlib';
import { createMarkdownProcessor, parseFrontmatter } from '@astrojs/markdown-remark';
import { packInventoryIndex, inventoryEntries, searchInventoryIndex } from './inventory-search-index.mjs';

const summaries = [];
for (const [name, count] of [['targets', 7546], ['catalogue', 1092]]) {
  const source = readFileSync(`dist/okf/${name}.md`, 'utf8');
  const root = `/ecspect/${name}/`;
  const entries = [];
  const text = node => ['text', 'inlineCode'].includes(node.type)
    ? node.value : (node.children ?? []).map(text).join('');
  const parser = await createMarkdownProcessor({ remarkPlugins: [() => tree => {
    const tables = tree.children.filter(node => node.type === 'table');
    assert.equal(tables.length, 1);
    tables[0].children.slice(1).forEach((row, index) => {
      const cells = row.children.map(text);
      entries.push({ label: cells[0], text: cells.join(' '),
        href: `${root}${index < 50 ? '' : `page/${Math.floor(index / 50) + 1}/`}#entry-${index}` });
    });
    tree.children = [];
  }] });
  await parser.render(parseFrontmatter(source).content);
  assert.equal(entries.length, count);
  const json = JSON.stringify(packInventoryIndex(entries, root));
  const index = JSON.parse(json);
  assert.deepEqual([...inventoryEntries(index)], entries);
  const queries = ['', 'keyword', 'process', 'ecspect', 'not-a-field-82937',
    entries[0].label, entries[Math.floor(count / 2)].label, entries.at(-1).label];
  for (const query of queries) {
    const expected = entries.filter(row => row.text.toLocaleLowerCase().includes(query.toLocaleLowerCase()));
    for (const offset of [0, 50, Math.max(0, expected.length - 50)]) {
      const actual = searchInventoryIndex(index, query, offset);
      assert.deepEqual(actual, { total: expected.length, items: expected.slice(offset, offset + 50) });
    }
  }
  assert.equal(readFileSync(`dist/okf/${name}.md`, 'utf8'), source);
  summaries.push({ name, rows: count, source_sha256: createHash('sha256').update(source).digest('hex'),
    rich_json_bytes: Buffer.byteLength(JSON.stringify(entries)), compact_json_bytes: Buffer.byteLength(json),
    gzip6_estimate_bytes: gzipSync(json, { level: 6 }).length,
    shared_tails: index.tails.length, query_page_comparisons: queries.length * 3,
    exact_metadata_equivalence: true });
}
console.log(JSON.stringify({ status: 'compact_indexes_preserve_all_metadata_and_search_results',
  scope: 'retained native inventories; not yet an HTTP or final-site measurement', summaries }, null, 2));
