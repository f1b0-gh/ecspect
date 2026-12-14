import { resolve, join, relative, sep } from 'node:path';
import { readFileSync, lstatSync, readdirSync } from 'node:fs';
import { createHash } from 'node:crypto';
const input = process.env.ECSPECT_SITE_EXPORT;
if (!input) throw new Error('ECSPECT_SITE_EXPORT must name a completed native site-export directory');
export const exportRoot = resolve(input);
export const knowledgeRoot = join(exportRoot, 'knowledge');
export const receipt = JSON.parse(readFileSync(join(exportRoot, 'export.json'), 'utf8'));
if (![1, 2].includes(receipt.format_version) || !/^[a-f0-9]{64}$/.test(receipt.source_sha256) || receipt.summary?.semantic_equivalence !== 'not_certified' || !Number.isSafeInteger(receipt.pages) || receipt.pages < 1 || !receipt.files || Array.isArray(receipt.files) || typeof receipt.files !== 'object') {
  throw new Error('Unsupported or incomplete native export');
}
const files = [];
function scan(directory) {
  if (!lstatSync(directory).isDirectory() || lstatSync(directory).isSymbolicLink()) throw new Error('Export directories must be real directories');
  for (const name of readdirSync(directory).sort()) {
    const path = join(directory,name);
    const info = lstatSync(path);
    if (info.isSymbolicLink()) throw new Error('Export symlinks refused');
    if (info.isDirectory()) scan(path);
    else if (info.isFile()) files.push(path);
    else throw new Error('Non-regular export input');
  }
}
scan(knowledgeRoot);
const names = files.map(path => relative(knowledgeRoot,path).split(sep).join('/')).sort();
if (names.filter(name => name.endsWith('.md')).length !== receipt.pages || JSON.stringify(names) !== JSON.stringify(Object.keys(receipt.files).sort())) throw new Error('Export file inventory differs from receipt');
let sourceBytes = 0;
for (const path of files) {
  const name = relative(knowledgeRoot,path).split(sep).join('/');
  const bytes = readFileSync(path);
  const digest = createHash('sha256').update(bytes).digest('hex');
  if (!name.endsWith('.md')) sourceBytes += bytes.length;
  if (digest !== receipt.files[name]) throw new Error(`Export page differs from receipt: ${name}`);
}
const assets = names.filter(name => !name.endsWith('.md'));
if (receipt.format_version === 1 && assets.length) throw new Error('Version-1 export cannot declare source assets');
if (receipt.format_version === 2) {
  if (!Number.isSafeInteger(receipt.source_files) || receipt.source_files < 1 ||
      !Number.isSafeInteger(receipt.source_bytes) || receipt.source_bytes < 0 ||
      assets.length !== receipt.source_files || sourceBytes !== receipt.source_bytes ||
      assets.some(name => !name.startsWith('sources/') || !name.endsWith('.ncl') ||
        name.split('/').some(part => !part || part.startsWith('.') || part.includes('\\')))) {
    throw new Error('Invalid native source inventory or size');
  }
  // Rust snapshot::capture hashes a UTF-8-ordered map, independent of presentation.
  const entries = assets.map(name => [name.slice('sources/'.length), receipt.files[name]])
    .sort(([a], [b]) => Buffer.compare(Buffer.from(a), Buffer.from(b)));
  const digest = createHash('sha256').update(JSON.stringify(Object.fromEntries(entries))).digest('hex');
  if (digest !== receipt.source_sha256) throw new Error('Downloaded sources differ from audited snapshot');
}
// Local integrity only: this receipt is not signed and does not sandbox an author.
