import assert from 'node:assert/strict';
import { gunzipSync } from 'node:zlib';
import { chromium } from '@playwright/test';
const base = new URL(process.env.ECSPECT_SITE_URL);
assert.equal(base.hostname, '127.0.0.1');
const browser = await chromium.launch({ executablePath: '/usr/bin/google-chrome', headless: true });
const errors = [];
const outcomes = [];
const pageUrl = new URL('targets/', base).href;
try {
  for (const mode of ['clear', 'replace']) {
    const context = await browser.newContext();
    const page = await context.newPage();
    page.on('pageerror', error => errors.push(String(error)));
    let signal, release;
    const received = new Promise((resolve, reject) => {
      const timeout = setTimeout(() => reject(new Error('search index request did not start')), 30000);
      signal = () => { clearTimeout(timeout); resolve(); };
    });
    const gate = new Promise(resolve => { release = resolve; });
    await page.route('**/search-index/*', async route => {
      signal();
      await gate;
      await route.continue();
    });
    await page.goto(pageUrl, { waitUntil: 'load' });
    await page.evaluate(() => {
      globalThis.__addedLabels = [];
      new MutationObserver(changes => {
        for (const change of changes) for (const node of change.addedNodes) {
          globalThis.__addedLabels.push(node.textContent);
        }
      }).observe(document.querySelector('[data-search-results] ul'), { childList: true });
    });
    await page.locator('#filter').fill('keyword');
    await received;
    await page.locator('#filter').fill(mode === 'clear' ? '' : 'source.nat.ip');
    release();
    await page.waitForLoadState('networkidle');
    if (mode === 'clear') {
      assert.equal(await page.locator('[data-inventory]').getAttribute('data-state'), 'idle');
      assert.equal(await page.locator('[data-search-results]').isVisible(), false);
      assert.ok(await page.locator('article tbody tr').first().isVisible());
      assert.deepEqual(await page.evaluate(() => globalThis.__addedLabels), []);
    } else {
      await page.locator('[data-inventory][data-state="ready"]').waitFor();
      const labels = await page.locator('[data-search-results] a').allTextContents();
      assert.ok(labels.length > 0);
      assert.ok(labels.every(label => label.includes('source.nat.ip')));
      assert.ok((await page.evaluate(() => globalThis.__addedLabels)).every(label => label.includes('source.nat.ip')));
    }
    outcomes.push(`pending_query_${mode}`);
    await context.close();
  }

  for (const mutation of ['source', 'root', 'count', 'late_prefix']) {
    const context = await browser.newContext();
    const page = await context.newPage();
    page.on('pageerror', error => errors.push(String(error)));
    await page.route('**/search-index/*', async route => {
      const response = await route.fetch();
      const body = await response.body();
      const index = JSON.parse((body[0] === 0x1f && body[1] === 0x8b ? gunzipSync(body) : body).toString('utf8'));
      if (mutation === 'source') index.source_sha256 = '0'.repeat(64);
      if (mutation === 'root') index.root = '/different/';
      if (mutation === 'count') index.rows.pop();
      if (mutation === 'late_prefix') index.rows.at(-1)[0] = Number.MAX_SAFE_INTEGER;
      await route.fulfill({ response, json: index });
    });
    await page.goto(pageUrl, { waitUntil: 'load' });
    await page.locator('#filter').fill('keyword');
    await page.locator('[data-inventory][data-state="error"]').waitFor();
    assert.equal(await page.locator('[data-search-results]').isVisible(), false);
    assert.equal(await page.locator('[data-search-results] a').count(), 0);
    assert.ok(await page.locator('article tbody tr').first().isVisible());
    outcomes.push(`invalid_index_${mutation}`);
    await context.close();
  }

  const context = await browser.newContext();
  const page = await context.newPage();
  page.on('pageerror', error => errors.push(String(error)));
  await page.goto(pageUrl, { waitUntil: 'load' });
  await page.locator('#filter').fill('keyword');
  await page.locator('[data-inventory][data-state="ready"]').waitFor();
  const first = await page.locator('[data-search-results] a').first().innerText();
  const next = page.locator('[data-next]');
  await next.focus();
  await page.keyboard.press('Enter');
  await page.waitForFunction(old => document.querySelector('[data-inventory]')?.dataset.state === 'ready' &&
    document.querySelector('[data-search-results] a')?.textContent &&
    document.querySelector('[data-search-results] a').textContent !== old, first);
  assert.equal(await page.locator('[data-search-results] a').count(), 50);
  assert.equal(await next.evaluate(button => document.activeElement === button), true, 'keyboard pagination must retain focus');
  assert.equal(await page.locator('[data-previous]').isEnabled(), true);
  outcomes.push('keyboard_results_pagination');
  await context.close();
  assert.deepEqual(errors, []);
  console.log(JSON.stringify({ status: 'inventory_races_and_invalid_indexes_refused', cases: outcomes, errors }));
} finally { await browser.close(); }
