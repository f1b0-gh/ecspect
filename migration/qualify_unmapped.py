"""Exact unmapped witness checks; no claim of normalization inside the container."""
from decimal import Decimal
import hashlib
import json


def require(condition, message):
    if not condition:
        raise ValueError(message)


def _object(pairs):
    result = {}
    for key, value in pairs:
        require(key not in result, 'duplicate JSON key in witness')
        result[key] = value
    return result


def _constant(_value):
    raise ValueError('non-JSON numeric constant in witness')


def exact_document(text):
    require(isinstance(text, str), 'witness document must be JSON text')
    require(len(text.encode('utf-8')) <= 1_048_576, 'witness document byte limit')
    try:
        value = json.loads(text, parse_float=Decimal, object_pairs_hook=_object,
                           parse_constant=_constant)
    except RecursionError as error:
        raise ValueError('witness document depth limit') from error
    pending = [(value, 0)]
    nodes = 0
    while pending:
        node, depth = pending.pop()
        nodes += 1
        require(nodes <= 65_536 and depth <= 64, 'witness document tree limit')
        if isinstance(node, dict):
            pending.extend((child, depth + 1) for child in node.values())
            for key in node:
                key.encode('utf-8')
        elif isinstance(node, list):
            pending.extend((child, depth + 1) for child in node)
        elif isinstance(node, str):
            node.encode('utf-8')
    return value


def exact_equal(left, right):
    pending = [(left, right)]
    while pending:
        a, b = pending.pop()
        if type(a) in (int, Decimal) and type(b) in (int, Decimal):
            if a != b:
                return False
        elif type(a) is not type(b):
            return False
        elif isinstance(a, dict):
            if a.keys() != b.keys():
                return False
            pending.extend((a[key], b[key]) for key in a)
        elif isinstance(a, list):
            if len(a) != len(b):
                return False
            pending.extend(zip(a, b))
        elif a != b:
            return False
    return True


def check_unmapped_candidates(rows):
    require(bool(rows), 'missing unmapped candidate witnesses')
    for row in rows:
        candidate_text = row['candidate']
        require(hashlib.sha256(candidate_text.encode()).hexdigest() == row['candidate_sha256'],
                'candidate fingerprint mismatch')
        candidate = exact_document(candidate_text)
        require(exact_equal(candidate, row['expected']), 'candidate differs from expected event')
        source = exact_document(row['source_json'])
        require(isinstance(source, dict) and isinstance(source.get('unmapped'), dict),
                'source witness requires an unmapped object')
        try:
            encoded = candidate['event']['ecspect']['original']['unmapped_json']
        except (KeyError, TypeError) as error:
            raise ValueError('missing encoded unmapped candidate') from error
        actual = exact_document(encoded)
        require(isinstance(actual, dict) and exact_equal(actual, source['unmapped']),
                'encoded candidate changes unmapped source values or occurrences')


def verify_report(report, specs, root, group, catalogue_sha):
    """Bind each independently expected class/scope to its actual candidate evidence."""
    require(report.get('catalogue_root') == root, 'wrong tested catalogue root')
    require(report.get('group') == group, 'wrong campaign group')
    require(report.get('complete_campaign') is True, 'partial campaign')
    require(report.get('complete_source_conversion') is False, 'unsupported whole-class claim')
    families = report.get('families', [])
    require(len(families) == len(specs), 'missing or extra families')
    expected = {spec['id']: spec for spec in specs}
    require(len(expected) == len(specs), 'duplicate expected binding')
    seen = set()
    counts = dict(routes=0, accepted=0, refused=0, contexts_refused=0)
    for family in families:
        identity = family['identity']
        binding = identity['id']
        require(binding in expected and binding not in seen, 'unexpected or repeated family')
        seen.add(binding)
        spec = expected[binding]
        require(identity['catalogue_sha256'] == catalogue_sha, 'catalogue fingerprint mismatch')
        require(identity['rule_sha256'] == spec['rule_sha256'], 'rule fingerprint mismatch')
        source = identity['source']
        require(source['class'] == spec['class'] and source['class_uid'] == spec['uid'],
                'source class mismatch')
        require(source['version'] == '1.9.0', 'source version mismatch')
        require(family.get('scope') == spec.get('scope'), 'State scope mismatch')
        routes = family['routes']
        require(len(routes) == spec['routes'], 'route count mismatch')
        activities = set()
        contexts = 0
        for route in routes:
            activity = route['activity']
            require(type(activity) is int and activity not in activities, 'duplicate or invalid activity')
            activities.add(activity)
            require(route['accepted'] == 4 and route['refused'] == 12, 'incomplete route probes')
            context_refused = route['context_refused']
            require(type(context_refused) is int and context_refused >= 1, 'missing context refusal')
            contexts += context_refused
            rows = route['witnesses']
            require(len(rows) == 1, 'one exact transport witness required per activity')
            check_unmapped_candidates(rows)
            for row in rows:
                raw = exact_document(row['source_json'])
                require(type(raw.get('class_uid')) is int and raw['class_uid'] == spec['uid']
                        and type(raw.get('activity_id')) is int and raw['activity_id'] == activity,
                        'candidate source does not match activity')
            counts['routes'] += 1
            counts['accepted'] += route['accepted']
            counts['refused'] += route['refused']
        require(contexts == spec['contexts'], 'context probe count mismatch')
        if 'activities' in spec:
            require(activities == set(spec['activities']), 'activity set mismatch')
        counts['contexts_refused'] += contexts
    return counts


def build_campaigns(root):
    import sys
    sys.path.insert(0, str(root / 'migration'))
    from qualify_original_size import CAMPAIGNS, digest
    from qualify_original_size_states import INCOMPATIBLE
    tasks = []

    def spec(name, uid, routes, contexts, scope=None, activities=None):
        suffix = ('.' + scope) if scope else ''
        binding = f"ocsf.{name.replace('/', '_') if scope else name}.unmapped{suffix}"
        filename = name.replace('/', '_') + '_unmapped' + ('_' + scope if scope else '') + '.ncl'
        result = dict(id=binding, **{'class':name}, uid=uid, routes=routes,
                      contexts=contexts, rule_sha256=digest(root/'correspondences/native'/filename))
        if scope:
            result['scope'] = scope
        if activities is not None:
            result['activities'] = activities
        return result

    tasks.append(dict(label='authentication', group='authentication', env={},
        test='unmapped_family::maintained_authentication_unmapped_preserves_independent_expected_contexts',
        specs=[spec('authentication',3002,9,9,activities=[0,1,2,3,4,5,6,7,99])]))
    tasks.append(dict(label='base-inventory', group='base_inventory', env={},
        test='unmapped_family::maintained_base_inventory_unmapped_preserves_independent_context',
        specs=[spec('base_event',0,2,2,activities=[0,99]),
               spec('inventory_info',5001,4,8,activities=[0,1,2,99])]))
    names = {
        'identity': 'original_size_identity::maintained_identity_unmapped_routes_and_contexts',
        'network-cloud': 'original_size_network::maintained_network_cloud_unmapped_routes_and_contexts',
        'endpoint': 'original_size_endpoint::maintained_endpoint_unmapped_routes_and_contexts',
        'event-rest': 'original_size_event_rest::maintained_event_rest_unmapped_routes_and_contexts',
        'special': 'original_size_special::maintained_special_unmapped_routes_and_contexts',
    }
    for group, test in names.items():
        for name, (uid, routes, extra) in CAMPAIGNS[group]['cases'].items():
            tasks.append(dict(label=group+'-'+name.replace('/','~'), group=group.replace('-','_'),
                env={'ECSPECT_UNMAPPED_CLASS':name}, test=test,
                specs=[spec(name,uid,routes,routes+extra)]))
    cases=json.loads((root/'fixtures/original-size-states/cases.json').read_text())['cases']
    require(len(cases)==30, 'State inventory changed; review campaign')
    for case in cases:
        scope=case['definition'].split('/')[1]
        activities=[0,99]+[int(a) for a in case['known_actions']]
        known=len(activities)-2
        contexts=len(activities)+known*(6+int(scope in INCOMPATIBLE))
        tasks.append(dict(label='state-'+scope, group='state',
            env={'ECSPECT_UNMAPPED_SCOPE':scope},
            test='original_size_states::maintained_state_unmapped_scopes_and_contexts',
            specs=[spec(case['source_class'],case['class_uid'],len(activities),contexts,
                        scope=scope,activities=activities)]))
    return tasks


def main():
    import argparse, os, subprocess, sys, time
    from pathlib import Path
    parser=argparse.ArgumentParser(description=__doc__)
    for name in ('root','run','binary'):
        parser.add_argument('--'+name,type=Path,required=True)
    parser.add_argument('--case',help='run one exact campaign label')
    args=parser.parse_args()
    root=args.root.resolve(strict=True); run=args.run.resolve(strict=True)
    binary=args.binary.resolve(strict=True)
    require(run.parent==Path('/tmp/ecspect') and run.stat().st_uid==os.getuid(), 'owned scratch run required')
    sys.path.insert(0,str(root/'migration'))
    import qualify_original_size as common
    import qualify_original_size_states as states
    tasks=build_campaigns(root)
    if args.case:
        tasks=[task for task in tasks if task['label']==args.case]
        require(len(tasks)==1, 'unknown exact campaign label')
    area=run/'evidence/unmapped-family';area.mkdir(exist_ok=True)
    require(not area.is_symlink(), 'campaign output symlink')
    frozen=common.sources(root);catalogue_sha=common.catalogue_fingerprint(frozen)
    source_sha=hashlib.sha256(json.dumps(frozen,sort_keys=True,separators=(',',':')).encode()).hexdigest()
    binary_sha=common.digest(binary)
    runner_hashes={str(Path(p).resolve()):common.digest(Path(p)) for p in [__file__,common.__file__,states.__file__]}
    (area/'sources.json').write_text(json.dumps(frozen,sort_keys=True,indent=2)+'\n')
    totals=dict(routes=0,accepted=0,refused=0,contexts_refused=0);results=[]
    for task in tasks:
        label=task['label'];test=task['test']
        paths={key:area/(label+suffix) for key,suffix in [('witness','.json'),('log','.log'),('time','-time.json'),('receipt','-receipt.json')]}
        require(all(not path.is_symlink() for path in paths.values()),'evidence symlink')
        binding=dict(root=str(root),source_sha256=source_sha,catalogue_sha256=catalogue_sha,
                     binary_sha256=binary_sha,runner_hashes=runner_hashes,task=task)
        old=json.loads(paths['receipt'].read_text()) if paths['receipt'].exists() else {}
        reuse=(old.get('binding')==binding and old.get('qualified') is True and old.get('exit_code')==0
               and all(paths[key].is_file() and old.get(key+'_sha256')==common.digest(paths[key])
                       for key in ('witness','log','time')))
        if not reuse:
            paths['witness'].unlink(missing_ok=True)
            env=os.environ.copy()
            for key in ('ECSPECT_UNMAPPED_CLASS','ECSPECT_UNMAPPED_SCOPE'):
                env.pop(key,None)
            env.update(task['env']);env.update(ECSPECT_UNMAPPED_ROOT=str(root),
                ECSPECT_UNMAPPED_WITNESS=str(paths['witness']),ECSPECT_TEST_RUN=str(run/'tests'),
                ECSPECT_SCRATCH_ROOT=str(run/'scratch'),LC_ALL='C')
            command=['/usr/bin/time','-f','{"max_rss_kb":%M,"elapsed_seconds":%e,"user_seconds":%U,"system_seconds":%S}',
                     '-o',str(paths['time']),str(binary),test,'--ignored','--exact','--nocapture']
            start=time.monotonic()
            with paths['log'].open('w') as stream:
                outcome=subprocess.run(command,cwd=root,env=env,stdout=stream,stderr=subprocess.STDOUT)
            old=dict(binding=binding,qualified=False,exit_code=outcome.returncode,
                     command=command,elapsed_seconds=time.monotonic()-start)
            old.update({key+'_sha256':common.digest(path) for key,path in paths.items()
                        if key!='receipt' and path.exists()})
            paths['receipt'].write_text(json.dumps(old,indent=2)+'\n')
        require(old['exit_code']==0, f"campaign failed: {paths['log']}")
        require(common.named_test_passed(paths['log'],test),'named Rust test did not pass exactly once')
        require(common.sources(root)==frozen and common.digest(binary)==binary_sha,'sources or binary changed')
        require(all(common.digest(Path(p))==sha for p,sha in runner_hashes.items()),'runner changed')
        report=json.loads(paths['witness'].read_text(),parse_float=Decimal,object_pairs_hook=_object,parse_constant=_constant)
        counts=verify_report(report,task['specs'],str(root),task['group'],catalogue_sha)
        old['qualified']=True;old['counts']=counts
        paths['receipt'].write_text(json.dumps(old,indent=2)+'\n')
        for key in totals:totals[key]+=counts[key]
        results.append(dict(label=label,receipt_sha256=common.digest(paths['receipt']),counts=counts))
        print(json.dumps(dict(qualified_case=label,reused=reuse,counts=counts)),flush=True)
    all_specs=[s for t in tasks for s in t['specs']]
    complete=args.case is None
    if complete:
        require(len(all_specs)==92 and len({s['id'] for s in all_specs})==92
                and len({s['class'] for s in all_specs})==87 and totals['routes']==636,
                'full maintained inventory not covered')
    report=dict(complete_family=complete,complete_source_conversion=False,
        source_classes=len({s['class'] for s in all_specs}),bindings=len(all_specs),counts=totals,
        root=str(root),catalogue_sha256=catalogue_sha,source_sha256=source_sha,
        binary_sha256=binary_sha,runner_hashes=runner_hashes,results=results,
        scope='Exact transport of the unmapped object with independently supplied context, not normalization of its properties')
    destination=area/('qualification.json' if complete else args.case+'-qualification.json')
    destination.write_text(json.dumps(report,indent=2)+'\n')
    print(json.dumps(dict(complete_family=complete,counts=totals)),flush=True)


if __name__=='__main__':
    main()
