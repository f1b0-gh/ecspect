import assert from 'node:assert/strict';
import { chromium } from '@playwright/test';

const base = new URL(process.env.ECSPECT_SITE_URL);
assert.equal(base.hostname, '127.0.0.1');
const active = process.env.ECSPECT_EXPECTED_OCSF_VERSION;
const browser = await chromium.launch({ executablePath: process.env.CHROME_PATH, headless: true });
const outcomes = [];
try {
  for (const javaScriptEnabled of [false,true]) {
    const context = await browser.newContext({ javaScriptEnabled });
    try {
      const page = await context.newPage();
      const downloads = [];
      page.on('request', request => {
        if (/\/search-index\/|mapping-review\.json|\/okf\/.*\.ncl$/.test(request.url())) downloads.push(request.url());
      });
      await page.goto(new URL('classes/authentication/', base).href);
      const owner = page.locator('#field-severity_id');
      const summary = owner.locator('details > summary');
      await summary.focus();
      await page.keyboard.press('Enter');
      const value = owner.locator('#field-severity_id-value-4');
      assert.ok(await value.isVisible());
      assert.match(await value.innerText(), /4 High/);
      assert.match(await value.innerText(), /Action is required immediately\./);
      const deepLink = new URL('classes/authentication/#field-severity_id-value-4', base);
      await page.goto('about:blank');
      await page.goto(deepLink.href);
      assert.ok(await value.isVisible());
      await value.getByRole('link', {name:'4', exact:true}).click();
      assert.equal(page.url(), deepLink.href);
      await value.getByRole('link', {name:'High', exact:true}).click();
      assert.equal(new URL(page.url()).hash, '#value-4');
      assert.match(await page.locator('#value-4').innerText(), /High/);
      await page.goto(new URL('classes/authentication/', base).href);
      const ownerLink = page.locator('#field-severity_id').getByRole('link', {name:'severity_id', exact:true});
      await ownerLink.focus();
      await page.keyboard.press('Enter');
      await page.waitForURL(new URL('versions/' + active + '/dictionary/owners/classes/authentication/fields/severity_id/', base).href);
      const answer = await page.locator('#value-4').innerText();
      assert.match(answer, /High/);
      assert.match(answer, /Action is required immediately\./);
      for (const version of ['1.9.0','1.10.0']) {
        await page.goto(new URL('versions/' + version + '/dictionary/', base).href);
        await page.waitForURL(new URL('versions/' + version + '/objects/', base).href);
        await page.locator('article').getByRole('link',{name:'Observable',exact:true}).click();
        await page.locator('#field-type_id').getByRole('link',{name:'type_id',exact:true}).click();
        assert.equal(await page.locator('article h1').innerText(), 'type_id');
        assert.match(await page.locator('#value-1').innerText(), /Hostname/);
        await page.getByRole('link',{name:'Back to object',exact:true}).click();
        assert.equal(new URL(page.url()).hash, '#field-type_id');
      }
      await page.goto(new URL('objects/occurrence_details/', base).href);
      const mapping = page.locator('article a[href*="/mappings/"]').first();
      const count = Number((await mapping.innerText()).match(/^\d+/)?.[0]);
      assert.ok(count > 32);
      await mapping.click();
      assert.equal(await page.locator('article a[href*="/correspondences/"]').count(), count);
      assert.deepEqual(downloads, []);
      outcomes.push({javaScriptEnabled, active, same_owner_and_enum:true, historical_versions:2, mapping_links:count});
    } finally { await context.close(); }
  }
  console.log(JSON.stringify({base:base.pathname,outcomes}));
} finally { await browser.close(); }
