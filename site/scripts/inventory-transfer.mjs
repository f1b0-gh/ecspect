/** Load the index only after a search starts. Static hosts may serve a gzip file
 * as an opaque asset or add Content-Encoding and let fetch decode it. */
export async function fetchInventoryIndex(url) {
  const compressed = typeof DecompressionStream === 'function';
  const response = await fetch(compressed ? `${url}.gz` : url);
  if (!response.ok) throw new Error('index request failed');
  if (!compressed) return response.json();
  const bytes = await response.blob();
  const signature = new Uint8Array(await bytes.slice(0, 2).arrayBuffer());
  const stream = signature[0] === 0x1f && signature[1] === 0x8b
    ? bytes.stream().pipeThrough(new DecompressionStream('gzip'))
    : bytes.stream();
  return new Response(stream).json();
}
