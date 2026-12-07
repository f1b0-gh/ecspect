// Presentation-only partitioning of the native Markdown inventory. Catalogue
// semantics and source receipts remain the Rust exporter's responsibility.
import { createMarkdownProcessor } from '@astrojs/markdown-remark';
import { literalUrlExamples } from './literal-url-examples.mjs';

const PAGE_SIZE = 50;
const inventories = new Set(['targets/', 'catalogue/', 'observables/', 'observables-ocsf/', 'correspondences/', 'sources/', 'packages/', 'deprecations/']);

function text(node) {
  if (node.type === 'text' || node.type === 'inlineCode') return node.value;
  return (node.children ?? []).map(text).join('');
}

function visit(node, action) {
  action(node);
  for (const child of node.children ?? []) visit(child, action);
}

export async function prepareInventory(document, { base }) {
  if (!base.startsWith('/') || !base.endsWith('/')) throw new Error('absolute deployment base required');
  if (!document.url.startsWith(base) || !inventories.has(document.url.slice(base.length))) return null;
  let table;
  const scanner = await createMarkdownProcessor({
    smartypants: false,
    remarkPlugins: [literalUrlExamples, () => tree => {
      const tables = tree.children.filter(node => node.type === 'table');
      // The native exporter emits a plain notice when the catalogue has no
      // observable declaration. Keep that page intact; there is nothing to page.
      if (tables.length === 0 && document.url === `${base}observables/`) { tree.children = []; return; }
      if (tables.length !== 1) throw new Error('expected one inventory table');
      table = tables[0];
      // Parse once to obtain exact row spans and decoded text, without rendering
      // thousands of rows just to discard their HTML afterwards.
      tree.children = [];
    }],
  });
  await scanner.render(document.body);
  if (!table) return null;
  const rows = table.children.slice(1);
  const columns = table.children[0].children.length;
  if (rows.some(row => row.children.length !== columns)) throw new Error('inventory row width differs from header');
  const prefix = document.body.slice(0, table.position.start.offset);
  const suffix = document.body.slice(table.position.end.offset);
  const headerEnd = rows[0]?.position.start.offset ?? table.position.end.offset;
  const header = document.body.slice(table.position.start.offset, headerEnd);
  const pageCount = Math.max(1, Math.ceil(rows.length / PAGE_SIZE));
  const pages = [];
  const search = [];
  const renderer = await createMarkdownProcessor({
    smartypants: false,
    remarkPlugins: [literalUrlExamples],
    rehypePlugins: [() => (tree, file) => {
      let index = file.data.astro.frontmatter.inventoryStart;
      visit(tree, node => {
        if (node.type === 'element' && node.tagName === 'tbody') {
          for (const row of node.children) {
            if (row.type === 'element' && row.tagName === 'tr') {
              row.properties = { ...row.properties, id: `entry-${index++}` };
            }
          }
        }
      });
    }],
  });
  for (let pageIndex = 0; pageIndex < pageCount; pageIndex++) {
    const start = pageIndex * PAGE_SIZE;
    const chunk = rows.slice(start, start + PAGE_SIZE);
    const url = pageIndex === 0 ? document.url : `${document.url}page/${pageIndex + 1}/`;
    const body = prefix + header + chunk.map(row =>
      document.body.slice(row.position.start.offset, row.position.end.offset)).join('\n') + '\n' + suffix;
    const html = (await renderer.render(body, { frontmatter: { inventoryStart: start } })).code;
    pages.push({ url, html, sourceUrl: document.sourceUrl, title: document.title,
      count: chunk.length, start, total: rows.length, pageIndex, pageCount });
    chunk.forEach((row, offset) => search.push({
      label: text(row.children[0]), text: row.children.map(text).join(' '),
      href: `${url}#entry-${start + offset}`,
    }));
  }
  return { pages, search };
}
