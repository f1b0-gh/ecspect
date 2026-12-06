// Correspondence rows use their ordinal as their label, followed by a source,
// a target and a status. Encode each vocabulary once in first-appearance order.
function commonPrefix(a, b) {
  let n = 0;
  while (n < a.length && n < b.length && a[n] === b[n]) n++;
  return n;
}

export function packNumberedInventory(entries, root, destination) {
  if (entries.length < 1024) return null;
  const terms = [[], [], []];
  const columns = [[], [], []];
  const vocabularies = terms.map(() => new Map());
  const previousTerms = ['', '', ''];
  const previousIds = [0, 0, 0];
  for (const [position, row] of entries.entries()) {
    const label = String(position);
    if (row.label !== label || typeof row.text !== 'string' || !row.text.startsWith(label)) return null;
    const match = /^ ([^ ]+) ([^ ]+) (.+)$/s.exec(row.text.slice(label.length));
    if (!match) return null;
    if (row.href !== destination(root, position)) throw new Error('inventory destination disagrees with page layout');
    for (let col = 0; col < columns.length; col++) {
      const term = match[col + 1];
      const vocabulary = vocabularies[col];
      let id = vocabulary.get(term);
      if (id === undefined) {
        id = vocabulary.size;
        vocabulary.set(term, id);
        const prefix = commonPrefix(previousTerms[col], term);
        terms[col].push(prefix, term.slice(prefix));
        previousTerms[col] = term;
      }
      columns[col].push(id - previousIds[col]);
      previousIds[col] = id;
    }
  }
  return { version: 2, root, terms, columns };
}

const decoded = new WeakMap();

function unpackColumn(terms, deltas, count) {
  if (!Array.isArray(terms) || terms.length % 2 || !Array.isArray(deltas) || deltas.length !== count) {
    throw new Error('invalid numbered inventory column');
  }
  const vocabulary = [];
  let previous = '';
  for (let i = 0; i < terms.length; i += 2) {
    const prefix = terms[i], suffix = terms[i + 1];
    if (!Number.isSafeInteger(prefix) || prefix < 0 || prefix > previous.length || typeof suffix !== 'string') {
      throw new Error('invalid numbered inventory prefix');
    }
    previous = previous.slice(0, prefix) + suffix;
    vocabulary.push(previous);
  }
  const ids = new Uint32Array(count);
  let id = 0;
  for (let i = 0; i < count; i++) {
    if (!Number.isSafeInteger(deltas[i])) throw new Error('invalid numbered inventory reference');
    id += deltas[i];
    if (!Number.isSafeInteger(id) || id < 0 || id >= vocabulary.length) throw new Error('invalid numbered inventory reference');
    ids[i] = id;
  }
  return position => vocabulary[ids[position]];
}

export function numberedText(index) {
  let read = decoded.get(index);
  if (read) return read;
  if (!Array.isArray(index.terms) || index.terms.length !== 3 ||
      !Array.isArray(index.columns) || index.columns.length !== 3 || !Array.isArray(index.columns[0])) {
    throw new Error('invalid numbered inventory');
  }
  const count = index.columns[0].length;
  const [source, target, status] = index.terms.map((terms, col) => unpackColumn(terms, index.columns[col], count));
  read = position => `${position} ${source(position)} ${target(position)} ${status(position)}`;
  decoded.set(index, read);
  return read;
}
