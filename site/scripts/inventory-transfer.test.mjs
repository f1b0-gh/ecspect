import assert from 'node:assert/strict';
import test from 'node:test';
import { gzipSync } from 'node:zlib';
import { fetchInventoryIndex } from './inventory-transfer.mjs';

const path = '/docs/search-index/fields-abc.json';
const index = { rows: [[0, 'café', 0]], tails: [' Δ'] };
const json = JSON.stringify(index);

test('loads the static gzip resource once and accepts automatic HTTP decoding', async t => {
  for (const body of [gzipSync(json), json]) {
    const request = t.mock.method(globalThis, 'fetch', async url => {
      assert.equal(url, `${path}.gz`);
      return new Response(body);
    });
    assert.deepEqual(await fetchInventoryIndex(path), index);
    assert.equal(request.mock.callCount(), 1);
    request.mock.restore();
  }
});

test('browsers without gzip stream support fetch the plain index directly', async t => {
  const original = globalThis.DecompressionStream;
  try {
    globalThis.DecompressionStream = undefined;
    const request = t.mock.method(globalThis, 'fetch', async url => {
      assert.equal(url, path);
      return new Response(json);
    });
    assert.deepEqual(await fetchInventoryIndex(path), index);
    assert.equal(request.mock.callCount(), 1);
  } finally {
    globalThis.DecompressionStream = original;
  }
});

test('refuses HTTP errors and corrupt gzip for the existing visible retry flow', async t => {
  for (const response of [new Response(null, {status: 503}), new Response(Uint8Array.of(31, 139, 0))]) {
    const request = t.mock.method(globalThis, 'fetch', async () => response);
    await assert.rejects(() => fetchInventoryIndex(path));
    assert.equal(request.mock.callCount(), 1);
    request.mock.restore();
  }
});

test('streams a gzip signature split across network chunks', async t => {
  const bytes = gzipSync(json);
  const body = new ReadableStream({
    start(controller) {
      controller.enqueue(bytes.subarray(0, 1));
      controller.enqueue(bytes.subarray(1));
      controller.close();
    },
  });
  t.mock.method(globalThis, 'fetch', async () => new Response(body));
  assert.deepEqual(await fetchInventoryIndex(path), index);
});
