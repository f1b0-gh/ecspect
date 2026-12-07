import test from 'node:test';
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import { decodeReference, dictionary, dictionaryFieldHtml, simplifyOwner, officialReferences } from './schema-dictionary.mjs';

for (const [version, count] of [['1.9.0', 1017], ['1.10.0', 1108]]) {
  test('compiled ' + version + ' fields and owner-specific enums are directly addressable', () => {
    const bytes = readFileSync(new URL('../../reference/ocsf/' + version + '.ncl', import.meta.url));
    assert.equal(createHash('sha256').update(bytes).digest('hex'), officialReferences().get(version));
    const schema = decodeReference(bytes);
    const d = dictionary(schema, version, '/ecspect/');
    assert.equal(d.generic.size, count);
    assert.equal(new Set(d.pages.map(page => page.url)).size, d.pages.length);
    for (const entry of d.pages) {
      const pointed = entry.pointer.slice(1).split('/').reduce((value, key) => value[key.replaceAll('~1','/').replaceAll('~0','~')], schema);
      assert.equal(pointed, entry.value, entry.pointer);
    }
    const owner = d.byOwner.get('/ecspect/classes/authentication/');
    const field = d.pages.find(page => page.url === owner.get('severity_id'));
    assert.equal(field.pointer, '/classes/authentication/attributes/severity_id');
    assert.ok(dictionaryFieldHtml(field, d).includes('/versions/' + version + '/classes/authentication/#field-severity_id">Back to class</a>'));
    assert.equal(field.value.requirement, 'required');
    assert.match(dictionaryFieldHtml(field, d), /id="value-4"><th scope="row">4<\/th><td>High<\/td><td>Action is required immediately\./);
    const ownerUrl = '/ecspect/classes/authentication/';
    const row = '<table><tr><td>severity_id</td><td>integer_t</td><td></td><td>evidence</td></tr></table>';
    const rendered = simplifyOwner(row, ownerUrl, owner, d.fieldsByUrl).html;
    assert.match(rendered, /<details[^>]*><summary[^>]*>/);
    assert.ok(rendered.includes('id="field-severity_id-value-4"'));
    assert.ok(rendered.includes('href="' + field.url + '#value-4"'));
    assert.match(rendered, /High/);
    assert.match(rendered, /Action is required immediately\./);
    assert.ok(rendered.includes('href="#field-severity_id-value-4"'));
    const tlp = d.byOwner.get('/ecspect/objects/osint/');
    const tlpField = d.pages.find(page => page.url === tlp.get('tlp'));
    const tlpRow = '<table><tr><td>tlp</td><td>string_t</td><td></td><td>source</td></tr></table>';
    const withSpace = simplifyOwner(tlpRow, '/ecspect/objects/osint/', tlp, d.fieldsByUrl).html;
    assert.ok(withSpace.includes('id="field-tlp-value-AMBER%20STRICT"'));
    assert.ok(withSpace.includes('href="#field-tlp-value-AMBER%2520STRICT"'));
    assert.ok(withSpace.includes('href="' + tlpField.url + '#value-AMBER%2520STRICT"'));
    const activity = d.pages.find(page => page.url === owner.get('activity_id'));
    assert.equal(activity.pointer, '/classes/authentication/attributes/activity_id');
    assert.deepEqual(activity.value.enum, schema.classes.authentication.attributes.activity_id.enum);
  });
}

test('oversized per-attribute evidence moves intact behind a static link', () => {
  const links = Array.from({ length: 33 }, (_, i) => `<a href="/e/${i}">e${i}</a> (via source)`).join(', ');
  const html = `<table><tr><td>field <a href="/prior">Deprecated attribute</a></td><td>integer_t</td><td>${links}</td><td>proof</td></tr></table>`;
  const result = simplifyOwner(html, '/ecspect/classes/test/', new Map([['field', '/ecspect/definition/']]));
  assert.match(result.html, /href="\/prior"/);
  assert.match(result.html, /id="field-field"/);
  assert.ok(result.html.includes(result.details[0].url));
  assert.ok(result.details[0].html.includes(links));
  assert.equal(result.details.length, 1);
});

test('literal Nickel strings and control escapes retain their meanings', () => {
  assert.deepEqual(decodeReference(String.raw`{"sample"="a=b\\x12\x1c\%{name}","nested"=[false,null,{"a"=1}]}`),
    { sample: 'a=b\\x12\x1c%{name}', nested: [false,null,{a:1}] });
  assert.throws(() => decodeReference('import "other.ncl"'));
  assert.throws(() => decodeReference('{"key"="%{field}"}'), /interpolation/);
});
