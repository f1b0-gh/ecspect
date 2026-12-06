/** A static gzip may arrive compressed or already decoded by the HTTP stack. */
export async function fetchInventoryIndex(url) {
  const compressed = typeof DecompressionStream === 'function';
  const response = await fetch(compressed ? `${url}.gz` : url);
  if (!response.ok) throw new Error('index request failed');
  if (!compressed || !response.body) return response.json();
  const [signature, body] = response.body.tee();
  const reader = signature.getReader();
  const prefix = [];
  try {
    while (prefix.length < 2) {
      const chunk = await reader.read();
      if (chunk.done) break;
      for (const byte of chunk.value.subarray(0, 2 - prefix.length)) prefix.push(byte);
    }
  } finally {
    // The other tee branch keeps reading while the inflater consumes the body.
    void reader.cancel();
  }
  return new Response(prefix[0] === 0x1f && prefix[1] === 0x8b
    ? body.pipeThrough(new DecompressionStream('gzip')) : body).json();
}
