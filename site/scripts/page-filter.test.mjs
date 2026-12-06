import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { test } from 'node:test';
import { runInNewContext } from 'node:vm';

async function openPage(path, search = '') {
  const script = await readFile(new URL('../src/scripts/page-filter.mjs', import.meta.url), 'utf8');
  const calls = { scans: 0, textReads: 0 };
  const rows = ['High severity', 'Device name'].map(value => ({
    hidden: false,
    get textContent() { calls.textReads++; return value; },
  }));
  const status = { textContent: '' };
  const input = {
    value: '',
    addEventListener(event, callback) {
      assert.equal(event, 'input');
      this.onInput = callback;
    },
  };
  const document = {
    getElementById(id) { return id === 'filter' ? input : status; },
    querySelectorAll() { calls.scans++; return rows; },
  };
  runInNewContext(script, { document, location: { pathname: path, search }, URLSearchParams });
  return { calls, rows, status, input };
}

test('reads static row text on first search and reuses it across typing and clearing', async () => {
  const { calls, rows, status, input } = await openPage('/ecspect/classes/authentication/');
  assert.deepEqual(calls, { scans: 0, textReads: 0 });
  for (const [value, hidden] of [['  HIGH ', [false, true]], ['device', [true, false]], ['', [false, false]]]) {
    input.value = value;
    input.onInput();
    assert.deepEqual(rows.map(row => row.hidden), hidden);
    assert.equal(status.textContent, value ? '1 résultat(s) sur 2' : '');
  }
  assert.deepEqual(calls, { scans: 1, textReads: 2 });
});

test('applies a field deep link only on the target list at either deployment base', async () => {
  for (const path of ['/targets/', '/ecspect/targets/']) {
    const { input, rows } = await openPage(path, '?field=device');
    assert.equal(input.value, 'device');
    assert.deepEqual(rows.map(row => row.hidden), [true, false]);
  }
  const other = await openPage('/ecspect/other/', '?field=device');
  assert.equal(other.input.value, '');
  assert.equal(other.calls.scans, 0);
});
