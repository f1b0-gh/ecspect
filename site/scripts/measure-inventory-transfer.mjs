import { inventorySize } from './inventory-search-index.mjs';
import assert from 'node:assert/strict';
import { gunzipSync } from 'node:zlib';
import { chromium } from '@playwright/test';
const base = new URL(process.env.ECSPECT_SITE_URL);
assert.equal(base.hostname, '127.0.0.1');
const browser = await chromium.launch({ executablePath: '/usr/bin/google-chrome', headless: true });
const measurements = [];
try {
  const inventories = process.env.ECSPECT_MEASURE_INVENTORIES
    ? JSON.parse(process.env.ECSPECT_MEASURE_INVENTORIES)
    : [['targets/', 'keyword'], ['catalogue/', 'objects']];
  for (const [route, query] of inventories) {
    const context = await browser.newContext({ serviceWorkers: 'block' });
    const page = await context.newPage();
    const errors = [];
    const session = await context.newCDPSession(page);
    page.on('response', response => {
      if (response.status() >= 400) errors.push(`${response.status()} ${response.url()}`);
    });
    page.on('pageerror', error => errors.push(String(error)));
    await page.goto(new URL(route, base).href, { waitUntil: 'load' });
    await page.waitForLoadState('networkidle');
    const initial = await page.evaluate(() => {
      const navigation = performance.getEntriesByType('navigation')[0];
      const resources = performance.getEntriesByType('resource');
      const entries = [navigation, ...resources];
      return { html_bytes: navigation.decodedBodySize,
        body_bytes_including_assets: entries.reduce((n, e) => n + e.decodedBodySize, 0),
        transfer_bytes: entries.reduce((n, e) => n + e.transferSize, 0),
        dom_nodes: document.querySelectorAll('*').length,
        dom_content_loaded_ms: navigation.domContentLoadedEventEnd,
        requests: entries.map(e => ({ url: e.name, body_bytes: e.decodedBodySize })) };
    });
    assert.ok(initial.requests.every(request => !request.url.includes('/search-index/')));
    assert.ok(initial.requests.every(request => new URL(request.url).origin === base.origin));
    assert.ok(initial.requests.every(request => new URL(request.url).pathname.startsWith(base.pathname)),
      'initial resources must stay within the deployment base');
    assert.deepEqual(errors, [], 'initial load must not request missing resources');
    assert.ok(initial.dom_nodes < 1000);
    initial.js_heap_used_bytes = (await session.send('Runtime.getHeapUsage')).usedSize;
    const firstSearchStart = performance.now();
    await page.locator('#filter').fill(query);
    await page.locator('[data-inventory][data-state="ready"]').waitFor();
    const firstResultsMs = performance.now() - firstSearchStart;
    await page.waitForLoadState('networkidle');
    const index = await page.evaluate(() => performance.getEntriesByType('resource')
      .filter(e => e.name.includes('/search-index/'))
      .map(e => ({ url: e.name, body_bytes: e.decodedBodySize, transfer_bytes: e.transferSize })));
    assert.equal(index.length, 1);
    assert.equal(await page.locator('[data-search-results] a').count(), 50);
    assert.deepEqual(errors, []);
    // Read the same static asset separately after timing. Chromium may release
    // the response buffer after fetch consumes its blob.
    const verification = await context.request.get(index[0].url);
    assert.equal(verification.status(), 200);
    const body = await verification.body();
    const json = body[0] === 0x1f && body[1] === 0x8b ? gunzipSync(body) : body;
    const total = Number(await page.locator('[data-inventory]').getAttribute('data-total'));
    assert.equal(inventorySize(JSON.parse(json.toString('utf8'))), total);
    const jsonBytes = json.length;
    measurements.push({ route, initial, index: { ...index[0], json_bytes: jsonBytes },
      first_results_ms: firstResultsMs, rendered_search_results: 50,
      search_js_heap_used_bytes: (await session.send('Runtime.getHeapUsage')).usedSize });
    await context.close();
  }
  console.log(JSON.stringify({ status: 'inventory_transfer_measured', browser: browser.version(),
    limitations: [process.env.ECSPECT_MEASURE_SCOPE || 'historical native export', 'loopback without HTTP compression',
      'one fresh context per inventory; timing is descriptive on a shared machine'], measurements }, null, 2));
} finally { await browser.close(); }
