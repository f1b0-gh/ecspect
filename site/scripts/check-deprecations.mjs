import assert from 'node:assert/strict';
import { chromium } from '@playwright/test';
import { deprecations, deprecationRoot, itemUrl, messageParts, pageSize, pageUrl } from './deprecations.mjs';
const base = new URL(process.env.ECSPECT_SITE_URL);
const report = deprecations();
const browser = await chromium.launch({executablePath:process.env.CHROME_PATH || '/usr/bin/google-chrome',headless:true});
const dns = '/classes/dns_zone_transfer_activity/attributes/proxy';
const evidence = [];
try {
  for (const javaScriptEnabled of [true,false]) {
    const context = await browser.newContext({javaScriptEnabled, viewport:{width:390,height:844}});
    const page = await context.newPage();
    const errors = [], requests = [];
    page.on('pageerror', error => errors.push(String(error)));
    page.on('response', response => { if (response.status() >= 400) errors.push(`${response.status()} ${response.url()}`); });
    page.on('request', request => requests.push(request.url()));
    await page.goto(base.href);
    await page.getByRole('navigation',{name:'Navigation principale'}).getByRole('link',{name:'Versions',exact:true}).click();
    await page.getByRole('link',{name:'OCSF 1.10.0 deprecations',exact:true}).click();
    for (const release of report.releases) {
      const root = deprecationRoot(base.pathname,release.version);
      await page.goto(new URL(root,base).href);
      const seen = new Set();
      for (let n = 1; n <= Math.ceil(release.active.length / pageSize); n++) {
        assert.equal(new URL(page.url()).pathname,pageUrl(root,n));
        const pointers = await page.locator('article tbody a').allTextContents();
        assert.ok(pointers.length <= pageSize);
        for (const pointer of pointers) { assert.ok(!seen.has(pointer)); seen.add(pointer); }
        if (seen.size < release.active.length) await page.getByRole('link',{name:'Next',exact:true}).click();
      }
      assert.deepEqual(seen,new Set(release.active.map(entry => entry.pointer)));
    }
    const after = report.release('1.10.0');
    for (const pointer of [dns,'/dictionary/attributes/coordinates','/classes/security_finding','/classes/data_security_finding/attributes/activity_id/enum/4']) {
      const row = after.entries.get(pointer);
      await page.goto(new URL(itemUrl(base.pathname,after.version,pointer), base).href);
      assert.equal(await page.locator('h1').innerText(),pointer);
      assert.equal(await page.locator('[data-deprecation-message]').textContent(),messageParts(row.annotation.message).map(p=>p.code ?? p.text).join(''));
      assert.equal(await page.getByRole('heading',{name:`Deprecated since OCSF ${row.annotation.since}`}).count(),1);
      assert.deepEqual(await page.locator('[data-successors] li code').allTextContents(),row.successors.map(s=>s.reference));
      assert.ok(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth));
    }
    await page.goto(new URL(itemUrl(base.pathname,after.version,dns),base).href);
    await page.getByRole('link',{name:'proxy_endpoint',exact:true}).click();
    assert.equal(await page.locator('h1').innerText(),dns + '_endpoint');
    const target = after.targets.get(dns + '_endpoint');
    const raw = await page.getByRole('link',{name:'Download the exact compiled value as JSON'}).getAttribute('href');
    assert.deepEqual(await (await context.request.get(new URL(raw,base).href)).json(),target.value);
    await page.goBack();
    await page.getByRole('link',{name:'/dictionary/attributes/proxy',exact:true}).click();
    assert.ok(new URL(page.url()).pathname.includes('/ocsf-1.9.0/deprecations/'));
    await page.goBack();
    await page.getByRole('link',{name:'View this item in OCSF 1.9.0',exact:true}).click();
    assert.ok((await page.locator('article').innerText()).includes('This occurrence did not exist in this release.'));
    if (process.env.ECSPECT_EXPECTED_OCSF_VERSION === '1.10.0' && process.env.ECSPECT_TEST_NATIVE_DEPRECATIONS === '1') {
      await page.goto(new URL('classes/dns_zone_transfer_activity/',base).href);
      const notice = page.getByRole('complementary',{name:'OCSF deprecations'});
      await notice.getByRole('link',{name:dns,exact:true}).waitFor();
      const marker = page.locator('article tbody tr').filter({has:page.locator('td:first-child').filter({hasText:/^proxy\s/})})
        .getByRole('link',{name:'Deprecated attribute',exact:true});
      await marker.click();
      assert.equal(await page.locator('h1').innerText(),dns);
    }
    assert.ok(requests.every(url => !url.endsWith('/versions/deprecations.json')));
    assert.deepEqual(errors,[]);
    evidence.push({javaScriptEnabled, before:191,after:192,exactMessages:true,allSuccessors:true,inherited:true,history:true,source:true});
    for (const {pair,raw} of report.reports) {
      const file = await context.request.get(new URL(`versions/${pair}/deprecations.json`,base).href);
      assert.equal(file.status(),200);
      assert.deepEqual(await file.body(),Buffer.from(raw));
    }
    const original = await context.request.get(new URL('versions/deprecations.json',base).href);
    assert.deepEqual(await original.body(),Buffer.from(report.reports[0].raw));
    await context.close();
  }
  console.log(JSON.stringify({base:base.pathname, browser:browser.version(),evidence}));
} finally { await browser.close(); }
