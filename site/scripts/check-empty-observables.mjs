import assert from 'node:assert/strict';
import { chromium } from '@playwright/test';
const base = new URL(process.env.ECSPECT_SITE_URL);
assert.equal(base.hostname, '127.0.0.1');
const browser = await chromium.launch({ executablePath: '/usr/bin/google-chrome', headless: true });
const failures = [];
try {
  for (const javaScriptEnabled of [true, false]) {
    const context = await browser.newContext({ javaScriptEnabled });
    const page = await context.newPage();
    const indexes = [];
    page.on('pageerror', error => failures.push(String(error)));
    page.on('request', request => { if (request.url().includes('/search-index/')) indexes.push(request.url()); });
    page.on('response', response => { if (response.status() >= 400) failures.push(`${response.status()} ${response.url()}`); });
    assert.equal((await page.goto(new URL('observables/', base).href, { waitUntil: 'load' })).status(), 200);
    assert.ok((await page.locator('article').innerText()).includes("Aucune déclaration d’observable dans ce catalogue."));
    assert.equal(await page.locator('[data-inventory]').count(), 0);
    assert.equal(await page.locator('article table').count(), 0);
    assert.deepEqual(indexes, []);
    const source = await page.getByRole('link', { name: 'Source OKF', exact: true }).getAttribute('href');
    assert.equal((await page.request.get(new URL(source, base).href)).status(), 200);
    await context.close();
  }
  assert.deepEqual(failures, []);
  console.log(JSON.stringify({ status: 'native_empty_observables_notice_preserved', base: base.pathname,
    noInventedInventory: true, noIndex: true, noJavaScript: true }));
} finally { await browser.close(); }
