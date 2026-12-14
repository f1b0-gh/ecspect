import assert from 'node:assert/strict';
import { chromium } from '@playwright/test';
const base = new URL(process.env.ECSPECT_SITE_URL);
assert.ok(base.pathname.endsWith('/'));
const browser = await chromium.launch({executablePath:process.env.CHROME_PATH || '/usr/bin/google-chrome',headless:true});
const failures=[];
let recipes=0;
try {
  for (const javaScriptEnabled of [true,false]) {
    const context=await browser.newContext({javaScriptEnabled,viewport:{width:390,height:844}});
    const page=await context.newPage();
    const indexRequests=[];
    page.on('request',request=>{if(request.url().includes('/search-index/'))indexRequests.push(request.url());});
    page.on('pageerror',error=>failures.push(String(error)));
    page.on('response',response=>{if(response.status()>=400)failures.push(`${response.status()} ${response.url()}`);});
    assert.equal((await page.goto(base.href))?.status(),200);
    const navigation=page.getByRole('navigation',{name:/^(Main navigation|Navigation principale)$/});
    const observables=navigation.getByRole('link',{name:'Observables',exact:true});
    assert.equal(await observables.count(),1,'primary navigation must expose observables');
    await observables.click();
    if (new URL(page.url()).pathname.includes('/versions/')) {
      await page.getByRole('link',{name:'ECSpect SDK extraction recipes',exact:true}).click();
    }
    assert.equal(new URL(page.url()).pathname,`${base.pathname}observables/`);
    assert.equal(await page.locator('h1').innerText(),'Observables');
    const inventory=page.locator('[data-inventory]');
    recipes=Number(await inventory.getAttribute('data-total'));
    assert.equal(recipes,Number(process.env.ECSPECT_OBSERVABLE_COUNT || 268));
    assert.ok(await page.locator('article tbody tr').count()<=50);
    assert.equal(indexRequests.length,0,'opening observable inventory must not load its index');
    if(javaScriptEnabled){
      const filter=page.getByRole('searchbox');
      await filter.fill('source.nat.ip');
      await page.locator('[data-inventory][data-state="ready"]').waitFor();
      const results=page.locator('[data-search-results] li a');
      assert.ok(await results.count()>0 && await results.count()<=50);
      await filter.fill('no-such-observable-928472');
      await page.waitForFunction(()=>document.querySelector('[data-inventory]')?.dataset.state==='ready' &&
        document.querySelector('[data-search-results] ul')?.children.length===0);
      await filter.fill('');
      await page.locator('[data-inventory][data-state="idle"]').waitFor();
      assert.equal(indexRequests.length,1,'search index must be reused');
    }
    let compositeHref;
    const seen=new Set();
    while(true){
      const rows=page.locator('article tbody tr');
      assert.ok(await rows.count()<=50);
      for(const label of await rows.locator('td:first-child').allTextContents()){
        assert.ok(!seen.has(label),'observable must appear on exactly one inventory page');seen.add(label);
      }
      const composite=rows.filter({hasText:'Composite'}).first().getByRole('link').first();
      if(!compositeHref && await composite.count())compositeHref=await composite.getAttribute('href');
      const next=page.locator('[data-pages]').getByRole('link',{name:'Suivant',exact:true});
      if(!await next.count())break;
      await next.click();await page.waitForLoadState('load');
    }
    assert.equal(seen.size,recipes,'static pages must expose the entire registry');
    assert.equal(indexRequests.length,javaScriptEnabled?1:0,'pagination must not fetch an index');
    assert.ok(compositeHref);await page.goto(new URL(compositeHref,base).href);
    assert.ok(new URL(page.url()).pathname.startsWith(`${base.pathname}observables/`));
    const article=page.locator('article');
    assert.ok((await article.innerText()).includes('Associations et occurrences'));
    assert.ok((await article.innerText()).includes('historique'));
    assert.ok((await article.innerText()).includes('Registre SDK'));
    assert.ok(await article.locator('a[href*="/observables/"]').count()>0,'component navigation missing');
    const raw=await page.getByRole('link',{name:'Source OKF',exact:true}).getAttribute('href');
    assert.ok(raw?.startsWith(base.pathname));assert.equal((await page.request.get(new URL(raw,base).href)).status(),200);
    assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth<=window.innerWidth),true,'mobile overflow');
    await page.goto(new URL('observables/cve-id/',base).href);
    assert.equal(await page.getByRole('searchbox').count(),0,'recipe conditions must not be independently filtered');
    assert.ok((await page.locator('article').innerText()).includes('vulnerability.enumeration = CVE'));
    assert.ok((await page.locator('article').innerText()).includes('vulnerability.id'));
    await page.goto(new URL('observables/ip/',base).href);
    const field=page.locator('article a[href*="/targets/"][href*="#entry-"]').first();
    assert.equal(await field.count(),1,'observable field must link to its catalogue entry');
    const fieldName=(await field.innerText()).trim();
    const destination=new URL(await field.getAttribute('href'),base);
    assert.ok(fieldName && /^#entry-\d+$/.test(destination.hash));
    const fieldIndexRequests=[];
    const trackIndex=request=>{if(request.url().includes('/search-index/'))fieldIndexRequests.push(request.url());};
    page.on('request',trackIndex);
    await field.click();
    await page.waitForLoadState('load');
    assert.equal(new URL(page.url()).href,destination.href);
    assert.ok((await page.locator(destination.hash).innerText()).includes(fieldName));
    assert.ok(await page.locator('article tbody tr').count()<=50);
    assert.deepEqual(fieldIndexRequests,[],'direct field navigation must not load an index');
    page.off('request',trackIndex);
    if(javaScriptEnabled)assert.equal(await page.getByRole('searchbox').inputValue(),'');
    await page.goto(new URL('observables-ocsf/',base).href);
    const reverseTotal=Number(await page.locator('[data-inventory]').getAttribute('data-total'));
    assert.equal(reverseTotal,Number(process.env.ECSPECT_OCSF_OBSERVABLE_COUNT || 52));
    const reverseSeen=new Set();let reverseHref;
    while(true){
      const rows=page.locator('article tbody tr');assert.ok(await rows.count()<=50);
      for(const label of await rows.locator('td:first-child').allTextContents()){
        assert.ok(!reverseSeen.has(label));reverseSeen.add(label);
      }
      const first=rows.first().getByRole('link').first();
      if(!reverseHref && await first.count())reverseHref=await first.getAttribute('href');
      const next=page.locator('[data-pages]').getByRole('link',{name:'Suivant',exact:true});
      if(!await next.count())break;
      await next.click();await page.waitForLoadState('load');
    }
    assert.equal(reverseSeen.size,reverseTotal);assert.ok(reverseHref);
    await page.goto(new URL(reverseHref,base).href);
    assert.ok(await page.locator('article a[href*="/observables/"]').count()>0,'reverse observable navigation missing');
    await page.goto(base.href);
    let reachable=false;
    for(let step=0;step<12;step++){
      await page.keyboard.press('Tab');
      if(await observables.evaluate(element=>element===document.activeElement)){reachable=true;break;}
    }
    assert.ok(reachable,'observable navigation must be keyboard reachable');
    assert.equal(await observables.evaluate(element=>getComputedStyle(element).outlineStyle!=='none'),true);
    await context.close();
  }
  assert.deepEqual(failures,[]);
  console.log(JSON.stringify({scope:process.env.ECSPECT_OBSERVABLE_SCOPE || 'native export under test',recipes,base:base.pathname,boundedPages:true,lazyIndex:true,allEntriesReachable:true,filterByField:true,components:true,completeRecipeDetails:true,fieldLinks:true,reverseLinks:true,sourceDownload:true,mobile:true,keyboard:true,noJavaScript:true}));
} finally {await browser.close();}
await import('./check-browser.mjs');
