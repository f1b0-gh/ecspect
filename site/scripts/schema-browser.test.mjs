import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';
import { addObservablePages } from './schema-browser-observables.mjs';
import { ownerRows, ownerList } from './schema-owner-list.mjs';
import { browserInputs, buildBrowser } from './schema-browser.mjs';

for (const base of ['/', '/ecspect/']) {
  test(`version navigation and release-owned fields at ${base}`, () => {
    const original = 'correspondences/' + 'a'.repeat(64) + '/rows/30357/';
    const {pages, navigation} = buildBrowser({base, referenceRoot:'../reference/ocsf', active:'1.10.0', observables:true, nativeFiles:{[original.slice(0,-1) + '.md']:'test','classes/authentication.md':'test','ocsf-observables/1.md':'native'}});
    const home = pages.get('index.html');
    assert.match(home, /<h1>ECSpect catalogue<\/h1>/);
    const guide = pages.get('how-it-works/index.html');
    assert.ok(home.includes(`href="${base}how-it-works/#authentication-source-ip"`));
    assert.ok(!home.includes(original));
    assert.match(guide, /<html lang="en">/);
    assert.ok(guide.includes('id="authentication-source-ip"'));
    assert.ok(guide.includes('class:authentication.src_endpoint.ip'));
    assert.ok(guide.includes(`href="${base}${original}"`));
    assert.ok(home.includes(`${base}versions/1.9.0/`));
    assert.match(home, /DNS Zone Transfer Activity/);
    assert.doesNotMatch(home, /Nickel|<script\b/);
    assert.match(pages.get('versions/index.html'), /DNS Zone Transfer Activity/);
    assert.match(pages.get('versions/index.html'), /1,369/);
    assert.match(pages.get('versions/index.html'), /[Dd]eprecat/);
    assert.match(pages.get('versions/1.9.0/classes/authentication/index.html'), /versions\/1\.9\.0\/dictionary\/owners\/classes\/authentication\/fields\/severity_id\//);
    assert.match(pages.get('versions/1.10.0/classes/authentication/index.html'), /View ECS field mappings/);
    assert.doesNotMatch(pages.get('versions/1.10.0/objects/aircraft/index.html'), /View ECS field mappings/);
    assert.ok(!pages.has('versions/1.9.0/classes/dns_zone_transfer_activity/index.html'));
    assert.match(pages.get('versions/1.10.0/objects/physical_site/index.html'), /Physical Site/);
    for (const version of ['1.9.0','1.10.0']) {
      const prefix = 'versions/' + version + '/observables/';
      assert.ok(pages.get(prefix + 'index.html').includes('href="' + base + prefix + '1-hostname/">Hostname</a>'));
      const detail = pages.get(prefix + '1-hostname/index.html');
      assert.match(detail, /<h1>Hostname<\/h1>/);
      assert.match(detail, /Type ID 1\b/);
      assert.match(detail, /Unique name assigned to a device/);
      assert.ok(detail.includes(base + 'versions/' + (version === '1.9.0' ? '1.10.0' : '1.9.0') + '/observables/1-hostname/'));
      assert.ok(detail.includes(base + 'versions/' + version + '/objects/observable/#field-type_id-value-1'));
      assert.equal(detail.includes(base + 'ocsf-observables/1/'), version === '1.10.0');
    }
    for (const version of ['1.9.0','1.10.0']) {
      const objects = base + 'versions/' + version + '/objects/';
      assert.doesNotMatch(navigation.headers[version], /dictionary\/|>Attributes</);
      assert.doesNotMatch(pages.get('versions/' + version + '/index.html'), />Attributes \(\d/);
      const bookmark = pages.get('versions/' + version + '/dictionary/index.html');
      assert.ok(bookmark.includes('<meta http-equiv="refresh" content="0;url=' + objects + '">'));
      assert.ok(bookmark.includes('<link rel="canonical" href="' + objects + '">'));
      const category = /<h3>Unmanned Systems(?: <small>Unsupported by ECSpect<\/small>)?<\/h3>/;
      const indexes = [pages.get('versions/' + version + '/classes/index.html'), pages.get('versions/' + version + '/index.html')];
      if (version === '1.10.0') indexes.push(home);
      for (const index of indexes) {
        assert.match(index, category);
        assert.match(index, /Show deprecated/);
        assert.match(index, /Show unsupported/);
        assert.match(index, /Unsupported by ECSpect/);
        assert.match(index, /ECS field mappings/);
      }
      const objectsIndex = pages.get('versions/' + version + '/objects/index.html');
      assert.match(objectsIndex, /<h1>ECSpect objects<\/h1>/);
      assert.match(objectsIndex, /Aircraft<\/a> <small>Unsupported by ECSpect<\/small>/);
      assert.match(objectsIndex, /Compatible with OCSF/);
      if (version === '1.10.0') {
        assert.match(objectsIndex, /DNS SOA[^<]*<\/a> <small>No ECS field mapping<\/small>/i);
      }
      const expected = ['classes/airborne_broadcast_activity','classes/drone_flights_activity',
        'objects/aircraft','objects/unmanned_aerial_system','objects/unmanned_system_operating_area'];
      const marked = [...pages].filter(([path,html]) => path.startsWith('versions/' + version + '/') && html.includes('data-mapping-exclusion'));
      assert.deepEqual(marked.map(([path]) => path.slice(('versions/' + version + '/').length,-'/index.html'.length)).sort(),expected);
      for (const [path,html] of marked) {
        if (path.includes('/classes/')) {
          assert.match(html, /<h1>[^<]+<\/h1>\s*<aside data-mapping-exclusion/);
          assert.match(html, /Unsupported by ECSpect/);
        } else {
          assert.match(html, /<h1>[^<]+<\/h1>\s*<p>[^<]+<\/p>/);
          assert.match(html, /Outside ECSpect mapping scope/);
        }
        assert.match(html,/Unmanned Systems/);
        assert.match(html,path.includes('/classes/') ? /event class/ : /used only by/);
        assert.doesNotMatch(html,/View ECS field mappings/);
      }
    }
    assert.match(pages.get('how-it-works/index.html'), /export-json-schema/);
    assert.match(pages.get('how-it-works/index.html'), /export-yaml/);
    assert.ok(navigation.headers['1.9.0'].includes(`${base}versions/1.9.0/classes/`));
  });
}

test('rejects a receipt with substituted reference bytes', () => {
  assert.throws(() => browserInputs({files:{'sources/reference/ocsf/1.10.0.ncl':'wrong'},summary:{}}),/different OCSF/);
});

test('uses the authenticated SDK classification and exact native recipe destinations', t => {
  const exportDir = mkdtempSync(join(tmpdir(),'ecspect-sdk-observables-'));
  t.after(() => rmSync(exportDir,{recursive:true,force:true}));
  const index = join(exportDir,'observables.md');
  const body = '| [account](observables/account.md) | Composite | — |\n' +
    '| [ip](observables/ip.md) | Simple | — |\n' +
    '| [ip-port](observables/ip-port.md) | Composite | — |\n' +
    '| [hash](observables/hash.md) | Spécialisation d’algorithme | — |\n';
  writeFileSync(index,body);
  const files = {'observables.md':createHash('sha256').update(body).digest('hex')};
  for (const name of ['account','ip','ip-port','hash']) files['observables/' + name + '.md'] = 'recipe';
  const inputs = browserInputs({files,summary:{ocsf_version:'1.10.0'}},index);
  assert.deepEqual(inputs.recipes,{composites:[
    {name:'ip-port',path:'observables/ip-port/'},{name:'account',path:'observables/account/'},
  ],simple:1,specializations:1});
  const {pages} = buildBrowser({...inputs,available:['1.9.0','1.10.0'],referenceRoot:'../reference/ocsf',base:'/project/'});
  for (const version of ['1.9.0','1.10.0']) {
    const html = pages.get('versions/' + version + '/observables/index.html');
    assert.match(html, /<section id="composite-observables"><h2>Composite observables<\/h2>/);
    assert.ok(html.includes('active ECSpect SDK catalogue for OCSF 1.10.0'));
    assert.match(html, /href="\/project\/observables\/ip-port\/">ip-port<\/a>/);
    assert.match(html, /href="\/project\/observables\/account\/">account<\/a>/);
    assert.doesNotMatch(html, /href="\/project\/observables\/ip\/"/);
  }
  assert.throws(() => browserInputs({files:{...files,'observables/other.md':'other'},summary:{}},index),/missing a receipted recipe/);
  writeFileSync(index,body.replace('Composite','Simple'));
  assert.throws(() => browserInputs({files,summary:{}},index),/differs from the native export/);
});


test('release switching uses the numeric type even if a different type has the old caption', () => {
  const schema = values => ({objects:{observable:{attributes:{type_id:{enum:values}}}}});
  const schemas = new Map([
    ['1.10.0',schema({3:{caption:'New label'},8:{caption:'Old label'}})],
    ['1.9.0',schema({3:{caption:'Old label'},12:{caption:'Removed label'}})],
  ]);
  const urls = new Map();
  addObservablePages({base:'/project/',version:'1.9.0',schemas,active:'1.10.0',nativeFiles:{},
    add:(path,title,version,body,choice) => urls.set(path,choice),
    switcher:(version,versions,href) => href('1.10.0')});
  assert.equal(urls.get('versions/1.9.0/observables/3-old-label/'),'/project/versions/1.10.0/observables/3-new-label/');
  assert.equal(urls.get('versions/1.9.0/observables/12-removed-label/'),'/project/versions/1.10.0/observables/');
});

test('a deprecated unsupported owner requires both opt-ins and keeps both labels', () => {
  const rows = ownerRows('objects',{a:{caption:'Alpha','@deprecated':{since:'1'}}},{owners:{'objects/a':2},mapped:{}});
  const html = ownerList('objects',rows,name => '/' + name + '/');
  assert.match(html, /<li data-visible-in="all"><a href="\/a\/">Alpha<\/a> <small>Unsupported by ECSpect<\/small> <small>Deprecated<\/small>/);
  assert.match(html, /<section class="owner-group" data-visible-in="all">/);
});
