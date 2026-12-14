// Compare served websites in foreground Chromium with identical browser
// settings. A plan provides public routes and loopback static counterparts.
import assert from 'node:assert/strict';
import { readFile, appendFile } from 'node:fs/promises';
import { chromium } from '@playwright/test';
import { profiles, observeVitals } from './browser-vitals.mjs';

const plan = JSON.parse(await readFile(process.argv[2], 'utf8'));
const output = process.argv[3];
const browser = await chromium.launch({ executablePath: process.env.CHROME_PATH, headless: true });
function safeTarget(target) {
  const url = new URL(target);
  const pages = url.origin === 'https://f1b0-gh.github.io' && url.pathname.startsWith('/ecspect/');
  assert.ok(pages || url.protocol === 'https:' && url.hostname === 'schema.ocsf.io' ||
    url.protocol === 'http:' && url.hostname === '127.0.0.1', url.href);
  return url;
}

async function submit(page, selector, term, publicSchema, touch) {
  const field = page.locator(selector);
  if (touch) await field.tap(); else await field.focus();
  await field.press('ControlOrMeta+a');
  await page.evaluate(({ term, publicSchema }) => {
    const field = document.querySelector(publicSchema ? '#tableSearch' : '#filter');
    let started;
    // Measure from the first trusted keystroke. Wait for the final DOM update
    // and two animation frames so the reported search includes visual feedback.
    window.catalogueQueryReady = new Promise((resolve, reject) => {
      const inventory = document.querySelector('[data-inventory]');
      const complete = () => {
        if (!started || field.value !== term) return false;
        if (inventory?.dataset.state === 'error') { reject(new Error('inventory search failed')); return true; }
        if (inventory && inventory.dataset.state !== 'ready') return false;
        requestAnimationFrame(() => requestAnimationFrame(() => {
          const result = publicSchema
            ? document.querySelectorAll('.searchable > tr:not([style*="display: none"])').length
            : inventory ? document.querySelector('[data-range]')?.textContent : document.querySelector('#filter-status')?.textContent;
          resolve({ time_ms: performance.now() - started, result });
        }));
        return true;
      };
      field.addEventListener('input', e => {
        if (e.isTrusted) started = e.timeStamp;
      }, { capture: true, once: true });
      if (publicSchema || !inventory) {
        const afterFilter = event => {
          if (event.isTrusted && complete()) field.removeEventListener('keyup', afterFilter);
        };
        field.addEventListener('keyup', afterFilter);
      } else {
        const observer = new MutationObserver(() => { if (complete()) observer.disconnect(); });
        observer.observe(inventory, { attributes: true, attributeFilter: ['data-state'] });
      }
    });
  }, { term, publicSchema });
  await field.pressSequentially(term);
  const painted = await page.evaluate(() => window.catalogueQueryReady);
  assert.ok(painted.result !== null && String(painted.result).trim(), 'Search produced no visible result status for ' + term);
  return painted;
}

async function findSeverity(page, task, official, touch, coldStarted) {
  const started = performance.now();
  let beforeOpen;
  let fragment = official ? 'severity_id-4' : 'value-4';
  const field = page.locator(official ? '#tableSearch' : '#filter');
  const otherAttribute = page.locator('tr').filter({
    has: page.locator('td:first-child', { hasText: /^time$/ }),
  }).first();
  await otherAttribute.waitFor({ state: 'visible' });
  if (touch) await field.tap(); else await field.focus();
  await field.pressSequentially('severity_id');
  await otherAttribute.waitFor({ state: 'hidden' });
  const ownerRow = page.locator('tr').filter({ has: page.locator('td:first-child', { hasText: /^severity_id$/ }) }).first();
  await ownerRow.waitFor({ state: 'visible' });
  if (!official) {
    const link = ownerRow.getByRole('link', { name: 'severity_id', exact: true });
    if (task.origin === 'baseline') {
      assert.equal(await link.count(), 0);
      assert.equal(await ownerRow.getByText('High', { exact: true }).count(), 0);
      return { filtered_nonmatch: 'time', outcome: 'owner definition has no enum or definition link', time_to_answer_ms: null, cold_to_answer_ms: null };
    }
    const disclosure = ownerRow.locator('details[data-field-enum] > summary');
    if (await disclosure.count()) {
      fragment = 'field-severity_id-value-4';
      if (touch) await disclosure.tap(); else await disclosure.click();
    } else {
      beforeOpen = await page.evaluate(() => window.readCatalogueVitals());
      if (touch) await link.tap(); else await link.click();
    }
  }
  const value = page.locator('#' + fragment);
  await value.scrollIntoViewIfNeeded();
  const row = official ? value.locator('..') : value;
  const text = (await row.innerText()).replace(/\s+/g, ' ');
  assert.match(text, /4\s*High/);
  assert.match(text, /Action is required immediately\./);
  await page.evaluate(() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve))));
  const answerVisible = performance.now();
  // Mobile touch adjustment can activate a nearby permalink when tapping a
  // code. Acknowledge the plain description after the answer timer has stopped.
  const inPlace = fragment === 'field-severity_id-value-4';
  const acknowledgment = inPlace ? value.locator('dd') : row;
  const options = inPlace ? {} : { position: { x: 8, y: 8 } };
  if (touch) await acknowledgment.tap(options);
  else await acknowledgment.dblclick(options);
  return { filtered_nonmatch: 'time', outcome: '4 High, Action is required immediately.', time_to_answer_ms: answerVisible - started, cold_to_answer_ms: answerVisible - coldStarted, before_open: beforeOpen,
    answer_url: page.url(), fragment, observed_text: text };
}

async function visit(task, profileName) {
  const url = safeTarget(task.url);
  const { cpu, latency, down, up, ...device } = profiles[profileName];
  const userAgent = device.isMobile ? `Mozilla/5.0 (Linux; Android 14; Pixel 7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/${browser.version()} Mobile Safari/537.36` : undefined;
  const context = await browser.newContext({ ...device, userAgent, locale: 'en-US', serviceWorkers: 'block' });
  try {
    const page = await context.newPage();
    page.setDefaultTimeout(30_000);
    const cdp = await context.newCDPSession(page);
    const requests = new Map(), redirects = [], failed = [];
    cdp.on('Network.requestWillBeSent', e => {
      if (e.redirectResponse) redirects.push([e.redirectResponse.url, e.request.url]);
      requests.set(e.requestId, { url: e.request.url, type: e.type, encoded_bytes: 0 });
    });
    cdp.on('Network.responseReceived', e => {
      const row = requests.get(e.requestId);
      if (row) Object.assign(row, {status:e.response.status, mime:e.response.mimeType,
        protocol:e.response.protocol, remote_ip:e.response.remoteIPAddress, cached:e.response.fromDiskCache,
        content_encoding: Object.entries(e.response.headers).find(([name]) => name.toLowerCase() === 'content-encoding')?.[1] ?? null});
    });
    cdp.on('Network.loadingFinished', e => {
      const row = requests.get(e.requestId);
      if (row) row.encoded_bytes = e.encodedDataLength;
    });
    cdp.on('Network.loadingFailed', e => failed.push({ url: requests.get(e.requestId)?.url, error: e.errorText }));
    await cdp.send('Network.enable');
    if (device.isMobile) {
      await cdp.send('Network.setUserAgentOverride', { userAgent, platform: 'Linux armv8l', userAgentMetadata: {
        brands: [{brand:'Chromium',version:browser.version().split('.')[0]}], fullVersion:browser.version(),
        platform:'Android', platformVersion:'14.0.0', architecture:'arm', model:'Pixel 7', mobile:true } });
    }
    await cdp.send('Network.setCacheDisabled', { cacheDisabled: true });
    await cdp.send('Network.emulateNetworkConditions', {
      offline: false, latency, downloadThroughput: down, uploadThroughput: up });
    await cdp.send('Emulation.setCPUThrottlingRate', { rate: cpu });
    const sealed = [];
    await page.exposeBinding('sealCatalogueVitals', (_source, sample) => { sealed.push(sample); });
    await page.addInitScript(observeVitals);
    const official = url.hostname === 'schema.ocsf.io';
    const answerJourney = task.workflow === 'severity_lookup';
    const coldStarted = performance.now();
    const response = await page.goto(url.href, { waitUntil: answerJourney ? 'domcontentloaded' : 'networkidle', timeout: 90_000 });
    assert.equal(response?.status(), 200, url.href);
    if (answerJourney) {
      await page.locator(official ? '#tableSearch' : '#filter').waitFor({ state: 'visible' });
      await page.locator('tr').filter({ has: page.locator('td:first-child', { hasText: /^severity_id$/ }) }).first().waitFor({ state: 'attached' });
    }
    await page.waitForFunction(() => window.readCatalogueVitals().lcp_ms > 0);
    const initial = [...requests.values()].map(item => ({ ...item }));
    for (const resource of initial.filter(r => ['Document','Stylesheet','Script'].includes(r.type))) {
      assert.ok(resource.status >= 200 && resource.status < 400, 'Failed page dependency ' + resource.url);
      if (!official && resource.type === 'Script') {
        assert.match(resource.mime, /javascript|ecmascript/i, 'Incorrect JavaScript MIME on ' + resource.url);
      }
    }
    if (!official) assert.ok(initial.every(item => !/\/search-index\/|\/mapping-review\.json(?:$|\?)/.test(item.url)));
    if (official) {
      const version = page.locator('select option[selected]').first();
      assert.equal((await version.textContent()).trim(), 'v' + task.version);
    }
    const nav = await page.evaluate(() => {
      const n = performance.getEntriesByType('navigation')[0];
      return { user_agent: navigator.userAgent, user_agent_mobile: navigator.userAgentData?.mobile,
        dom_elements: document.getElementsByTagName('*').length, initial_anchors: document.links.length,
        ttfb_ms: n.responseStart, html_complete_ms: n.responseEnd,
        encoded_body_bytes: n.encodedBodySize, decoded_body_bytes: n.decodedBodySize, transfer_bytes: n.transferSize,
        dom_content_loaded_ms: n.domContentLoadedEventEnd, load_ms: n.loadEventEnd };
    });
    const heading = page.locator('main :is(h1,h2,h3), h1:visible, h2:visible, h3:visible').first();
    // Selecting a schema title for copying is available on both websites.
    const title = await heading.innerText();
    let lookup;
    if (task.workflow === 'severity_lookup') lookup = await findSeverity(page, task, official, device.hasTouch, coldStarted);
    else {
      if (device.hasTouch) await heading.tap({ position: { x: 8, y: 8 } });
      else await heading.dblclick({ position: { x: 8, y: 8 } });
      await page.keyboard.press('ArrowDown');
    }
    const searches = [];
    if (task.search) {
      for (const term of task.terms) {
        searches.push({ term, ...await submit(page, official ? '#tableSearch' : '#filter', term, official, device.hasTouch) });
      }
    }
    await page.waitForTimeout(150);
    const last = await page.evaluate(() => window.readCatalogueVitals());
    const changed = page.url() !== url.href && task.workflow === 'severity_lookup' && !official;
    const source = changed ? sealed.find(sample => sample.url === url.href) ?? lookup.before_open : last;
    assert.ok(source.trusted_events > 0 && source.trusted_events < 50);
    const metrics = { ...source, lcp_minus_ttfb_ms: source.lcp_ms - nav.ttfb_ms };
    const documents = [{ url: url.href, role: 'source', metrics, navigation: nav }];
    if (changed) {
      assert.ok(last.trusted_events > 0);
      const target = await page.evaluate(() => {
        const nav = performance.getEntriesByType('navigation')[0];
        return { ttfb_ms: nav.responseStart, html_complete_ms: nav.responseEnd,
          encoded_body_bytes: nav.encodedBodySize, decoded_body_bytes: nav.decodedBodySize, transfer_bytes: nav.transferSize,
          dom_content_loaded_ms: nav.domContentLoadedEventEnd, load_ms: nav.loadEventEnd,
          dom_elements: document.getElementsByTagName('*').length, initial_anchors: document.links.length };
      });
      documents.push({ url: page.url(), role: 'definition', navigation: target,
        metrics: { ...last, lcp_minus_ttfb_ms: last.lcp_ms - target.ttfb_ms } });
    }
    return { ...task, profile: profileName, final_url: page.url(), title, browser: browser.version(),
      metrics, navigation: nav, documents, searches, lookup, redirects, failures: failed,
      initial_snapshot: answerJourney ? 'visible owner filter and first paint' : 'network idle and first paint', initial_requests: initial,
      requests: [...requests.values()] };
  } finally { await context.close(); }
}

const key = (run, profile, task) => JSON.stringify([run,profile,task.origin,task.base,task.version,task.workflow,task.url]);
const completed = new Set();
try {
  const prior = await readFile(output, 'utf8');
  for (const line of prior.split('\n').filter(Boolean)) {
    const row = JSON.parse(line);
    completed.add(key(row.run,row.profile,row));
  }
} catch (error) {
  if (error.code !== 'ENOENT') throw error;
}

try {
  for (let run = 0; run < plan.runs; run++) {
    for (const profile of plan.profiles) {
      for (const group of plan.groups) {
        for (let k = 0; k < group.length; k++) {
          const target = group[(k + run) % group.length];
          const id = key(run,profile,target);
          if (run >= (target.runs ?? plan.runs) || completed.has(id)) continue;
          const result = await visit(target, profile);
          await appendFile(output, JSON.stringify({ run, timestamp: new Date().toISOString(), ...result }) + '\n');
          completed.add(id);
        }
      }
    }
  }
} finally { await browser.close(); }
