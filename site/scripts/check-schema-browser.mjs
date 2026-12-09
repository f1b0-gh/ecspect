import assert from 'node:assert/strict';
import { chromium } from '@playwright/test';
import { checkMappingScope } from './check-mapping-scope.mjs';
import { comparison } from './version-comparison.mjs';

const base = new URL(process.env.ECSPECT_SITE_URL);
const {manifest,pair} = comparison();
const {from_version:previous,to_version:latest} = manifest;
const browser = await chromium.launch({executablePath:process.env.CHROME_PATH || '/usr/bin/google-chrome'});
const sdkCompositeJourneys = [];
const mappingFilters = [];
async function nativeCompositeRecipes(context) {
  const catalogue = new URL('observables/', base);
  const page = await context.newPage();
  const composites = new Map();
  try {
    const response = await page.goto(catalogue.href);
    if (response.status() === 404 && ['127.0.0.1','localhost','[::1]'].includes(catalogue.hostname)) return composites;
    assert.equal(response.status(), 200, 'native observable catalogue must be readable');
    const inventory = page.locator('[data-inventory]');
    if (!await inventory.count()) {
      assert.match(await page.locator('article').innerText(), /Aucune déclaration d’observable dans ce catalogue/);
      return composites;
    }
    const total = Number(await inventory.getAttribute('data-total'));
    assert.ok(Number.isInteger(total) && total > 0);
    const seen = new Set();
    while (true) {
      const table = inventory.locator('article table');
      const headers = await table.locator('thead th').allTextContents();
      const kind = headers.indexOf('Nature');
      assert.ok(kind >= 0, 'native observable inventory must identify recipe kinds');
      const rows = await table.locator('tbody tr').evaluateAll((rows, kind) => rows.map(row => {
        const link = row.cells[0].querySelector('a');
        return {name:link.textContent.trim(), href:link.href, kind:row.cells[kind].textContent.trim()};
      }), kind);
      assert.ok(rows.length, 'native observable inventory page must contain recipes');
      for (const row of rows) {
        assert.ok(!seen.has(row.name), 'duplicate native observable ' + row.name);
        seen.add(row.name);
        if (row.kind === 'Composite') composites.set(row.name, row.href);
      }
      const next = inventory.locator('[data-pages]').getByRole('link',{name:'Suivant',exact:true});
      if (!await next.count()) break;
      const destination = await next.evaluate(link => link.href);
      await next.click();
      await page.waitForURL(destination, {waitUntil:'domcontentloaded'});
    }
    assert.equal(seen.size, total, 'native pagination must cover the entire observable inventory');
    return composites;
  } finally { await page.close(); }
}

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
      assert.equal(await page.locator('h1').innerText(),'ECSpect catalogue');
      assert.match(await page.locator('article').innerText(),/Does your data source deliver the fields and relationships a detection needs/);
      assert.ok(await page.locator('article').getByRole('link',{name:'Authentication',exact:true}).isVisible());
      assert.ok(requests.every(req => ['document','stylesheet'].includes(req.resourceType())), 'homepage must load only HTML and CSS');
      const proof = page.locator('article').getByRole('link',{name:'Inspect the Authentication mapping',exact:true});
      if (base.hostname !== 'localhost' && base.hostname !== '127.0.0.1' || process.env.ECSPECT_EXPECT_SDK_COMPOSITES) assert.equal(await proof.count(),1);
      if (await proof.count()) {
        const destination = await proof.getAttribute('href');
        await proof.click();
        await page.waitForURL(new URL(destination,base).href,{waitUntil:'domcontentloaded'});
        assert.equal(await page.locator('html').getAttribute('lang'), 'en');
        const section = page.locator('#authentication-source-ip');
        const original = section.getByRole('link',{name:'Read the original correspondence record (French)',exact:true});
        assert.match(await original.getAttribute('href'), /\/correspondences\/[a-f0-9]{64}\/rows\/\d+\/$/);
        const evidence = await section.innerText();
        assert.match(evidence,/class:authentication\.src_endpoint\.ip/);
        assert.match(evidence,/source\.ip/);
        await page.goto(base.href);
      }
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
      const beforeType = requests.length;
      await page.getByRole('link',{name:'Hostname',exact:true}).click();
      assert.equal(new URL(page.url()).pathname,base.pathname + 'versions/' + previous + '/observables/1-hostname/');
      assert.equal(await page.locator('h1').innerText(),'Hostname');
      assert.match(await page.locator('article').innerText(),/Type ID 1[\s\S]*fully qualified domain name/);
      await release.getByRole('link',{name:latest,exact:true}).click();
      assert.equal(new URL(page.url()).pathname,base.pathname + 'versions/' + latest + '/observables/1-hostname/');
      assert.ok(requests.slice(beforeType).every(req => !req.url().includes('/fields/type_id/')));
      await page.goto(base.href);
      await page.locator('header').getByRole('link',{name:'Observables',exact:true}).click();
      const observableIndex = new URL('versions/' + latest + '/observables/',base).href;
      assert.equal(page.url(),observableIndex);
      const collection = page.locator('section#composite-observables');
      const native = await nativeCompositeRecipes(context);
      const links = await collection.locator('li a').evaluateAll(anchors => anchors.map(a => [a.textContent.trim(), a.href]));
      assert.equal(links.length, native.size, observableIndex + ' must list every native composite');
      assert.deepEqual(new Map(links), native, 'versioned composite names and destinations must match the native catalogue');
      if (process.env.ECSPECT_EXPECT_SDK_COMPOSITES) assert.equal(native.size,Number(process.env.ECSPECT_EXPECT_SDK_COMPOSITES));
      if (native.size) {
        const beforeRecipes = requests.length;
        await page.goto(observableIndex);
        assert.ok(await collection.getByRole('link',{name:'ip-port',exact:true}).isVisible());
        await page.getByRole('link',{name:'Composite observables',exact:true}).click();
        assert.equal(page.url(),observableIndex + '#composite-observables');
        for (const [recipe,components] of [['ip-port',['ip','port']],['account',['user','user-domain']]]) {
          await collection.getByRole('link',{name:recipe,exact:true}).click();
          assert.equal(page.url(),new URL('observables/' + recipe + '/',base).href);
          assert.match(await page.locator('article').innerText(),/Composite/);
          for (const name of components) {
            const row = page.getByRole('row').filter({has:page.getByRole('link',{name,exact:true})}).filter({hasText:'Requis'});
            assert.equal(await row.count(),1);
          }
          await page.goto(observableIndex);
        }
        assert.ok(requests.slice(beforeRecipes).every(req => !req.url().includes('/fields/type_id/')));
        sdkCompositeJourneys.push({javaScriptEnabled,compositeLinks:native.size,recipes:['ip-port','account']});
      }
      await page.locator('header').getByRole('link',{name:'Compare releases'}).click();
      assert.ok((await page.locator('article').innerText()).includes(manifest.total.toLocaleString('en-US')));
      await page.getByRole('link',{name:'Compare OCSF ' + previous + ' → ' + latest,exact:true}).click();
      assert.equal(new URL(page.url()).pathname,base.pathname + 'versions/' + pair + '/');
      await page.locator('header').getByRole('link',{name:'How it works'}).click();
      assert.match(await page.locator('article').innerText(),/ecspect export-json-schema/);
      for (const [version, name] of [[previous,'Airborne Broadcast Activity'], [latest,'Drone Flights Activity']]) {
        mappingFilters.push({version,javaScriptEnabled,counts:await checkMappingScope(page,base,version,javaScriptEnabled ? process.env.ECSPECT_SCOPE_CAPTURE : undefined)});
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
        await page.getByRole('checkbox',{name:'Show unsupported (OCSF only)'}).check();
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
  console.log(JSON.stringify({latest,previous,jsAndNoJs:true,ownerEnum:true,observableType:true,mappingFilters,sdkCompositeJourneys,comparison:true,homeOnlyHtmlAndCss:true}));
} finally { await browser.close(); }
