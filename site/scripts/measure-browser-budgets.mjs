import assert from 'node:assert/strict';
import { chromium } from '@playwright/test';

const base = new URL(process.env.ECSPECT_SITE_URL);
assert.equal(base.hostname, '127.0.0.1');
assert.ok(base.pathname.endsWith('/'));
const runs = Number(process.env.ECSPECT_PERFORMANCE_RUNS || 5);
assert.ok(Number.isInteger(runs) && runs >= 3);
const percentile = values => values.toSorted((a, b) => a - b)[Math.ceil(values.length * 0.75) - 1];
const routes = ['', 'correspondences/', 'targets/', 'observables/', 'observables/ip-port/',
  'observables/geo-location/', 'objects/occurrence_details/'];
if (process.env.ECSPECT_MEASURE_VERSIONS === '1') {
  const { comparison } = await import('./version-comparison.mjs');
  const { pair, bySection } = comparison();
  const changes = bySection.flatMap(section => section.changes.map(change => ({
    url: `versions/${pair}/${section.key}/changes/${change.id}/`,
    bytes: Buffer.byteLength(JSON.stringify([change.before, change.after])),
  })));
  routes.push('versions/', `versions/${pair}/observables/`);
  if (changes.length) routes.push(changes.reduce((largest, change) => change.bytes > largest.bytes ? change : largest).url);
}
if (process.env.ECSPECT_MEASURE_DEPRECATIONS === '1') {
  const {deprecations, deprecationRoot, itemUrl, targetUrl} = await import('./deprecations.mjs');
  const {after} = deprecations();
  const occurrence = '/classes/dns_zone_transfer_activity/attributes/proxy';
  routes.push(deprecationRoot('',after),itemUrl('',after,occurrence),targetUrl('',after,occurrence + '_endpoint'));
}
const browser = await chromium.launch({ executablePath: process.env.CHROME_PATH || '/usr/bin/google-chrome', headless: true });
const budgets = { lcp_ms: 2500, first_search_ms: 2000, repeat_search_ms: 200 };
const measurements = [];
const failures = [];

async function query(page, term) {
  return page.evaluate(async value => {
    const input = document.querySelector('#filter');
    const root = document.querySelector('[data-inventory]');
    const start = performance.now();
    const ready = new Promise((resolve, reject) => {
      const timer = setTimeout(() => {
        observer.disconnect();
        reject(new Error('inventory search timed out'));
      }, 30_000);
      const observer = new MutationObserver(() => {
        if (root.dataset.state === 'ready') {
          clearTimeout(timer);
          observer.disconnect();
          resolve();
        } else if (root.dataset.state === 'error') {
          clearTimeout(timer);
          observer.disconnect();
          reject(new Error('inventory search failed'));
        }
      });
      observer.observe(root, { attributes: true, attributeFilter: ['data-state'] });
    });
    input.value = value;
    input.dispatchEvent(new Event('input', { bubbles: true }));
    await ready;
    return performance.now() - start;
  }, term);
}

try {
  for (const route of routes) {
    const trials = [];
    for (let run = 0; run < runs; run++) {
      const context = await browser.newContext({ serviceWorkers: 'block' });
      const page = await context.newPage();
      const session = await context.newCDPSession(page);
      await session.send('Network.enable');
      await session.send('Network.emulateNetworkConditions', {
        offline: false, latency: 40, downloadThroughput: 1_250_000, uploadThroughput: 1_250_000,
      });
      await page.addInitScript(() => {
        window.__lcp = 0;
        new PerformanceObserver(list => {
          for (const entry of list.getEntries()) window.__lcp = entry.startTime;
        }).observe({ type: 'largest-contentful-paint', buffered: true });
      });
      const response = await page.goto(new URL(route, base).href, { waitUntil: 'networkidle' });
      assert.equal(response?.status(), 200, route);
      await page.waitForFunction(() => window.__lcp > 0);
      const trial = await page.evaluate(() => {
        const navigation = performance.getEntriesByType('navigation')[0];
        const resources = performance.getEntriesByType('resource');
        return { lcp_ms: window.__lcp, initial_transfer_bytes: [navigation, ...resources].reduce((sum, item) => sum + item.transferSize, 0),
          initial_index_requests: resources.filter(item => item.name.includes('/search-index/')).length,
          initial_data_requests: resources.filter(item => /\.(json|ncl|md)(\.gz)?$/.test(new URL(item.name).pathname)).length };
      });
      assert.equal(trial.initial_index_requests, 0);
      assert.equal(trial.initial_data_requests, 0);
      if (await page.locator('[data-inventory]').count()) {
        trial.first_search_ms = await query(page, 'source.ip');
        trial.repeat_search_ms = [];
        for (const term of ['source.port', 'keyword', 'absent-row-xyz', 'source.ip']) {
          trial.repeat_search_ms.push(await query(page, term));
        }
      }
      trials.push(trial);
      await context.close();
    }
    const p75 = { lcp_ms: percentile(trials.map(t => t.lcp_ms)) };
    if (trials[0].repeat_search_ms) {
      p75.first_search_ms = percentile(trials.map(t => t.first_search_ms));
      p75.repeat_search_ms = percentile(trials.flatMap(t => t.repeat_search_ms));
    }
    for (const [metric, value] of Object.entries(p75)) {
      if (value > budgets[metric]) failures.push({ route, metric, p75_ms: value, budget_ms: budgets[metric] });
    }
    measurements.push({ route, p75, trials });
  }
  console.log(JSON.stringify({ base: base.pathname, browser: browser.version(), conditions: 'Fresh foreground Chromium desktop context per route/trial. HTTP loopback with CDP 10 Mbit/s down/up and 40 ms latency. No CPU emulation. Search duration from input dispatch until ready results.', runs, budgets, measurements, failures }, null, 2));
  if (failures.length) process.exitCode = 1;
} finally {
  await browser.close();
}
