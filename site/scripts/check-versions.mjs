import assert from 'node:assert/strict';
import { chromium } from '@playwright/test';
import {comparisons, sectionNames} from './version-comparison.mjs';

const base = new URL(process.env.ECSPECT_SITE_URL);
assert.ok(base.pathname.endsWith('/'));
const reports = comparisons();
const browser = await chromium.launch({ executablePath: process.env.CHROME_PATH || '/usr/bin/google-chrome', headless: true });
try {
  for (const javaScriptEnabled of [true, false]) {
    const context = await browser.newContext({ javaScriptEnabled, viewport: { width: 390, height: 844 } });
    const page = await context.newPage();
    const requests = [];
    page.on('request', request => requests.push(request.url()));
    await page.goto(base.href, { waitUntil: 'networkidle' });
    assert.ok(requests.every(url => !url.includes('/versions/')));
    const versionFirst = await page.locator('.release-switch').count() > 0;
    await page.locator('header').getByRole('link',{name:versionFirst ? 'Compare releases' : 'Versions',exact:true}).click();
    assert.equal(await page.locator('h1').innerText(), versionFirst ? 'Compare OCSF releases' : 'OCSF versions');
    const text = (await page.locator('article').innerText()).replaceAll(',', '');
    assert.ok(text.includes(String(reports.at(-1).manifest.total)));
    if (!versionFirst && process.env.ECSPECT_EXPECTED_OCSF_VERSION) {
      assert.equal(await page.locator('article > p').first().innerText(),
        `The active catalogue documents OCSF ${process.env.ECSPECT_EXPECTED_OCSF_VERSION}.`);
    }
    for (const {pair, manifest, bySection, files} of reports) {
      await page.goto(new URL('versions/',base).href);
      const label = `OCSF ${manifest.from_version} → ${manifest.to_version}`;
      await page.getByRole('link',{name:versionFirst || reports.length > 1 ? 'Compare ' + label : label,exact:true}).click();
      assert.equal(new URL(page.url()).pathname, `${base.pathname}versions/${pair}/`);
      const section = bySection.find(section => section.key === 'observables' && section.groups.length) ?? bySection.find(section => section.groups.length);
      if (section) {
        const group = section.groups[0], change = group.changes[0];
        await page.locator('article').getByRole('link', {name:sectionNames[section.key],exact:true}).click();
        await page.getByRole('link', {name:group.label,exact:true}).click();
        await page.getByRole('link', {name:change.path,exact:true}).click();
        assert.equal(await page.locator('h1').innerText(),change.path);
        const values = ['before','after'].filter(field => Object.hasOwn(change,field)).map(field => JSON.stringify(change[field],null,2));
        assert.deepEqual(await page.locator('pre code').allTextContents(),values);
      }
      assert.equal(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth), true);
      assert.ok(requests.every(url => !url.includes(`/versions/${pair}/data/`)), 'browsing must not fetch raw comparison files');
      for (const [file, raw] of files) {
        const response = await context.request.get(new URL(`versions/${pair}/data/${file}`, base).href);
        assert.equal(response.status(),200,file);
        assert.deepEqual(await response.body(),Buffer.from(raw),file);
      }
    }
    await context.close();
  }
  console.log(JSON.stringify({ base: base.pathname, pairs:reports.map(({pair,manifest,files}) => ({pair,changes:manifest.total,source_files:files.size})),
    inactive_on_homepage: true, exact_values: true, exact_downloads: true, mobile: true, no_javascript: true }));
} finally { await browser.close(); }
