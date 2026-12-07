import { packPaths, unpackPaths, reference } from './inventory-paths.mjs';

export function packNumberedInventory(entries, root, destination) {
  if (entries.length < 1024) return null;
  const terms = [[], [], []];
  const columns = [[], [], []];
  const vocabularies = terms.map(() => new Map());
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
        terms[col].push(term);
      }
      columns[col].push(id - previousIds[col]);
      previousIds[col] = id;
    }
  }
  return { version: 3, root, terms: terms.map(packPaths), columns };
}

const decoded = new WeakMap();

function unpackPrefixes(terms) {
  if (!Array.isArray(terms) || terms.length % 2) throw new Error('invalid numbered inventory column');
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
  return vocabulary;
}

function unpackColumn(vocabulary, deltas, count) {
  if (!Array.isArray(deltas) || deltas.length !== count) throw new Error('invalid numbered inventory column');
  const ids = new Uint32Array(count);
  let id = 0;
  for (let i = 0; i < count; i++) {
    id = reference(id, deltas[i], vocabulary.length);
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
  const unpack = index.version === 3 ? unpackPaths : unpackPrefixes;
  const [source, target, status] = index.terms.map((terms, col) => unpackColumn(unpack(terms), index.columns[col], count));
  read = position => `${position} ${source(position)} ${target(position)} ${status(position)}`;
  decoded.set(index, read);
  return read;
}
