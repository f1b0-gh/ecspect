import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import test from 'node:test';
import { deprecations, successorMessage, messageParts } from './deprecations.mjs';
import { projectTargets } from './generate-deprecation-targets.mjs';

const document = file => JSON.parse(readFileSync(file, 'utf8'));
const report = document('../migration/ocsf-1.10.0/deprecations.json');

test('indexes the real historical and current deprecations without assigning a new since date', () => {
  const model = deprecations();
  const before = model.release('1.9.0');
  const after = model.release('1.10.0');
  assert.equal(before.active.length, 191);
  assert.equal(after.active.length, 192);
  const key = '/classes/dns_zone_transfer_activity/attributes/proxy';
  const old = before.entries.get(key);
  const row = after.entries.get(key);
  assert.equal(old.annotation, null);
  assert.equal(row.status, 'added_occurrence');
  assert.equal(row.annotation.since, '1.1.0');
  assert.equal(row.prior_dictionary_pointer, '/dictionary/attributes/proxy');
  assert.equal(before.entries.get(row.prior_dictionary_pointer).annotation.since, '1.1.0');
  assert.equal(row.successors[0].pointer, '/classes/dns_zone_transfer_activity/attributes/proxy_endpoint');
  assert.equal(after.targets.get(row.successors[0].pointer).value.caption, 'Proxy Endpoint');
  assert.ok(after.owners.get('classes/dns_zone_transfer_activity').some(row => row.pointer === key));
  assert.ok(after.owners.get('objects/win/win_resource'));
});

test('distinguishes real deprecated definitions, fields and enum values and preserves raw successor names', () => {
  const current = deprecations().release('1.10.0');
  const names = pointer => current.entries.get(pointer).successors.map(s => s.reference);
  assert.equal(current.entries.get('/classes/security_finding').kind, 'definition');
  assert.equal(current.entries.get('/dictionary/attributes/coordinates').kind, 'attribute');
  assert.equal(current.entries.get('/classes/data_security_finding/attributes/activity_id/enum/4').kind, 'enum');
  assert.deepEqual(names('/dictionary/attributes/coordinates'), ['lat', 'long']);
  assert.deepEqual(names('/dictionary/attributes/cpu_type'), ['cpu_info_list[*].model', 'cpu_info_list[*].vendor_name']);
  assert.equal(successorMessage({}), 'The source does not specify a successor.');
  assert.equal(successorMessage({superseded_by: []}), 'The source explicitly lists no successor.');
  assert.deepEqual(messageParts('Use <code>lat</code> and <b>x</b>.'), [
    {text: 'Use '}, {code: 'lat'}, {text: ' and <b>x</b>.'},
  ]);
});

test('target generation uses exact JSON pointers and refuses unresolved receipt targets', () => {
  const manifest = {before_version:'1.0.0', after_version:'2.0.0', entries:[{
    before_successors:[{reference:'r', pointer:'/objects/a~1b'}],
    after_successors:[{reference:'r', pointer:'/objects/a~1b'}, {reference:'ambiguous', pointer:null}],
  }]};
  const schema = {objects:{'a/b':{caption:'A / B'}}};
  const projection = projectTargets(manifest, [schema,schema], ['a'.repeat(64),'b'.repeat(64)]);
  assert.equal(Object.keys(projection.values).length, 1);
  assert.deepEqual(Object.keys(projection.releases['1.0.0'].targets), ['/objects/a~1b']);
  assert.throws(() => projectTargets(manifest,[schema,{}],['a','b']), /pointer/);
  assert.equal(report.summary.by_status.added_occurrence, 1);
});

test('marks native attribute and enum rows on both pinned releases without JavaScript', async () => {
  const {createMarkdownProcessor} = await import('@astrojs/markdown-remark');
  const {deprecationLinks, markDeprecatedRows, nativeOccurrences} = await import('./deprecations.mjs');
  const renderer = await createMarkdownProcessor({rehypePlugins:[markDeprecatedRows]});
  const table = '| Attribute | Type |\n| --- | --- |\n| proxy | endpoint |\n| activity_id | integer |\n| proxy_endpoint | endpoint |\n';
  for (const version of ['1.9.0','1.10.0']) {
    const base = '/ecspect/';
    const dns = nativeOccurrences(base, base + 'classes/dns_zone_transfer_activity/', version);
    const findings = nativeOccurrences(base, base + 'classes/data_security_finding/', version);
    const html = (await renderer.render(table, {frontmatter:{deprecationLinks:deprecationLinks([...dns,...findings],base,version)}})).code;
    assert.match(html,/Deprecated enum value 4/);
    assert.ok(html.includes('Deprecated attribute') === (version === '1.10.0'));
    assert.match(html,/<td>proxy_endpoint<\/td>/);
  }
});

test('current and historical loaders preserve absent, explicitly empty and ambiguous successor declarations', async () => {
  const {mkdtemp, writeFile, rm} = await import('node:fs/promises');
  const {join} = await import('node:path');
  const {readDeprecations} = await import('./deprecations.mjs');
  const root = await mkdtemp(join(process.env.ECSPECT_TEST_RUN,'deprecation-successors-'));
  try {
    const versions = ['1.0.0','2.0.0'];
    const pins = {releases:Object.fromEntries(versions.map(v => [v,{compiled_sha256:'a'.repeat(64)}]))};
    const annotation = {since:'0.9.0',message:'Withdrawn.'};
    const entries = [{pointer:'/objects/old',kind:'definition',status:'changed',before:annotation,
      after:{...annotation,superseded_by:[]},before_successors:[],after_successors:[]},
      {pointer:'/objects/ambiguous',kind:'definition',status:'retained',before:{...annotation,superseded_by:['same_name']},
        after:{...annotation,superseded_by:['same_name']},before_successors:[{reference:'same_name',pointer:null}],after_successors:[{reference:'same_name',pointer:null}]}];
    const manifest = {format_version:1,before_version:versions[0],after_version:versions[1],entries,summary:{before:2,after:2,by_status:{changed:1,retained:1}}};
    for (const [file,value] of [['deprecations.json',manifest],['ocsf-versions.json',pins],
      ['deprecation-targets.json',projectTargets(manifest,[{},{}],versions.map(()=> 'a'.repeat(64))) ]]) {
      await writeFile(join(root,file),JSON.stringify(value));
    }
    const model = readDeprecations(root);
    assert.equal(successorMessage(model.release(versions[0]).entries.get('/objects/old').annotation),'The source does not specify a successor.');
    assert.equal(successorMessage(model.release(versions[1]).entries.get('/objects/old').annotation),'The source explicitly lists no successor.');
    assert.deepEqual(model.release(versions[1]).entries.get('/objects/ambiguous').successors,[{reference:'same_name',pointer:null}]);
    assert.equal(model.release(versions[1]).targets.size,0);
  } finally { await rm(root,{recursive:true,force:true}); }
});
