// Compare bounded rendering with the complete retained native inventories.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { createHash } from 'node:crypto';
import { createMarkdownProcessor, parseFrontmatter } from '@astrojs/markdown-remark';
import { prepareInventory } from './inventory-pages.mjs';

const renderer = await createMarkdownProcessor();
const summaries = [];
const tableRows = html => {
  const bodies = [...html.matchAll(/<tbody>([\s\S]*?)<\/tbody>/g)];
  assert.equal(bodies.length, 1);
  return [...bodies[0][1].matchAll(/<tr(?: id="entry-\d+")?>[\s\S]*?<\/tr>/g)]
    .map(match => match[0].replace(/ id="entry-\d+"/, ''));
};
for (const [name, expected] of [['targets', 7546], ['catalogue', 1092]]) {
  const input = readFileSync(`dist/okf/${name}.md`, 'utf8');
  const parsed = parseFrontmatter(input);
  const body = parsed.content;
  assert.equal(typeof body, 'string', 'frontmatter extraction must preserve the document body');
  const document = { body, title: name, url: `/ecspect/${name}/`, sourceUrl: `/ecspect/okf/${name}.md` };
  const reference = tableRows((await renderer.render(body)).code);
  assert.equal(reference.length, expected);
  const result = await prepareInventory(document, { base: '/ecspect/' });
  const actual = result.pages.flatMap(page => {
    const rows = tableRows(page.html);
    assert.equal(rows.length, page.count);
    assert.ok(rows.length <= 50);
    return rows;
  });
  assert.equal(actual.length, reference.length);
  for (let i = 0; i < reference.length; i++) assert.ok(actual[i] === reference[i], `${name}: changed row ${i}`);
  assert.equal(result.search.length, expected);
  assert.equal(new Set(result.search.map(row => row.href)).size, expected);
  assert.equal(readFileSync(`dist/okf/${name}.md`, 'utf8'), input);
  summaries.push({ name, source_sha256: createHash('sha256').update(input).digest('hex'),
    rows: expected, pages: result.pages.length,
    first_fragment_bytes: Buffer.byteLength(result.pages[0].html),
    largest_fragment_bytes: Math.max(...result.pages.map(page => Buffer.byteLength(page.html))),
    full_fragment_bytes: Buffer.byteLength((await renderer.render(body)).code),
    search_json_bytes: Buffer.byteLength(JSON.stringify(result.search)),
    exact_row_equivalence: true });
}
console.log(JSON.stringify({ status: 'two_retained_inventories_partitioned_without_row_changes',
  scope: 'HTML fragments only; not wired into Astro routes or browser search', summaries }, null, 2));
