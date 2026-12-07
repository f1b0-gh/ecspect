import { activeDictionary, simplifyOwner } from './schema-dictionary.mjs';
import { createHash } from 'node:crypto';
import { loadSite } from '@astrokjs/okf/site';
import { createMarkdownProcessor } from '@astrojs/markdown-remark';
import { knowledgeRoot, receipt } from './inputs.mjs';
import { isMappingEvidence, mappingEvidenceOptions } from './mapping-evidence.mjs';
import { literalUrlExamples } from './literal-url-examples.mjs';
import { prepareInventory } from './inventory-pages.mjs';
import { packInventoryIndex } from './inventory-search-index.mjs';

import { nativeOccurrences, deprecationLinks, markDeprecatedRows } from './deprecations.mjs';

/** @typedef {{root: string, indexUrl: string, sourceSha256: string, count: number,
 * start: number, total: number, pageIndex: number, pageCount: number,
 * previous: string | undefined, next: string | undefined}} InventoryPage */
/** @typedef {{document: {title: string, url: string, sourceUrl: string},
 * hasObservables: boolean, html: string, inventory?: InventoryPage}} PresentationPage */
/** @typedef {{pages: PresentationPage[], indexes: {key: string, payload: string}[]}} Presentation */
/** @type {Map<string, Promise<Presentation>>} */
const prepared = new Map();
/** @param {string} base @returns {Promise<Presentation>} */
export function presentation(base) {
  const existing = prepared.get(base);
  if (existing) return existing;
  const result = build(base);
  prepared.set(base, result);
  return result;
}

/** @param {string} base @returns {Promise<Presentation>} */
async function build(base) {
  const { documents } = await loadSite({ root: knowledgeRoot, base });
  const hasObservables = documents.some(document => document.url === `${base}observables/`);
  const markdown = { smartypants: false, remarkPlugins: [literalUrlExamples], rehypePlugins: [markDeprecatedRows] };
  const renderer = await createMarkdownProcessor(markdown);
  const evidenceRenderer = await createMarkdownProcessor({ ...markdown, ...mappingEvidenceOptions });
  const dictionary = activeDictionary(knowledgeRoot, receipt, base);
  const pages = [];
  const indexes = [];
  const fields = new Map();
  for (const document of documents) {
    const metadata = { title: document.title, url: document.url, sourceUrl: document.sourceUrl };
    const inventory = await prepareInventory(document, { base });
    if (!inventory) {
      const version = receipt.summary?.ocsf_version;
      const affected = nativeOccurrences(base, document.url, version);
      const options = affected.length ? { frontmatter: { deprecationLinks: deprecationLinks(affected, base, version) } } : undefined;
      const processor = isMappingEvidence(document.url, base) ? evidenceRenderer : renderer;
      const rendered = (await processor.render(document.body, options)).code;
      const fields = dictionary?.byOwner.get(document.url);
      if (!fields) {
        pages.push({ document: metadata, hasObservables, html: rendered });
      } else {
        const owner = simplifyOwner(rendered, document.url, fields, dictionary.fieldsByUrl);
        pages.push({ document: metadata, hasObservables, html: owner.html });
        for (const detail of owner.details) {
          pages.push({ document: { ...metadata, title: detail.name + ' · mapping paths', url: detail.url },
            hasObservables, html: detail.html });
        }
      }
      continue;
    }
    const payload = JSON.stringify({ ...packInventoryIndex(inventory.search, document.url), source_sha256: receipt.source_sha256 });
    const key = document.url.slice(base.length, -1) + '-' + createHash('sha256').update(payload).digest('hex');
    indexes.push({ key, payload });
    if (document.url === `${base}targets/`) {
      for (const entry of inventory.search) fields.set(entry.label, entry.href);
    }
    inventory.pages.forEach((page, index) => pages.push({
      document: { ...metadata, url: page.url }, hasObservables, html: page.html,
      inventory: { ...page, html: undefined, root: document.url,
        indexUrl: `${base}search-index/${key}.json`, sourceSha256: receipt.source_sha256,
        previous: inventory.pages[index - 1]?.url, next: inventory.pages[index + 1]?.url },
    }));
  }
  if (new Set(pages.map(page => page.document.url)).size !== pages.length) throw new Error('duplicate presentation route');
  // Native observable links use a field query; replace it with a direct static
  // page/row link so the requested field remains reachable without JavaScript.
  for (const page of pages) {
    page.html = page.html.replace(/href="([^"]+)"/g, (original, href) => {
      if (!href.startsWith(`${base}targets/?field=`)) return original;
      const field = new URL(href.replaceAll('&amp;', '&'), 'https://inventory.invalid').searchParams.get('field');
      const target = fields.get(field);
      if (!target) throw new Error(`field link absent from inventory: ${field}`);
      return `href="${target}"`;
    });
  }
  return { pages, indexes };
}
