#!/usr/bin/env python3
"""Run maintained Rust size cases in separate processes with one current receipt per class."""
import argparse
import hashlib
import json
import os
import re
from pathlib import Path
import subprocess
import time

CAMPAIGNS = {
 'special': {'cases': {'win/windows_resource_activity': (201003, 3, 12), 'airborne_broadcast_activity': (8002, 4, 20), 'drone_flights_activity': (8001, 4, 22)},
             'test': 'original_size_special::maintained_special_original_size_routes_and_contexts',
             'env': 'SPECIAL', 'routes': 11, 'additional': 54},
 'event-rest': {'cases': {'datastore_activity': (6005, 12, 40), 'file_hosting': (6006, 19, 17), 'network_remediation_activity': (7004, 8, 6), 'remediation_activity': (7001, 8, 6), 'file_remediation_activity': (7002, 8, 6), 'process_remediation_activity': (7003, 8, 6), 'email_activity': (4009, 7, 20), 'email_file_activity': (4011, 5, 18), 'email_url_activity': (4012, 5, 18), 'security_finding': (2001, 5, 18), 'incident_finding': (2005, 5, 12), 'data_security_finding': (2006, 6, 20), 'vulnerability_finding': (2002, 5, 15), 'compliance_finding': (2003, 5, 15), 'detection_finding': (2004, 5, 15), 'application_security_posture_finding': (2007, 5, 15), 'iam_analysis_finding': (2008, 5, 15), 'scan_activity': (6007, 12, 10), 'ftp_activity': (4008, 8, 30), 'network_file_activity': (4010, 18, 48), 'web_resources_activity': (6001, 10, 8)}, 'test': 'original_size_event_rest::maintained_remaining_event_original_size_routes_and_subjects', 'env': 'EVENT_REST', 'routes': 169, 'additional': 358},
 'endpoint': {'cases': {'script_activity': (1009, 3, 2), 'module_activity': (1005, 5, 3), 'file_activity': (1001, 16, 14), 'kernel_extension_activity': (1002, 4, 2), 'kernel_activity': (1003, 6, 4), 'memory_activity': (1004, 11, 9), 'process_activity': (1007, 7, 5), 'scheduled_job_activity': (1006, 8, 6), 'event_log_actvity': (1008, 12, 10), 'peripheral_activity': (1010, 7, 5), 'device_power_state_activity': (1011, 8, 6), 'win/registry_value_activity': (201002, 6, 28), 'win/registry_key_activity': (201001, 11, 27), 'win/windows_service_activity': (201004, 9, 21), 'clipboard_activity': (1012, 5, 0), 'smb_activity': (4006, 8, 30), 'application_lifecycle': (6002, 10, 0), 'application_error': (6008, 4, 0)}, 'test': 'original_size_endpoint::maintained_endpoint_original_size_routes_and_subjects', 'env': 'ENDPOINT', 'routes': 140, 'additional': 172},
 'identity': {
  'cases': {'role_management':(3008,13,2),'user_management':(3007,21,2),
            'web_resource_access_activity':(6004,6,0),'account_change':(3001,14,0),
            'authorize_session':(3003,5,0),'entity_management':(3004,15,0),
            'group_management':(3006,15,0),'user_access':(3005,6,0)},
  'test':'original_size_identity::maintained_identity_original_size_routes_and_independent_expected_contexts',
  'env':'IDENTITY','routes':95,'additional':4},
 'network-cloud': {
  'cases': {'dns_activity':(4003,5,7),'network_activity':(4001,9,21),
            'dhcp_activity':(4004,11,45),'rdp_activity':(4005,10,40),
            'ntp_activity':(4013,9,35),'ssh_activity':(4007,9,21),
            'tunnel_activity':(4014,5,9),'api_activity':(6003,6,12),
            'http_activity':(4002,42,240)},
  'test':'original_size_network::maintained_network_cloud_original_size_routes_and_context_guards',
  'env':'NETWORK','routes':106,'additional':430},
}

def class_label(name):
    if not re.fullmatch(r'[a-z][a-z0-9_]*(?:/[a-z][a-z0-9_]*)?', name):
        raise ValueError('noncanonical source class')
    return name.replace('/', '~')

def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

def named_test_passed(log, test):
    lines = log.read_text().splitlines()
    return (lines.count(f'test {test} ... ok') == 1
            and sum(line.startswith('test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured;')
                    for line in lines) == 1)

def sources(root):
    paths = [root / name for name in ('Cargo.toml','Cargo.lock','rust-toolchain.toml') if (root/name).is_file()]
    for area in ('crates','catalogue','correspondences','reference','fixtures'):
        paths.extend(p for p in (root/area).rglob('*') if p.is_file())
    if any(p.is_symlink() for p in paths):
        raise ValueError('source symlink')
    return {str(p.relative_to(root)):digest(p) for p in sorted(paths)}

def catalogue_fingerprint(frozen):
    # Same maintained Nickel set and canonical map encoding as snapshot::capture.
    selected = {name: sha for name, sha in frozen.items()
                if name.endswith('.ncl') and name.startswith(
                    ('catalogue/', 'reference/', 'correspondences/', 'crates/ecspect-core/reference/'))}
    return hashlib.sha256(json.dumps(selected, sort_keys=True, ensure_ascii=False,
                                    separators=(',', ':')).encode()).hexdigest()

def main():
    if not __debug__:
        raise RuntimeError('verification requires Python assertions')
    parser=argparse.ArgumentParser(description=__doc__)
    for key in ('root','run','binary'):parser.add_argument('--'+key,type=Path,required=True)
    parser.add_argument('--campaign',choices=CAMPAIGNS,required=True)
    args=parser.parse_args();config=CAMPAIGNS[args.campaign];cases=config['cases'];test=config['test'];prefix=config['env'];root=args.root.resolve(strict=True);run=args.run;binary=args.binary.resolve(strict=True)
    if run.is_symlink() or run.stat().st_uid!=os.getuid() or run.parent!=Path('/tmp/ecspect'):
        raise ValueError('owned direct /tmp/ecspect run required')
    if not binary.is_relative_to(run/'target'):
        raise ValueError('binary must belong to the active run target')
    area=run/'evidence'/(args.campaign+'-by-class');area.mkdir(exist_ok=True)
    assert not area.is_symlink() and area.stat().st_uid==os.getuid()
    frozen=sources(root);binary_sha=digest(binary);runner_sha=digest(Path(__file__))
    catalogue_sha=catalogue_fingerprint(frozen)
    source_sha=hashlib.sha256(json.dumps(frozen,sort_keys=True,separators=(',',':')).encode()).hexdigest()
    (area/'sources.json').write_text(json.dumps(frozen,indent=2)+'\n')
    counts={k:0 for k in ('routes','accepted','values_refused','contexts_refused','conflicts_refused','headers_refused','additional_contexts_refused')}
    results=[];catalogues=set()
    for name,(uid,routes,additional) in cases.items():
        label=class_label(name)
        witness=area/(label+'.json');receipt=area/(label+'-receipt.json');log=area/(label+'.log');timing=area/(label+'-time.json')
        binding={'source_sha256':source_sha,'binary_sha256':binary_sha,'runner_sha256':runner_sha,'catalogue_root':str(root),'catalogue_sha256':catalogue_sha,'class':name,'test':test}
        old=json.loads(receipt.read_text()) if receipt.exists() else {}
        reuse=all(old.get(k)==v for k,v in binding.items()) and old.get('qualified') is True and old.get('exit_code')==0 and witness.exists() and old.get('witness_sha256')==digest(witness) and timing.exists() and log.exists() and old.get('time_sha256')==digest(timing) and old.get('log_sha256')==digest(log) and named_test_passed(log,test)
        if not reuse:
            if witness.is_symlink():
                raise ValueError('witness symlink')
            witness.unlink(missing_ok=True)
            env=os.environ.copy();env.update({f'ECSPECT_{prefix}_SIZE_CLASS':name,f'ECSPECT_{prefix}_SIZE_WITNESS':str(witness),'ECSPECT_SIZE_ROOT':str(root),'ECSPECT_TEST_RUN':str(run/'tests'),'ECSPECT_SCRATCH_ROOT':str(run/'scratch'),'LC_ALL':'C'})
            command=['/usr/bin/time','-f','{"max_rss_kb":%M,"elapsed_seconds":%e,"user_seconds":%U,"system_seconds":%S}','-o',str(timing),str(binary),test,'--ignored','--exact','--nocapture']
            start=time.monotonic()
            with log.open('w') as stream:result=subprocess.run(command,env=env,cwd=root,stdout=stream,stderr=subprocess.STDOUT)
            old={**binding,'command':command,'exit_code':result.returncode,'qualified':False,'elapsed_seconds':time.monotonic()-start}
            old['log_sha256']=digest(log)
            if timing.exists():old['time_sha256']=digest(timing)
            if witness.exists():old['witness_sha256']=digest(witness)
            receipt.write_text(json.dumps(old,indent=2)+'\n')
        if old['exit_code']!=0:
            raise RuntimeError(f'{name} failed; inspect {log}; no aggregate qualification issued')
        if not named_test_passed(log,test) or not witness.is_file() or witness.is_symlink():
            raise RuntimeError(f'{name}: one named successful test and a fresh witness are required')
        assert digest(binary)==binary_sha and sources(root)==frozen,'sources/binary changed'
        v=json.loads(witness.read_text())
        assert v.get('catalogue_root')==str(root),'witness tested another catalogue root'
        assert v['complete_campaign'] is True and v['complete_source_conversion'] is False
        assert v['selected_class']==name and v['source_classes']==1
        expected=dict(routes=routes,accepted=routes*5,values_refused=routes*4,contexts_refused=routes,conflicts_refused=routes,headers_refused=1,additional_contexts_refused=additional)
        assert all(v[k]==n for k,n in expected.items())
        family,=v['families'];assert family['source_class']==name
        identity=family['identity'];assert identity['id']==f'ocsf.{name}.original_size'
        assert identity['catalogue_sha256']==catalogue_sha,'witness catalogue differs from requested root snapshot'
        assert identity['source']['class']==name and identity['source']['class_uid']==uid
        catalogues.add(identity['catalogue_sha256'])
        examples=family['witnesses'];assert len(examples)==routes*2
        covered={}
        for row in examples:
            source=row['source'];assert source['class_uid']==uid and source['activity_id']==row['activity']
            assert hashlib.sha256(row['candidate'].encode()).hexdigest()==row['candidate_sha256']
            assert json.loads(row['candidate'])==row['expected']
            covered.setdefault(row['activity'],[]).append(source.get('raw_data_size'))
        assert len(covered)==routes and all(values==[None,9223372036854775807] for values in covered.values())
        old['qualified']=True
        receipt.write_text(json.dumps(old,indent=2)+'\n')
        for key in counts:counts[key]+=v[key]
        results.append({'class':name,'receipt_sha256':digest(receipt),'witness_sha256':digest(witness),'resource_usage':json.loads(timing.read_text()),'reused_verified_receipt':reuse})
        print(json.dumps({'qualified_class':name,'routes':routes,'reused':reuse}),flush=True)
    routes=config['routes']
    assert len(catalogues)==1 and counts==dict(routes=routes,accepted=routes*5,values_refused=routes*4,contexts_refused=routes,conflicts_refused=routes,headers_refused=len(cases),additional_contexts_refused=config['additional'])
    report={'complete_campaign':True,'complete_source_conversion':False,'campaign':args.campaign,'classes':list(cases),'catalogue_root':str(root),'catalogue_sha256':catalogues.pop(),'source_sha256':source_sha,'binary_sha256':binary_sha,'runner_sha256':runner_sha,'counts':counts,'results':results,'scope':'original byte size projection with independently supplied context; not full class normalization'}
    (area/'qualification.json').write_text(json.dumps(report,indent=2)+'\n')
    print(json.dumps({'complete_campaign':True,'counts':counts}),flush=True)

if __name__=='__main__':main()
