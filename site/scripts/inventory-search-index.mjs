import { packPaths, unpackPaths, reference } from './inventory-paths.mjs';
import { packNumberedInventory, numberedText } from './numbered-inventory.mjs';

// Format 1: prefix-coded labels, shared searchable tails, implicit destinations.
// Display labels and destinations are decoded from compact rows on demand.
const PAGE_SIZE = 50;

function checkRoot(root) {
  if (typeof root !== 'string' || !root.startsWith('/') || root.startsWith('//') || !root.endsWith('/')) {
    throw new Error('invalid inventory root');
  }
  const url = new URL(root, 'https://inventory.invalid');
  if (url.origin !== 'https://inventory.invalid' || url.pathname !== root || url.search || url.hash) {
    throw new Error('invalid inventory root');
  }
}

function destination(root, index) {
  const page = Math.floor(index / PAGE_SIZE);
  return `${root}${page ? `page/${page + 1}/` : ''}#entry-${index}`;
}

export function packInventoryIndex(entries, root) {
  checkRoot(root);
  const numbered = packNumberedInventory(entries, root, destination);
  if (numbered) return numbered;
  const tails = [];
  const tailIds = new Map();
  const rows = [];
  let previous = '';
  for (const [index, row] of entries.entries()) {
    if (typeof row.label !== 'string' || typeof row.text !== 'string' || !row.text.startsWith(row.label)) {
      throw new Error('invalid inventory search text');
    }
    if (row.href !== destination(root, index)) throw new Error('inventory destination disagrees with page layout');
    const tail = row.text.slice(row.label.length);
    if (!tailIds.has(tail)) {
      tailIds.set(tail, tails.length);
      tails.push(tail);
    }
    let prefix = 0;
    while (prefix < previous.length && prefix < row.label.length && previous[prefix] === row.label[prefix]) prefix++;
    rows.push([prefix, row.label.slice(prefix), tailIds.get(tail)]);
    previous = row.label;
  }
  if (root.endsWith('/targets/') && rows.length >= 1024 && entries.some(row => row.label.includes('.'))) {
    let last = 0;
    const tailIds = rows.map(row => {
      const delta = row[2] - last;
      last = row[2];
      return delta;
    });
    return { version: 4, root, tails, labels: packPaths(entries.map(row => row.label)), tailIds };
  }
  return { version: 1, root, tails, rows };
}

export function inventorySize(index) {
  if (index?.version === 4) return index.tailIds?.length;
  if (index?.version === 2 || index?.version === 3) return index.columns?.[0]?.length;
  return index?.rows?.length;
}

const fieldIndexes = new WeakMap();

function expandFieldIndex(index) {
  if (index?.version !== 4) return index;
  let expanded = fieldIndexes.get(index);
  if (expanded) return expanded;
  const labels = unpackPaths(index.labels);
  if (!Array.isArray(index.tailIds) || index.tailIds.length !== labels.length || !Array.isArray(index.tails)) {
    throw new Error('invalid field inventory columns');
  }
  let tail = 0;
  const rows = labels.map((label, i) => {
    tail = reference(tail, index.tailIds[i], index.tails.length);
    return [0, label, tail];
  });
  expanded = { version: 1, root: index.root, tails: index.tails, rows };
  fieldIndexes.set(index, expanded);
  return expanded;
}

function validateIndex(index) {
  if (index?.version === 2 || index?.version === 3) {
    checkRoot(index.root);
    return numberedText(index);
  }
  if (!index || index.version !== 1 || !Array.isArray(index.rows) ||
      !Array.isArray(index.tails) || !index.tails.every(tail => typeof tail === 'string')) {
    throw new Error('invalid inventory index');
  }
  checkRoot(index.root);
}

function decodeLabel(row, previous, tailCount) {
  if (!Array.isArray(row) || row.length !== 3 || typeof row[1] !== 'string' ||
      !Number.isSafeInteger(row[0]) || row[0] < 0 || row[0] > previous.length) {
    throw new Error('invalid inventory label prefix');
  }
  if (!Number.isSafeInteger(row[2]) || row[2] < 0 || row[2] >= tailCount) {
    throw new Error('invalid inventory tail reference');
  }
  return previous.slice(0, row[0]) + row[1];
}

export function* inventoryEntries(index) {
  index = expandFieldIndex(index);
  const read = validateIndex(index);
  if (read) {
    for (let position = 0; position < inventorySize(index); position++) {
      yield { label: String(position), text: read(position), href: destination(index.root, position) };
    }
    return;
  }
  let label = '';
  for (const [position, row] of index.rows.entries()) {
    label = decodeLabel(row, label, index.tails.length);
    yield { label, text: label + index.tails[row[2]], href: destination(index.root, position) };
  }
}

const BLOCK_SIZE = 256;
const searchBlocks = new WeakMap();

function prepareBlock(index, start, previous, read) {
  const values = [];
  let label = previous;
  for (let i = start; i < Math.min(start + BLOCK_SIZE, inventorySize(index)); i++) {
    if (read) { values.push(read(i)); continue; }
    const row = index.rows[i];
    label = decodeLabel(row, label, index.tails.length);
    values.push(label + index.tails[row[2]]);
  }
  const ends = new Uint32Array(values.length);
  let body;
  if (values.some(value => value.includes('\0'))) {
    // Embedded delimiters are legal input. Case conversion can change length.
    const normalized = values.map(value => value.toLocaleLowerCase());
    let offset = 0;
    normalized.forEach((value, i) => { ends[i] = offset + value.length; offset = ends[i] + 1; });
    body = normalized.join('\0');
  } else {
    body = values.join('\0').toLocaleLowerCase();
    let offset = 0;
    for (let i = 0; i + 1 < values.length; i++) {
      ends[i] = body.indexOf('\0', offset);
      offset = ends[i] + 1;
    }
    ends[values.length - 1] = body.length;
  }
  return { body, ends, lastLabel: label };
}

function* matchingRows(block, term) {
  let row = 0;
  let hit = block.body.indexOf(term);
  while (hit >= 0 && row < block.ends.length) {
    while (row < block.ends.length && hit > block.ends[row]) row++;
    if (row === block.ends.length) break;
    if (hit + term.length <= block.ends[row]) {
      yield row;
      if (++row === block.ends.length) break;
      hit = block.body.indexOf(term, block.ends[row - 1] + 1);
    } else {
      hit = block.body.indexOf(term, hit + 1);
    }
  }
}

function* scanInventoryIndex(index, query, offset, blocks) {
  if (!Number.isSafeInteger(offset) || offset < 0) throw new Error('invalid search offset');
  index = expandFieldIndex(index);
  const read = validateIndex(index);
  const term = query.trim().toLocaleLowerCase();
  const items = [];
  let total = 0;
  let label = '';
  let lastYield = 0;
  for (let start = 0; start < inventorySize(index); start += BLOCK_SIZE) {
    const ordinal = start / BLOCK_SIZE;
    const block = blocks[ordinal] ??= prepareBlock(index, start, label, read);
    let nextLabel = start;
    for (const local of matchingRows(block, term)) {
      if (total >= offset && items.length < PAGE_SIZE) {
        const position = start + local;
        if (read) {
          items.push({ label: String(position), text: read(position), href: destination(index.root, position) });
        } else {
          while (nextLabel <= position) label = decodeLabel(index.rows[nextLabel++], label, index.tails.length);
          items.push({ label, text: label + index.tails[index.rows[position][2]], href: destination(index.root, position) });
        }
      }
      total++;
    }
    label = block.lastLabel;
    if (performance.now() - lastYield >= 8) {
      yield;
      lastYield = performance.now();
    }
  }
  return { total, items };
}

export function searchInventoryIndex(index, query, offset = 0) {
  const scan = scanInventoryIndex(index, query, offset, []);
  let step = scan.next();
  while (!step.done) step = scan.next();
  return step.value;
}

export async function searchInventoryIndexAsync(index, query, offset, isCurrent) {
  // Cache only normalized text blocks and their row boundaries. Link targets
  // and display labels are reconstructed for the current page of results.
  let blocks = searchBlocks.get(index);
  if (!blocks) {
    blocks = [];
    searchBlocks.set(index, blocks);
  }
  const scan = scanInventoryIndex(index, query, offset, blocks);
  let step = scan.next();
  while (!step.done) {
    if (globalThis.scheduler?.yield) await globalThis.scheduler.yield();
    else await new Promise(resolve => setTimeout(resolve, 0));
    if (!isCurrent()) return null;
    step = scan.next();
  }
  return step.value;
}
