import assert from 'node:assert/strict';
import { chromium } from '@playwright/test';
const origin = process.env.ECSPECT_SITE_URL;
if (!origin) throw new Error('ECSPECT_SITE_URL must name the owned preview, including deployment base');
const base = new URL(origin.endsWith('/') ? origin : `${origin}/`);
const browser = await chromium.launch({executablePath: process.env.CHROME_PATH || '/usr/bin/google-chrome', headless: true});
const failures = [];
try {
  const page = await browser.newPage();
  page.on('pageerror', e => failures.push(String(e)));
  page.on('response', response => { if (response.status() >= 400) failures.push(`${response.status()} ${response.url()}`); });
  for (const route of ['', 'classes/authentication/', 'objects/win/reg_key/', 'catalogue/', 'targets/']) {
    const response = await page.goto(new URL(route, base).href);
    assert.equal(response?.status(), 200, route);
    await page.locator('h1').waitFor();
    assert.ok(await page.locator('h1').innerText());
    if (!route && await page.locator('.release-switch').count()) {
      assert.match(await page.locator('h1').innerText(), /^OCSF \d+\.\d+\.\d+/);
      continue;
    }
    const source = page.getByRole('link', {name:'Source OKF',exact:true});
    const raw = await source.getAttribute('href');
    assert.ok(raw?.startsWith(base.pathname), 'raw source must retain deployment base');
    assert.equal((await page.request.get(new URL(raw, base).href)).status(), 200);
  }
  await page.goto(new URL('classes/authentication/', base).href);
  const rows = page.locator('article tbody tr:visible');
  const total = await rows.count();
  await page.locator('#filter').fill('no-such-normalization-field-928472');
  assert.equal(await rows.count(), 0);
  await page.locator('#filter').fill('');
  assert.equal(await rows.count(), total);
  assert.ok(total > 0);
  await page.setViewportSize({width:390,height:844});
  assert.equal(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth), true, 'mobile page overflow');
  const noScript = await browser.newContext({javaScriptEnabled:false});
  const staticPage = await noScript.newPage();
  await staticPage.goto(base.href);
  assert.match(await staticPage.locator('article').innerText(), /Event classes by category|non certifiée/);
  await noScript.close();
  assert.deepEqual(failures, []);
  console.log(JSON.stringify({routes:5,filter:true,mobile:true,noJavaScript:true,errors:failures,base:base.pathname}));
} finally { await browser.close(); }
