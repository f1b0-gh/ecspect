import assert from 'node:assert/strict';
import { mkdir, writeFile } from 'node:fs/promises';
import { join } from 'node:path';
import { chromium } from '@playwright/test';
import { comparison } from './version-comparison.mjs';

const base = new URL(process.env.ECSPECT_SITE_URL);
const capture = process.env.ECSPECT_THEME_CAPTURE;
const { from_version, to_version } = comparison().manifest;
const nativeObject = 'objects/access_analysis_result/';
const routes = ['', 'catalogue/', 'targets/', 'classes/authentication/', nativeObject];
for (const version of [from_version, to_version]) {
  const root = 'versions/' + version + '/';
  routes.push(root + 'classes/authentication/', root + 'dictionary/', root + 'dictionary/fields/severity_id/',
    root + 'dictionary/owners/classes/authentication/fields/severity_id/');
}

function luminance(color) {
  const rgb = color.match(/[\d.]+/g).slice(0, 3).map(value => Number(value) / 255);
  const [r, g, b] = rgb.map(value => value <= .04045 ? value / 12.92 : ((value + .055) / 1.055) ** 2.4);
  return .2126 * r + .7152 * g + .0722 * b;
}
function contrast(foreground, background) {
  const [lighter, darker] = [luminance(foreground), luminance(background)].sort((a, b) => b - a);
  return (lighter + .05) / (darker + .05);
}

async function sample(page) {
  return page.evaluate(() => {
    function colors(selector) {
      const element = document.querySelector(selector);
      if (element?.getClientRects().length) {
        const style = getComputedStyle(element);
        let surface = element;
        while (surface.parentElement && getComputedStyle(surface).backgroundColor === 'rgba(0, 0, 0, 0)') surface = surface.parentElement;
        return { ink:style.color, background:getComputedStyle(surface).backgroundColor, border:style.borderTopColor };
      }
    }
    const root = getComputedStyle(document.documentElement);
    const skip = document.activeElement;
    return {
      scheme:root.colorScheme, body:colors('body'), link:colors('main a[href]'), footer:colors('footer'),
      table:colors('table'), headingCell:colors('th'), enumValue:colors('#value-4, #field-severity_id-value-4'),
      input:colors('input'), button:colors('button:enabled'),
      focus:{ active:skip.matches(':focus-visible'), color:getComputedStyle(skip).outlineColor,
        width:parseFloat(getComputedStyle(skip).outlineWidth), background:colors(':focus-visible')?.background },
    };
  });
}

const outcomes = [];
const failures = [];
const browser = await chromium.launch({executablePath:process.env.CHROME_PATH || '/usr/bin/google-chrome'});
try {
  if (capture) await mkdir(capture, {recursive:true});
  for (const [platform, width, javaScriptEnabled] of [['desktop',1280,true], ['mobile',390,false]]) {
    for (const colorScheme of ['light','dark']) {
      const context = await browser.newContext({colorScheme, javaScriptEnabled, viewport:{width,height:844}});
      try {
        const page = await context.newPage();
        for (const route of routes) {
          const response = await page.goto(new URL(route, base).href);
          assert.equal(response?.status(), 200, route);
          if (route.endsWith('/dictionary/')) {
            await page.waitForURL(new URL('../objects/', new URL(route, base)).href);
          }
          if (route.includes('/fields/severity_id/')) assert.match(await page.locator('#value-4').innerText(), /High/);
          if (capture && ['', nativeObject, 'versions/' + to_version + '/dictionary/', 'versions/' + from_version + '/dictionary/fields/severity_id/'].includes(route)) {
            const name = (route || 'home').replaceAll('/', '_');
            await page.screenshot({path:join(capture, platform + '-' + colorScheme + '-' + name + '.png')});
          }
          await page.keyboard.press('Tab');
          const data = await sample(page);
          const input = page.locator('input:visible').first();
          if (await input.count()) {
            await input.focus();
            data.controlFocus = await input.evaluate(element => ({
              visible:element.matches(':focus-visible'), width:parseFloat(getComputedStyle(element).outlineWidth),
              color:getComputedStyle(element).outlineColor,
              placeholder:element.placeholder ? getComputedStyle(element,'::placeholder').color : null,
            }));
          }
          if (route === 'targets/' && javaScriptEnabled) {
            await input.fill('time');
            const next = page.locator('[data-search-results] button[data-next]:enabled');
            await next.waitFor({state:'visible'});
            await next.focus();
            const pagination = await sample(page);
            data.button = pagination.button;
            data.buttonFocus = pagination.focus;
          }
          if (route.endsWith('/classes/authentication/')) {
            const disclosure = page.locator('#field-severity_id summary');
            if (await disclosure.count()) {
              await disclosure.click();
              data.enumValue = (await sample(page)).enumValue;
              assert.ok(data.enumValue, 'expanded severity level must be visible');
            }
          }
          outcomes.push({platform,colorScheme,javaScriptEnabled,route,...data});
          try {
            assert.match(data.scheme, /\blight\b/);
            assert.ok(!data.scheme.includes('dark'));
            assert.equal(data.body.background, 'rgb(252, 252, 248)');
            assert.equal(data.body.ink, 'rgb(23, 47, 50)');
            assert.ok(data.focus.active && data.focus.width >= 2 && contrast(data.focus.color, data.focus.background) >= 3, 'keyboard focus');
            if (data.buttonFocus) {
              assert.ok(data.buttonFocus.active && data.buttonFocus.width >= 2 && contrast(data.buttonFocus.color,data.buttonFocus.background) >= 3, 'pagination focus');
            }
            if (data.controlFocus) {
              assert.ok(data.controlFocus.visible && data.controlFocus.width >= 2 && contrast(data.controlFocus.color, data.input.background) >= 3, 'control focus');
              if (data.controlFocus.placeholder) assert.ok(contrast(data.controlFocus.placeholder, data.input.background) >= 4.5, 'placeholder contrast');
            }
            for (const [kind, element] of Object.entries(data)) {
              if (!element?.ink) continue;
              assert.ok(luminance(element.background) >= .7, kind + ' surface');
              assert.ok(contrast(element.ink, element.background) >= 4.5, kind + ' text contrast');
              if (kind === 'input' || kind === 'button') assert.ok(contrast(element.border,element.background) >= 3, kind + ' border');
            }
          } catch (error) { failures.push({platform,colorScheme,route,message:error.message}); }
        }
      } finally { await context.close(); }
    }
  }
} finally { await browser.close(); }
if (capture) await writeFile(join(capture,'computed-styles.json'), JSON.stringify({base:base.href,outcomes,failures},null,2) + '\n');
assert.equal(failures.length, 0, JSON.stringify(failures.slice(0,4)));
console.log(JSON.stringify({routes:routes.length,visits:outcomes.length,failures:failures.length}));
