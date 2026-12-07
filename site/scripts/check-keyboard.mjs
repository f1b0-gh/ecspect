import assert from 'node:assert/strict';
import { pathToFileURL } from 'node:url';

// Use the already locked Playwright core package; no site dependency change.
const modulePath = process.env.ECSPECT_PLAYWRIGHT_CORE;
assert.ok(modulePath, 'ECSPECT_PLAYWRIGHT_CORE must name the pinned local package entry');
const { chromium } = await import(pathToFileURL(modulePath).href);
const base = new URL(process.env.ECSPECT_SITE_URL);
assert.ok(base.pathname.endsWith('/'));
const browser = await chromium.launch({
  executablePath: process.env.CHROME_PATH || '/usr/bin/google-chrome', headless: true,
});
const observations = [];
const errors = [];

async function focused(page, locator) {
  return locator.evaluate(element => element === document.activeElement);
}

async function visibleFocus(locator) {
  const details = await locator.evaluate(element => {
    const rect = element.getBoundingClientRect();
    const style = getComputedStyle(element);
    return {visible: rect.width > 0 && rect.height > 0 && rect.left >= 0 &&
      rect.right <= window.innerWidth && rect.top >= 0 && rect.top < window.innerHeight,
      outline: style.outlineStyle !== 'none' && parseFloat(style.outlineWidth) > 0 &&
        style.outlineColor !== 'rgba(0, 0, 0, 0)'};
  });
  assert.equal(details.visible, true, 'focused control must be visible in viewport');
  assert.equal(details.outline, true, 'keyboard focus must have a visible outline');
}

async function tabTo(page, locator) {
  for (let step = 0; step < 12; step++) {
    await page.keyboard.press('Tab');
    if (await focused(page, locator)) {
      await visibleFocus(locator);
      return;
    }
  }
  assert.fail('primary control is not reachable by keyboard');
}

async function skipToFilter(page) {
  await page.keyboard.press('Tab');
  const skip = page.getByRole('link', {name: 'Aller au contenu', exact: true});
  assert.equal(await focused(page, skip), true, 'skip link must be first in tab order');
  await visibleFocus(skip);
  await page.keyboard.press('Enter');
  await page.waitForURL(url => url.hash === '#content');
  assert.equal(new URL(page.url()).hash, '#content');
  await page.keyboard.press('Tab');
  const input = page.getByRole('searchbox', {name: 'Filtrer les lignes et les liens de cette page'});
  assert.equal(await focused(page, input), true, 'skip must bypass the header');
  await visibleFocus(input);
  return input;
}

try {
  for (const javaScriptEnabled of [true, false]) {
    for (const mobile of [false, true]) {
      const context = await browser.newContext({javaScriptEnabled,
        viewport: mobile ? {width: 390, height: 844} : {width: 1280, height: 900},
        colorScheme: mobile ? 'dark' : 'light'});
      const page = await context.newPage();
      page.on('pageerror', error => errors.push(String(error)));
      page.on('response', response => {
        if (response.status() >= 400) errors.push(`${response.status()} ${response.url()}`);
      });
      const auth = new URL('classes/authentication/', base).href;
      assert.equal((await page.goto(auth))?.status(), 200);
      const input = await skipToFilter(page);
      const rows = page.locator('article tbody tr:visible');
      const total = await rows.count();
      assert.ok(total > 0);
      if (javaScriptEnabled) {
        await page.keyboard.insertText('no-such-field-keyboard-928472');
        assert.equal(await rows.count(), 0, 'keyboard typing must filter rows');
        assert.match(await page.locator('#filter-status').innerText(), /^0 résultat/);
        await page.keyboard.press('Control+A');
        await page.keyboard.press('Backspace');
        assert.equal(await input.inputValue(), '');
        assert.equal(await rows.count(), total, 'clearing by keyboard must restore rows');
      }
      await page.keyboard.press('Tab');
      assert.equal(await focused(page, input), false, 'search must not trap focus');
      await page.keyboard.press('Shift+Tab');
      assert.equal(await focused(page, input), true, 'reverse tab must return to search');

      await page.goto(auth);
      const versionFirst = await page.locator('.schema-mast').count() > 0;
      const nav = page.locator('header nav');
      for (const label of versionFirst ? ['Classes','Attributes'] : ['Définitions','Champs']) {
        await page.goto(auth);
        const destination = nav.getByRole('link', {name: label, exact: true});
        const expected = new URL(await destination.getAttribute('href'), base).href;
        await tabTo(page, destination);
        await page.keyboard.press('Enter');
        await page.waitForURL(expected);
        assert.ok(await page.locator('article h1').innerText());
      }

      observations.push({javaScriptEnabled, mobile, colorScheme: mobile ? 'dark' : 'light',
        skip: true, visibleFocus: true, forwardAndReverseTab: true,
        keyboardFilter: javaScriptEnabled, catalogueNavigation: true,
        deploymentBase: base.pathname, retainedRows: total});
      await context.close();
    }
  }
  // Calibration on a disposable DOM: an unfocusable skip link must be refused.
  const context = await browser.newContext();
  const page = await context.newPage();
  await page.goto(new URL('classes/authentication/', base).href);
  await page.locator('.skip').evaluate(element => element.setAttribute('tabindex', '-1'));
  await assert.rejects(() => skipToFilter(page), /skip link must be first/);
  await context.close();
  assert.deepEqual(errors, []);
  console.log(JSON.stringify({status: 'passed', browserVersion: browser.version(),
    observations, negativeCalibration: true, errors,
    scope: 'Keyboard behavior on retained static export; not screen-reader or full accessibility certification'}));
} finally {
  await browser.close();
}
