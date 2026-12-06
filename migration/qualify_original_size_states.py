#!/usr/bin/env python3
"""Qualify explicitly selected State byte-size projections in bounded processes."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess
import time

from qualify_original_size import digest, sources, named_test_passed, catalogue_fingerprint
import qualify_original_size

TEST = 'original_size_states::original_size_states_preserve_explicit_scopes_and_context'
INCOMPATIBLE = {
    'configuration_assessment', 'configuration_inventory',
    'patch_installation_event', 'patch_installation_state',
    'software_inventory', 'software_sbom_inventory',
    'startup_inventory_source', 'live_evidence_source',
}


def expected_counts(case):
    known = len(case['known_actions'])
    routes = known + 2
    scope = case['definition'].split('/')[1]
    return dict(routes=routes, accepted=routes*5, values_refused=routes*4,
                contexts_refused=routes, actions_refused=known*5,
                subjects_refused=known, scopes_refused=known if scope in INCOMPATIBLE else 0,
                conflicts_refused=routes, headers_refused=1)


def main():
    if not __debug__:
        raise RuntimeError('verification requires Python assertions')
    parser = argparse.ArgumentParser(description=__doc__)
    for key in ('root', 'run', 'binary'):
        parser.add_argument('--'+key, type=Path, required=True)
    parser.add_argument('--scope', help='optional exact native State name')
    args = parser.parse_args()
    root = args.root.resolve(strict=True)
    run = args.run
    binary = args.binary.resolve(strict=True)
    assert not run.is_symlink() and run.stat().st_uid == os.getuid()
    assert run.parent == Path('/tmp/ecspect') and binary.is_relative_to(run/'target')
    fixture_dir = root/'fixtures/original-size-states'
    config = json.loads((fixture_dir/'cases.json').read_text())
    cases = config['cases']
    assert len(cases) == 30 and len({c['source_class'] for c in cases}) == 25
    assert len({c['id'] for c in cases}) == 30
    names = {c['definition'].split('/')[1] for c in cases}
    assert len(names) == 30 and all('/' not in n and n.replace('_', '').isalnum() for n in names)
    if args.scope:
        assert args.scope in names
        cases = [c for c in cases if c['definition'] == 'states/'+args.scope]
    priority = ['startup_inventory_source', 'live_evidence_source', 'software_sbom_inventory',
                'software_inventory', 'network_interface_inventory', 'job_inventory']
    cases = sorted(cases, key=lambda c: priority.index(c['definition'].split('/')[1])
                   if c['definition'].split('/')[1] in priority else len(priority))
    area = run/'evidence/state-size-by-scope'
    area.mkdir(exist_ok=True)
    assert not area.is_symlink() and area.stat().st_uid == os.getuid()
    frozen = sources(root)
    catalogue_sha = catalogue_fingerprint(frozen)
    source_sha = hashlib.sha256(json.dumps(frozen, sort_keys=True, separators=(',', ':')).encode()).hexdigest()
    binary_sha = digest(binary)
    runner_sha = digest(Path(__file__))
    (area/'sources.json').write_text(json.dumps(frozen, indent=2)+'\n')
    counts = {key: 0 for key in expected_counts(cases[0])}
    results = []
    catalogues = set()
    for case in cases:
        name = case['definition'].split('/')[1]
        witness = area/(name+'.json')
        log = area/(name+'.log')
        receipt = area/(name+'-receipt.json')
        timing = area/(name+'-time.json')
        binding = dict(source_sha256=source_sha, binary_sha256=binary_sha,
                       runner_sha256=runner_sha, shared_runner_sha256=digest(Path(qualify_original_size.__file__)),
                       catalogue_root=str(root), catalogue_sha256=catalogue_sha,
                       scope=case['definition'], test=TEST)
        old = json.loads(receipt.read_text()) if receipt.exists() else {}
        reuse = all(old.get(k) == v for k, v in binding.items()) and old.get('exit_code') == 0 and old.get('qualified') is True
        reuse = reuse and all(p.exists() and old.get(key) == digest(p) for p, key in [
            (witness, 'witness_sha256'), (log, 'log_sha256'), (timing, 'time_sha256')])
        reuse = reuse and named_test_passed(log, TEST)
        if not reuse:
            if witness.is_symlink():
                raise ValueError('witness symlink')
            witness.unlink(missing_ok=True)
            env = os.environ.copy()
            env.update(ECSPECT_STATE_SIZE_SCOPE=name, ECSPECT_STATE_SIZE_WITNESS=str(witness),
                       ECSPECT_SIZE_ROOT=str(root), ECSPECT_TEST_RUN=str(run/'tests'),
                       ECSPECT_SCRATCH_ROOT=str(run/'scratch'), LC_ALL='C')
            command = ['/usr/bin/time', '-f',
                       '{"max_rss_kb":%M,"elapsed_seconds":%e,"user_seconds":%U,"system_seconds":%S}',
                       '-o', str(timing), str(binary), TEST, '--ignored', '--exact', '--nocapture']
            start = time.monotonic()
            with log.open('w') as stream:
                outcome = subprocess.run(command, cwd=root, env=env, stdout=stream, stderr=subprocess.STDOUT)
            old = {**binding, 'command': command, 'exit_code': outcome.returncode, 'qualified': False,
                   'elapsed_seconds': time.monotonic()-start}
            for p, key in [(witness, 'witness_sha256'), (log, 'log_sha256'), (timing, 'time_sha256')]:
                if p.exists():
                    old[key] = digest(p)
            receipt.write_text(json.dumps(old, indent=2)+'\n')
        if old['exit_code'] != 0:
            raise RuntimeError(f'{name} failed; inspect {log}; no aggregate qualification issued')
        if not named_test_passed(log, TEST) or not witness.is_file() or witness.is_symlink():
            raise RuntimeError(f'{name}: one named successful test and a fresh witness are required')
        assert sources(root) == frozen and digest(binary) == binary_sha, 'source/binary changed'
        value = json.loads(witness.read_text())
        assert value.get('catalogue_root') == str(root), 'witness tested another catalogue root'
        assert value['complete_campaign'] and not value['complete_source_conversion']
        assert value['counts'] == expected_counts(case)
        scope, = value['scopes']
        assert scope['scope'] == name and scope['source_class'] == case['source_class']
        identity = scope['identity']
        assert identity['catalogue_sha256'] == catalogue_sha, 'witness catalogue differs from requested root snapshot'
        assert identity['id'] == case['id']
        assert identity['source']['class'] == case['source_class'] and identity['source']['class_uid'] == case['class_uid']
        catalogues.add(identity['catalogue_sha256'])
        covered = {}
        for row in scope['witnesses']:
            source = row['source']
            assert source['class_uid'] == case['class_uid'] and source['raw_data'] == 'é'
            assert hashlib.sha256(row['candidate'].encode()).hexdigest() == row['candidate_sha256']
            assert json.loads(row['candidate']) == row['expected']
            covered.setdefault(source['activity_id'], []).append(source.get('raw_data_size'))
        assert set(covered) == {0, 99, *map(int, case['known_actions'])}
        assert all(values == [None, 9223372036854775807] for values in covered.values())
        old['qualified'] = True
        receipt.write_text(json.dumps(old, indent=2)+'\n')
        for key, count in value['counts'].items():
            counts[key] += count
        results.append({'definition': case['definition'], 'source_class': case['source_class'],
                        'receipt_sha256': digest(receipt), 'witness_sha256': digest(witness),
                        'resource_usage': json.loads(timing.read_text()), 'reused_verified_receipt': reuse})
        print(json.dumps({'qualified_scope': name, 'routes': value['counts']['routes'], 'reused': reuse}), flush=True)
    assert len(catalogues) == 1
    if args.scope is None:
        assert counts == dict(routes=100, accepted=500, values_refused=400, contexts_refused=100,
                              actions_refused=200, subjects_refused=40, scopes_refused=14,
                              conflicts_refused=100, headers_refused=30)
    report = dict(complete_campaign=args.scope is None, complete_source_conversion=False,
                  catalogue_root=str(root),
                  catalogue_sha256=catalogues.pop(), source_sha256=source_sha,
                  binary_sha256=binary_sha, runner_sha256=runner_sha, counts=counts,
                  source_classes=sorted({c['source_class'] for c in cases}), results=results,
                  scope='Source-reported byte size only; independent native context; no full class conversion')
    (area/('qualification.json' if args.scope is None else args.scope+'-qualification.json')).write_text(json.dumps(report, indent=2)+'\n')
    print(json.dumps({'complete_campaign': report['complete_campaign'], 'counts': counts}), flush=True)


if __name__ == '__main__':
    main()
