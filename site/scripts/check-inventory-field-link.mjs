import assert from 'node:assert/strict';
import { chromium } from '@playwright/test';
const base = new URL(process.env.ECSPECT_SITE_URL);
assert.equal(base.hostname, '127.0.0.1');
const browser = await chromium.launch({ executablePath: '/usr/bin/google-chrome', headless: true });
const outcomes = [];
try {
  for (const javaScriptEnabled of [true, false]) {
    const context = await browser.newContext({ javaScriptEnabled });
    const page = await context.newPage();
    const indexRequests = [];
    page.on('request', request => { if (request.url().includes('/search-index/')) indexRequests.push(request.url()); });
    await page.goto(new URL('observables/example/', base).href, { waitUntil: 'load' });
    assert.equal(await page.locator('#filter').count(), 0, 'observable conditions must not be individually filtered');
    assert.ok((await page.locator('article').innerText()).includes('fixture.mode = explicit'));
    const link = page.getByRole('link', { name: 'Champ source.nat.ip', exact: true });
    assert.equal(await link.getAttribute('href'), `${base.pathname}targets/page/3/#entry-120`);
    await link.click();
    await page.waitForLoadState('load');
    assert.ok((await page.locator('#entry-120').innerText()).includes('source.nat.ip'));
    assert.equal(await page.locator('article tbody tr').count(), 21);
    assert.equal(indexRequests.length, 0, 'direct field navigation must not download a search index');
    if (javaScriptEnabled) assert.equal(await page.locator('#filter').inputValue(), '');
    outcomes.push({ javaScriptEnabled, direct_page: 3, correct_anchor: true, lazy_index: true });
    await context.close();
  }
  console.log(JSON.stringify({ status: 'observable_field_link_uses_bounded_static_page',
    scope: 'synthetic presentation fixture, not native observable qualification', base: base.pathname, outcomes }));
} finally { await browser.close(); }
