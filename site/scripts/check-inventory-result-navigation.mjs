import assert from 'node:assert/strict';
import { chromium } from '@playwright/test';

const base = new URL(process.env.ECSPECT_SITE_URL);
assert.equal(base.hostname, '127.0.0.1');
const browser = await chromium.launch({ executablePath: '/usr/bin/google-chrome', headless: true });
const cases = [];
try {
  for (const inventory of ['targets/', 'catalogue/']) {
    const context = await browser.newContext();
    const page = await context.newPage();
    const indexes = [];
    page.on('request', request => { if (request.url().includes('/search-index/')) indexes.push(request.url()); });
    await page.goto(new URL(inventory, base).href, { waitUntil: 'load' });
    const row = page.locator('#entry-0');
    const label = (await row.locator('td').first().innerText()).trim();
    for (const method of ['click', 'keyboard']) {
      await page.locator('#filter').fill(label);
      await page.locator('[data-inventory][data-state="ready"]').waitFor();
      const result = page.locator('[data-search-results]').getByRole('link', { name: label, exact: true });
      assert.equal(await result.count(), 1);
      if (method === 'click') await result.click();
      else { await result.focus(); await page.keyboard.press('Enter'); }
      await page.waitForURL(url => url.hash === '#entry-0');
      assert.equal(await row.isVisible(), true, 'selected same-page row must be visible');
      assert.equal(await page.locator('[data-search-results]').isVisible(), false);
      assert.equal(await page.locator('#filter').inputValue(), '');
      assert.equal(await page.locator('[data-inventory]').getAttribute('data-state'), 'idle');
      assert.equal(await row.evaluate(element => document.activeElement === element), true,
        'keyboard focus must follow the selected row');
      assert.equal(indexes.length, 1, 'following a local result must reuse the loaded index');
      cases.push({ inventory, method, already_same_fragment: method === 'keyboard' });
    }
    await page.goto(new URL(`${inventory}page/2/`, base).href, { waitUntil: 'load' });
    const distantLabel = (await page.locator('#entry-50 td').first().innerText()).trim();
    await page.goto(new URL(inventory, base).href, { waitUntil: 'load' });
    await page.locator('#filter').fill(distantLabel);
    await page.locator('[data-inventory][data-state="ready"]').waitFor();
    await page.locator('[data-search-results]').getByRole('link', { name: distantLabel, exact: true }).click();
    await page.waitForURL(url => url.pathname === `${base.pathname}${inventory}page/2/` && url.hash === '#entry-50');
    assert.equal(await page.locator('#entry-50').isVisible(), true);
    assert.equal(await page.locator('[data-inventory]').getAttribute('data-state'), 'idle');
    cases.push({ inventory, method: 'click', destination_page: 2 });
    await context.close();
  }
  console.log(JSON.stringify({ status: 'same_page_result_navigation_passed', base: base.pathname, cases }));
} finally { await browser.close(); }
