// Inventory rows share OCSF and ECS paths across owners. Store each path
// component once and reuse each parent path when encoding the vocabulary.
export function packPaths(words) {
  const segments = new Map();
  const nodes = [new Map()];
  const parents = [], parts = [], leaves = [];
  let previousParent = 0, previousPart = 0, previousLeaf = 0;
  for (const word of words) {
    let parent = 0;
    for (const segment of word.split(/(?=[.:])/)) {
      if (!segments.has(segment)) segments.set(segment, segments.size);
      const part = segments.get(segment);
      let node = nodes[parent].get(part);
      if (node === undefined) {
        node = nodes.length;
        nodes[parent].set(part, node);
        nodes.push(new Map());
        parents.push(parent - previousParent);
        parts.push(part - previousPart);
        previousParent = parent;
        previousPart = part;
      }
      parent = node;
    }
    leaves.push(parent - previousLeaf);
    previousLeaf = parent;
  }
  return { segments: [...segments.keys()], parents, parts, leaves };
}

export function unpackPaths(table) {
  if (!table || !Array.isArray(table.segments) || !table.segments.every(s => typeof s === 'string') ||
      !Array.isArray(table.parents) || !Array.isArray(table.parts) || table.parents.length !== table.parts.length ||
      !Array.isArray(table.leaves)) throw new Error('invalid numbered path table');
  const paths = [''];
  let parent = 0, part = 0, leaf = 0;
  for (let i = 0; i < table.parents.length; i++) {
    parent = reference(parent, table.parents[i], paths.length);
    part = reference(part, table.parts[i], table.segments.length);
    paths.push(paths[parent] + table.segments[part]);
  }
  return table.leaves.map(delta => {
    leaf = reference(leaf, delta, paths.length);
    if (!leaf) throw new Error('invalid numbered path reference');
    return paths[leaf];
  });
}

export function reference(previous, delta, bound) {
  const next = previous + delta;
  if (!Number.isSafeInteger(delta) || !Number.isSafeInteger(next) || next < 0 || next >= bound) {
    throw new Error('invalid numbered inventory reference');
  }
  return next;
}
