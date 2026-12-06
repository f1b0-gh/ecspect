import assert from 'node:assert/strict';
import { chromium } from '@playwright/test';
import { comparison } from './version-comparison.mjs';

const base = new URL(process.env.ECSPECT_SITE_URL);
assert.ok(base.pathname.endsWith('/'));
const { pair, manifest, bySection, files } = comparison();
const section = bySection.find(section => section.key === 'observables');
const group = section.groups[0];
const change = group.changes[0];
const browser = await chromium.launch({ executablePath: process.env.CHROME_PATH || '/usr/bin/google-chrome', headless: true });
try {
  for (const javaScriptEnabled of [true, false]) {
    const context = await browser.newContext({ javaScriptEnabled, viewport: { width: 390, height: 844 } });
    const page = await context.newPage();
    const requests = [];
    page.on('request', request => requests.push(request.url()));
    await page.goto(base.href, { waitUntil: 'networkidle' });
    assert.ok(requests.every(url => !url.includes('/versions/')));
    await page.getByRole('navigation', { name: 'Navigation principale' }).getByRole('link', {name:'Versions',exact:true}).click();
    assert.equal(await page.locator('h1').innerText(), 'OCSF versions');
    assert.ok((await page.locator('article').innerText()).includes(String(manifest.total)));
    if (process.env.ECSPECT_EXPECTED_OCSF_VERSION) {
      assert.equal(await page.locator('article > p').first().innerText(),
        `The active catalogue documents OCSF ${process.env.ECSPECT_EXPECTED_OCSF_VERSION}.`);
    }
    await page.getByRole('link', { name:'OCSF observables', exact:true }).click();
    await page.getByRole('link', { name:group.label, exact:true }).click();
    await page.getByRole('link', { name:change.path, exact:true }).click();
    assert.equal(await page.locator('h1').innerText(), change.path);
    const values = await page.locator('pre code').allTextContents();
    assert.deepEqual(values, [JSON.stringify(change.before,null,2), JSON.stringify(change.after,null,2)]);
    assert.equal(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth), true);
    assert.ok(requests.every(url => !url.includes(`/versions/${pair}/data/`)), 'browsing must not fetch raw comparison files');
    for (const [file, raw] of files) {
      const response = await context.request.get(new URL(`versions/${pair}/data/${file}`, base).href);
      assert.equal(response.status(), 200, file);
      assert.deepEqual(await response.body(), Buffer.from(raw), file);
    }
    await context.close();
  }
  console.log(JSON.stringify({ base: base.pathname, changes: manifest.total, source_files: files.size,
    inactive_on_homepage: true, exact_values: true, exact_downloads: true, mobile: true, no_javascript: true }));
} finally { await browser.close(); }
