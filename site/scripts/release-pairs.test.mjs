import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {createHash} from 'node:crypto';
import {mkdtempSync, writeFileSync, readFileSync, rmSync, mkdirSync} from 'node:fs';
import {join} from 'node:path';
import test from 'node:test';
import {readPairRegistry} from './release-pairs.mjs';
import {loadComparisons} from './version-comparison.mjs';
import {loadDeprecationHistory} from './deprecations.mjs';

const hash = digit => digit.repeat(64);
const write = (file, value) => writeFileSync(file, JSON.stringify(value) + '\n');
const known = '/objects/old', added = '/objects/later';
const releases = [
  {from_version:'1.0.0',to_version:'2.0.0',directory:'one'},
  {from_version:'2.0.0',to_version:'3.0.0-test',directory:'two'},
];

function publishFixture(root, pair, beforeDigest, afterDigest, newOccurrence) {
  const {from_version, to_version} = pair;
  const dir = join(root, pair.directory);
  mkdirSync(join(dir,'comparison'),{recursive:true});
  write(join(dir,'comparison/manifest.json'), {
    format_version:1, from_version, to_version, before_sha256:beforeDigest,
    after_sha256:afterDigest, total:0, sections:{},
  });
  const annotation = {since:'0.8.0',message:'Use the successor.',superseded_by:[]};
  const common = {pointer:known,kind:'definition',status:'retained',before:annotation,
    after:annotation,before_successors:[],after_successors:[]};
  const entries = [common];
  if (newOccurrence) entries.push({...common,pointer:added,status:'added_occurrence',before:null});
  const summary = {before:1,after:entries.length,by_status:newOccurrence ? {retained:1,added_occurrence:1} : {retained:1}};
  write(join(dir,'deprecations.json'),{format_version:1,before_version:from_version,after_version:to_version,entries,summary});
  const pins = {[from_version]:{compiled_sha256:beforeDigest},[to_version]:{compiled_sha256:afterDigest}};
  write(join(dir,'ocsf-versions.json'),{releases:pins});
  const projections = Object.fromEntries(Object.entries(pins).map(([v,data]) => [v,{...data,targets:{}}]));
  write(join(dir,'deprecation-targets.json'),{format_version:1,releases:projections,values:{}});
}

test('retains existing URLs, sources and prospective occurrences when another pair shares a release', () => {
  const root = mkdtempSync(join(process.env.ECSPECT_TEST_RUN,'pair-registry-'));
  try {
    const file = join(root,'registry.json');
    write(file,{format_version:1,pairs:releases});
    publishFixture(root,releases[0],hash('a'),hash('b'),false);
    publishFixture(root,releases[1],hash('b'),hash('c'),true);
    const registry = readPairRegistry(file,root);
    const comparisons = loadComparisons(registry);
    assert.deepEqual(comparisons.map(p => p.pair),['ocsf-1.0.0-to-2.0.0','ocsf-2.0.0-to-3.0.0-test']);
    const history = loadDeprecationHistory(registry);
    assert.deepEqual(history.releases.map(r => r.version),['1.0.0','2.0.0','3.0.0-test']);
    const middle = history.release('2.0.0');
    assert.equal(middle.entries.get(known).history.length,2);
    assert.equal(middle.entries.get(added).annotation,null);
    assert.equal(middle.active.length,1);
    assert.equal(history.release('3.0.0-test').entries.get(added).annotation.since,'0.8.0');
    assert.equal(history.raw,readFileSync(join(root,'one/deprecations.json'),'utf8'));
    assert.equal(history.reports[1].raw,readFileSync(join(root,'two/deprecations.json'),'utf8'));

    const second = join(root,'two');
    write(join(second,'comparison/manifest.json'),{...comparisons[1].manifest,before_sha256:hash('d')});
    assert.throws(() => loadComparisons(registry),/digest/i);
    const annotations = JSON.parse(readFileSync(join(second,'deprecations.json'),'utf8'));
    annotations.entries[0].before.message = 'Conflicting source.';
    write(join(second,'deprecations.json'),annotations);
    assert.throws(() => loadDeprecationHistory(registry),/conflicting deprecation annotation/i);
    write(file,{format_version:1,pairs:[{...releases[0],directory:'../escape'}]});
    assert.throws(() => readPairRegistry(file,root),/directory/i);
    write(file,{format_version:1,pairs:[releases[0],{...releases[0],directory:'two'}]});
    assert.throws(() => readPairRegistry(file,root),/repeated comparison/i);
  } finally { rmSync(root,{recursive:true,force:true}); }
});

test('serves the reconciled mapping report only for its registered release and digest', () => {
  const root = mkdtempSync(join(process.env.ECSPECT_TEST_RUN,'mapping-review-'));
  try {
    const [first, second] = releases;
    publishFixture(root, first, hash('a'), hash('b'), false);
    publishFixture(root, second, hash('b'), hash('c'), true);
    const file = join(root,'pairs.json');
    const report = join(root,'one','mapping-review.json');
    write(report, {ocsf_version:first.to_version, attributes:[], historical:[]});
    const raw = readFileSync(report,'utf8');
    const pin = createHash('sha256').update(raw).digest('hex');
    write(file,{format_version:1,pairs:[{...first,mapping_review_sha256:pin},second]});
    const registered = readPairRegistry(file,root);
    const results = loadComparisons(registered);
    assert.equal(results[0].files.get('mapping-review.json'),raw);
    assert.equal(results[1].files.has('mapping-review.json'),false);
    write(report, {ocsf_version:second.to_version, attributes:[], historical:[]});
    assert.throws(() => loadComparisons(registered),/mapping review digest/i);
    const otherPin = createHash('sha256').update(readFileSync(report)).digest('hex');
    write(file,{format_version:1,pairs:[{...first,mapping_review_sha256:otherPin}]});
    assert.throws(() => loadComparisons(readPairRegistry(file,root)),/mapping review release/i);
    write(file,{format_version:1,pairs:[{...first,mapping_review_sha256:'incorrect'}]});
    assert.throws(() => readPairRegistry(file,root),/mapping review digest/i);
  } finally { rmSync(root,{recursive:true,force:true}); }
});

test('the upgrade preflight pins every registered mapping exclusion report', () => {
  const site = new URL('../',import.meta.url);
  const registry = JSON.parse(readFileSync(new URL('ocsf-comparisons.json',site),'utf8'));
  const inventory = JSON.parse(execFileSync(process.execPath,['scripts/upgrade-fixtures.mjs'],{cwd:site, encoding:'utf8'}));
  for (const pair of registry.pairs.filter(pair => pair.mapping_exclusions_sha256)) {
    assert.equal(inventory['migration/' + pair.directory + '/mapping-exclusions.json'], pair.mapping_exclusions_sha256);
  }
});
