// Installed before navigation. Chromium's Event Timing API reports interactions
// of at least 16 ms. Faster sessions have an upper bound, not an exact INP.
export function observeVitals() {
  const values = { lcp_ms: 0, cls: 0, layout_shifts: 0, trusted_events: 0, keyboards: 0, pointers: {}, interactions: new Map() };
  let first = 0, previous = 0, score = 0;
  new PerformanceObserver(list => {
    for (const entry of list.getEntries()) values.lcp_ms = entry.startTime;
  }).observe({ type: 'largest-contentful-paint', buffered: true });
  new PerformanceObserver(list => {
    for (const entry of list.getEntries()) {
      if (entry.hadRecentInput) continue;
      if (!score || entry.startTime - previous >= 1000 || entry.startTime - first >= 5000) {
        score = 0;
        first = entry.startTime;
      }
      score += entry.value;
      previous = entry.startTime;
      values.cls = Math.max(values.cls, score);
      values.layout_shifts++;
    }
  }).observe({ type: 'layout-shift', buffered: true });
  new PerformanceObserver(list => {
    for (const event of list.getEntries()) {
      if (event.interactionId) {
        const prior = values.interactions.get(event.interactionId) || 0;
        values.interactions.set(event.interactionId, Math.max(event.duration, prior));
      }
    }
  }).observe({ type: 'event', buffered: true, durationThreshold: 16 });
  for (const event of ['pointerup', 'keyup']) {
    document.addEventListener(event, e => {
      if (!e.isTrusted) return;
      values.trusted_events++;
      if (event === 'keyup') values.keyboards++;
      else values.pointers[e.pointerType] = (values.pointers[e.pointerType] || 0) + 1;
    }, true);
  }
  window.readCatalogueVitals = () => {
    const durations = [...values.interactions.values()].sort((a, b) => b - a);
    // Each scripted visit has fewer than 50 trusted interactions.
    const slowest = durations[0] ?? null;
    return { lcp_ms: values.lcp_ms, cls: values.cls, layout_shifts: values.layout_shifts,
      trusted_events: values.trusted_events, keyboard_events: values.keyboards, pointer_types: values.pointers, event_timing_interactions: durations.length,
      interaction_durations_ms: durations, inp_ms: slowest, inp_upper_ms: values.trusted_events ? slowest ?? 16 : null };
  };
  addEventListener('pagehide', () => {
    if (window.sealCatalogueVitals) void window.sealCatalogueVitals({ url: location.href, ...window.readCatalogueVitals() });
  }, { once: true });
}

export const profiles = {
  desktop: { viewport: { width: 1365, height: 768 }, deviceScaleFactor: 1, isMobile: false, hasTouch: false,
    cpu: 1, latency: 40, down: 1_250_000, up: 1_250_000 },
  mobile: { viewport: { width: 390, height: 844 }, deviceScaleFactor: 2, isMobile: true, hasTouch: true,
    cpu: 4, latency: 150, down: 200_000, up: 93_750 },
};

export function percentile75(values) {
  return [...values].sort((a, b) => a - b)[Math.ceil(values.length * 0.75) - 1];
}
