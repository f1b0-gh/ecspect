import assert from 'node:assert/strict';
import { chromium } from '@playwright/test';
const base = new URL(process.env.ECSPECT_SITE_URL);
assert.equal(base.hostname, '127.0.0.1');
const query = process.env.ECSPECT_FIELD_QUERY || 'source.nat.ip';
const browser = await chromium.launch({ executablePath: '/usr/bin/google-chrome', headless: true });
const errors = [];
try {
  const context = await browser.newContext();
  const page = await context.newPage();
  const indexes = [];
  page.on('pageerror', error => errors.push(String(error)));
  page.on('request', request => { if (request.url().includes('/search-index/')) indexes.push(request.url()); });
  const response = await page.goto(new URL('targets/', base).href, { waitUntil: 'load' });
  assert.equal(response.status(), 200);
  const bytes = (await response.body()).length;
  const rows = page.locator('article tbody tr');
  assert.ok(await rows.count() <= 50, 'initial inventory must contain at most 50 rows');
  assert.ok(bytes < 65536, 'retained catalogue initial page must fit within 64 KiB of HTML');
  assert.equal(indexes.length, 0, 'opening a page must not load its search index');
  await page.locator('#filter').fill(query);
  await page.locator('[data-inventory][data-state="ready"]').waitFor();
  const results = page.locator('[data-search-results] a');
  assert.ok(await results.count() > 0 && await results.count() <= 50);
  const exact = results.filter({ hasText: query }).first();
  const href = await exact.getAttribute('href');
  assert.ok(href.startsWith(base.pathname));
  assert.equal(indexes.length, 1);
  await page.locator('#filter').fill('no-such-field-927614');
  await page.waitForFunction(() => document.querySelector('[data-inventory]')?.dataset.state === 'ready' &&
    document.querySelector('[data-search-results]')?.querySelectorAll('a').length === 0);
  assert.equal(indexes.length, 1, 'subsequent queries reuse the index');
  await page.locator('#filter').fill('');
  await page.locator('[data-inventory][data-state="idle"]').waitFor();
  assert.ok(await rows.first().isVisible());
  await context.close();

  const noScript = await browser.newContext({ javaScriptEnabled: false, viewport: { width: 390, height: 844 } });
  const staticPage = await noScript.newPage();
  await staticPage.goto(new URL(href, base).href, { waitUntil: 'load' });
  assert.ok((await staticPage.locator('article').innerText()).includes(query));
  assert.ok(await staticPage.locator('article tbody tr').count() <= 50);
  assert.equal(await staticPage.evaluate(() => document.documentElement.scrollWidth <= innerWidth), true);
  await noScript.close();

  const failure = await browser.newContext();
  const retryPage = await failure.newPage();
  let requests = 0;
  await retryPage.route('**/search-index/*.json', async route => {
    requests++;
    if (requests === 1) return route.fulfill({ status: 503, body: 'unavailable' });
    return route.continue();
  });
  await retryPage.goto(new URL('targets/', base).href, { waitUntil: 'load' });
  await retryPage.locator('#filter').fill(query);
  await retryPage.locator('[data-inventory][data-state="error"]').waitFor();
  assert.ok(await retryPage.locator('article tbody tr').first().isVisible());
  await retryPage.locator('#filter').fill(query + ' ');
  await retryPage.locator('[data-inventory][data-state="ready"]').waitFor();
  assert.equal(requests, 2);
  assert.ok(await retryPage.locator('[data-search-results] a').count() > 0);
  await failure.close();
  assert.deepEqual(errors, []);
  console.log(JSON.stringify({ status: 'bounded_inventory_loading_passed', initial_html_bytes: bytes,
    maximum_rows: 50, lazy_index: true, cached_search: true, no_javascript_links: true,
    failed_load_visible: true, retry: true, base: base.pathname }));
} finally { await browser.close(); }
