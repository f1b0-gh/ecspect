import assert from 'node:assert/strict';
import { test } from 'node:test';
import { browserInputs, buildBrowser } from './schema-browser.mjs';

for (const base of ['/', '/ecspect/']) {
  test(`version navigation and release-owned fields at ${base}`, () => {
    const {pages, navigation} = buildBrowser({base, referenceRoot:'../reference/ocsf', active:'1.10.0', observables:true, nativeFiles:{'classes/authentication.md':'test'}});
    const home = pages.get('index.html');
    assert.match(home, /<h1>OCSF 1\.10\.0<\/h1>/);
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
    assert.match(pages.get('versions/1.9.0/observables/index.html'), /versions\/1\.9\.0\/dictionary\/owners\/objects\/observable\/fields\/type_id\/#value-1/);
    for (const version of ['1.9.0','1.10.0']) {
      const objects = base + 'versions/' + version + '/objects/';
      assert.doesNotMatch(navigation.headers[version], /dictionary\/|>Attributes</);
      assert.doesNotMatch(pages.get('versions/' + version + '/index.html'), />Attributes \(\d/);
      const bookmark = pages.get('versions/' + version + '/dictionary/index.html');
      assert.ok(bookmark.includes('<meta http-equiv="refresh" content="0;url=' + objects + '">'));
      assert.ok(bookmark.includes('<link rel="canonical" href="' + objects + '">'));
      const category = /<h3>Unmanned Systems <small>Unsupported by ECSpect<\/small><\/h3>/;
      const indexes = [pages.get('versions/' + version + '/classes/index.html'), pages.get('versions/' + version + '/index.html')];
      if (version === '1.10.0') indexes.push(home);
      for (const index of indexes) {
        assert.match(index, category);
        assert.equal(index.match(/Unsupported by ECSpect/g)?.length, 1);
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
