import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { createHash } from 'node:crypto';
import { chromium } from '@playwright/test';
const base=new URL(process.env.ECSPECT_SITE_URL);
const exported=process.env.ECSPECT_SITE_EXPORT;
const receipt=JSON.parse(readFileSync(join(exported,'export.json'),'utf8'));
const hash=raw=>createHash('sha256').update(raw).digest('hex');
const browser=await chromium.launch({executablePath:process.env.CHROME_PATH||'/usr/bin/google-chrome',headless:true});
const failures=[];let downloaded=0;
try {
  for(const javaScriptEnabled of [true,false]) {
    const context=await browser.newContext({javaScriptEnabled,viewport:{width:390,height:844}});
    const page=await context.newPage();
    page.on('pageerror',e=>failures.push(String(e)));
    page.on('response',r=>{if(r.status()>=400)failures.push(`${r.status()} ${r.url()}`);});
    assert.equal((await page.goto(base.href))?.status(),200);
    if (await page.locator('.release-switch').count()) {
      await page.locator('header').getByRole('link',{name:'How it works'}).click();
      await page.getByRole('link',{name:'Browse the source files'}).click();
    } else {
      await page.getByRole('link',{name:'Sources et exports',exact:true}).click();
    }
    assert.equal(new URL(page.url()).pathname,base.pathname+'sources/');
    assert.ok((await page.locator('article').innerText()).includes('imports'));
    const links=page.locator('article tbody a');assert.equal(await links.count(),receipt.source_files);
    for(let i=0;i<await links.count();i++) {
      const href=await links.nth(i).getAttribute('href');
      assert.ok(href.startsWith(base.pathname+'okf/sources/'));
      const response=await page.request.get(new URL(href,base).href);assert.equal(response.status(),200);
      const name=decodeURIComponent(new URL(href,base).pathname.slice((base.pathname+'okf/').length));
      const raw=await response.body();assert.equal(hash(raw),receipt.files[name]);
      assert.deepEqual(raw,readFileSync(join(exported,'knowledge',name)));downloaded++;
      if(name==='sources/catalogue/object.ncl') {
        assert.ok(raw.toString().includes('9007199254740993'));
        const imported=await page.request.get(new URL('shared.ncl',new URL(href,base)).href);
        assert.equal(imported.status(),200);
        assert.equal(hash(await imported.body()),receipt.files['sources/catalogue/shared.ncl']);
      }
    }
    assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth),true);
    await page.goto(new URL('catalogue/',base).href);
    assert.ok(await page.locator('article a[href$="/sources/catalogue/object.ncl"]').count());
    await context.close();
  }
  assert.deepEqual(failures,[]);
  console.log(JSON.stringify({base:base.pathname,downloaded,sourceFiles:receipt.source_files,
    exactBytes:true,largeInteger:true,relativeImports:true,mobile:true,noJavaScript:true}));
} finally {await browser.close();}
