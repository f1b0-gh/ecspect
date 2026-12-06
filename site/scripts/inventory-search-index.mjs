// Format 1: prefix-coded labels, shared searchable tails, implicit destinations.
// Decode while scanning; do not retain an expanded copy of every searchable row.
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
  return { version: 1, root, tails, rows };
}

export function* inventoryEntries(index) {
  if (!index || index.version !== 1 || !Array.isArray(index.rows) ||
      !Array.isArray(index.tails) || !index.tails.every(tail => typeof tail === 'string')) {
    throw new Error('invalid inventory index');
  }
  checkRoot(index.root);
  let previous = '';
  for (const [position, row] of index.rows.entries()) {
    if (!Array.isArray(row) || row.length !== 3 || typeof row[1] !== 'string' ||
        !Number.isSafeInteger(row[0]) || row[0] < 0 || row[0] > previous.length) {
      throw new Error('invalid inventory label prefix');
    }
    if (!Number.isSafeInteger(row[2]) || row[2] < 0 || row[2] >= index.tails.length) {
      throw new Error('invalid inventory tail reference');
    }
    const label = previous.slice(0, row[0]) + row[1];
    yield { label, text: label + index.tails[row[2]], href: destination(index.root, position) };
    previous = label;
  }
}

function* scanInventoryIndex(index, query, offset) {
  if (!Number.isSafeInteger(offset) || offset < 0) throw new Error('invalid search offset');
  const term = query.trim().toLocaleLowerCase();
  const items = [];
  let total = 0;
  let scanned = 0;
  for (const row of inventoryEntries(index)) {
    if (row.text.toLocaleLowerCase().includes(term)) {
      if (total >= offset && items.length < PAGE_SIZE) items.push(row);
      total++;
    }
    if (++scanned % 1024 === 0) yield;
  }
  return { total, items };
}

export function searchInventoryIndex(index, query, offset = 0) {
  const scan = scanInventoryIndex(index, query, offset);
  let step = scan.next();
  while (!step.done) step = scan.next();
  return step.value;
}

export async function searchInventoryIndexAsync(index, query, offset, isCurrent) {
  const scan = scanInventoryIndex(index, query, offset);
  let step = scan.next();
  while (!step.done) {
    await new Promise(resolve => setTimeout(resolve, 0));
    if (!isCurrent()) return null;
    step = scan.next();
  }
  return step.value;
}
