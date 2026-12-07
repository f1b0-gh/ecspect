import assert from 'node:assert/strict';
import { chromium } from '@playwright/test';
import { comparison } from './version-comparison.mjs';

const base = new URL(process.env.ECSPECT_SITE_URL);
const {manifest,pair} = comparison();
const {from_version:previous,to_version:latest} = manifest;
const browser = await chromium.launch({executablePath:process.env.CHROME_PATH || '/usr/bin/google-chrome'});
try {
  for (const javaScriptEnabled of [false,true]) {
    const context = await browser.newContext({javaScriptEnabled, viewport:{width:390,height:844}});
    try {
      const page = await context.newPage();
      const requests = [];
      const failures = [];
      page.on('request',req => requests.push(req));
      page.on('pageerror',error => failures.push(error.message));
      page.on('response',resp => { if (!resp.ok() && resp.status() >= 400) failures.push(String(resp.status()) + ' ' + resp.url()); });
      await page.goto(base.href);
      assert.equal(await page.locator('h1').innerText(),'OCSF ' + latest);
      assert.ok(await page.locator('article').getByRole('link',{name:'Authentication',exact:true}).isVisible());
      assert.ok(requests.every(req => ['document','stylesheet'].includes(req.resourceType())), 'homepage must load only HTML and CSS');
      await page.locator('article').getByRole('link',{name:'Authentication',exact:true}).click();
      const release = page.getByRole('navigation',{name:'Schema release'});
      await release.getByRole('link',{name:previous,exact:true}).click();
      assert.equal(new URL(page.url()).pathname,base.pathname + 'versions/' + previous + '/classes/authentication/');
      if (javaScriptEnabled) {
        await page.locator('#filter').fill('severity_id');
        assert.equal(await page.locator('#field-time').isVisible(),false);
      }
      await page.locator('#field-severity_id summary').click();
      assert.match(await page.locator('#field-severity_id-value-4').innerText(),/High/);
      await page.locator('#field-severity_id').getByRole('link',{name:'severity_id'}).click();
      assert.ok(new URL(page.url()).pathname.startsWith(base.pathname + 'versions/' + previous + '/dictionary/owners/classes/authentication/'));
      assert.match(await page.locator('#value-4').innerText(),/High/);
      await page.locator('header').getByRole('link',{name:'Observables',exact:true}).click();
      assert.ok(new URL(page.url()).pathname.endsWith('/' + previous + '/observables/'));
      await page.getByRole('link',{name:'Hostname',exact:true}).click();
      assert.match(await page.locator(':target').innerText(),/Hostname/);
      await page.locator('header').getByRole('link',{name:'Compare releases'}).click();
      assert.ok((await page.locator('article').innerText()).includes(manifest.total.toLocaleString('en-US')));
      await page.getByRole('link',{name:'Compare OCSF ' + previous + ' → ' + latest,exact:true}).click();
      assert.equal(new URL(page.url()).pathname,base.pathname + 'versions/' + pair + '/');
      await page.locator('header').getByRole('link',{name:'How it works'}).click();
      assert.match(await page.locator('article').innerText(),/ecspect export-json-schema/);
      for (const [version, name] of [[previous,'Airborne Broadcast Activity'], [latest,'Drone Flights Activity']]) {
        const objects = new URL('versions/' + version + '/objects/', base);
        await page.goto(new URL('versions/' + version + '/dictionary/', base).href);
        await page.waitForURL(objects.href);
        assert.equal(await page.locator('header').getByRole('link', {name:'Attributes', exact:true}).count(), 0);
        await page.locator('article').getByRole('link', {name:'Observable', exact:true}).click();
        await page.locator('#field-type_id').getByRole('link', {name:'type_id', exact:true}).click();
        assert.match(await page.locator('#value-1').innerText(), /Hostname/);
        await page.getByRole('link', {name:'Back to object', exact:true}).click();
        await page.waitForURL(new URL('observable/#field-type_id', objects).href);
        await page.goto(new URL('versions/' + version + '/classes/', base).href);
        const group = page.locator('section.owner-group').filter({has:page.getByRole('heading', {name:'Unmanned Systems Unsupported by ECSpect', exact:true})});
        await group.getByRole('link', {name, exact:true}).click();
        assert.equal(await page.locator('h1 + aside[data-mapping-exclusion] strong').innerText(), 'Unsupported by ECSpect');
        assert.ok(await page.getByRole('heading', {name:'Attributes', exact:true}).isVisible());
      }
      assert.equal(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth),true);
      assert.ok(requests.every(req => !/\/search-index\/|\.ncl$|\.json(?:\.gz)?$/.test(req.url())));
      assert.deepEqual(failures,[]);
    } finally { await context.close(); }
  }
  console.log(JSON.stringify({latest,previous,jsAndNoJs:true,ownerEnum:true,observableType:true,comparison:true,homeOnlyHtmlAndCss:true}));
} finally { await browser.close(); }
