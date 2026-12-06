"""Verify the existing UID/query, confidence and observation exports in order."""
import json
import os
from pathlib import Path
import subprocess
import time

from qualify_original_size import digest
from pinned_verification_inputs import PinnedInputs


def observe(receipt, terminal, pid, started, current_start, *, command_exits=False):
    if type(pid) is not int or pid<=0 or type(receipt.get('driver_pid')) is not int or receipt['driver_pid']!=pid:
        raise ValueError('producer identity changed')
    if receipt.get('status')==terminal:
        codes=([item.get('exit_code') for item in receipt.get('commands',[]) if isinstance(item,dict)]
               if command_exits else [receipt.get('exit_code')])
        if (receipt.get('active_pid') is not None or not codes
            or (command_exits and len(codes)!=len(receipt.get('commands',[])))
            or any(type(code) is not int or code!=0 for code in codes)):
            raise ValueError('terminal producer did not exit successfully')
        return True
    if receipt.get('status') not in {'running','exporting','staging'}:
        raise ValueError('producer stopped without successful terminal receipt')
    if started is None or current_start is None or current_start!=started:
        raise ValueError('original producer handle missing or replaced; no restart attempted')
    return False


def process_start(pid):
    try:
        fields=(Path('/proc')/str(pid)/'stat').read_text().rsplit(')',1)[1].split()
        return None if fields[0]=='Z' else fields[19]
    except (FileNotFoundError,ProcessLookupError):
        return None


def sample(job, repo, pid=None, started=None, *, read_json=None, read_start=process_start, read_command=None):
    if read_json is None:read_json=lambda path:json.loads(path.read_text())
    if read_command is None:
        def read_command(process):
            try:return [os.fsdecode(v) for v in (Path('/proc')/str(process)/'cmdline').read_bytes().split(b'\0') if v]
            except (FileNotFoundError,ProcessLookupError):return []
    first=pid is None
    if first:pid=read_json(repo/job['receipt'])['driver_pid']
    current=read_start(pid);command=read_command(pid)
    # Observe the process first, then read the latest atomic receipt: a producer
    # may have written success and exited while its process handle was sampled.
    receipt=read_json(repo/job['receipt'])
    remaining=command[1:]
    while remaining and remaining[0] in {'-B','-u'}:remaining=remaining[1:]
    matches=(bool(command) and Path(command[0]).name in {'python3','python3.12'}
        and len(remaining)==1 and remaining[0] in {job['producer'],str(repo/job['producer'])})
    if receipt.get('status')!=job['terminal'] and not matches:
        receipt=read_json(repo/job['receipt'])
        if receipt.get('status')!=job['terminal']:
            raise ValueError('original producer command missing or replaced; reconcile without restart')
    started=current if first else started
    ready=observe(receipt,job['terminal'],pid,started,current,command_exits=job.get('command_exits',False))
    return receipt,pid,started,ready


def require_new_proof(path):
    if path.exists() or path.is_symlink():
        raise ValueError('unexpected existing proof requires independent reconciliation; no reuse or rerun')


JOBS=[
    dict(name='uid_query',receipt='evidence/runtime-restart/query-audit-recovered.json',terminal='passed',
        producer='evidence/runtime-restart/queue-query-audit.py',
        verifier='evidence/runtime-restart/verify-recovered-query-csv.py',
        proof='evidence/runtime-restart/query-csv-verification-recovered.json',
        expected='complete_native_cumulative_csv_verified',binding='candidate_receipt_sha256'),
    dict(name='confidence',receipt='evidence/full-confidence/execution.json',
        producer='migration/export_full_confidence.py',
        terminal='export_passed_pending_cumulative_verification',verifier='migration/verify_full_confidence.py',
        proof='evidence/full-confidence/verification.json',expected='full_confidence_cumulative_csv_verified',
        binding='execution_sha256',command_exits=True),
    dict(name='observation',receipt='evidence/observation-cumulative/execution.json',
        producer='migration/export_observation_cumulative.py',
        terminal='full_export_passed_pending_cumulative_verification',verifier='migration/verify_observation_cumulative.py',
        proof='evidence/observation-cumulative/verification.json',expected='observation_full_registry_cumulative_csv_verified',
        binding='execution_sha256'),
]


def main():
    if not __debug__:
        raise RuntimeError('enabled assertions required')
    repo=Path(__file__).resolve().parents[1]
    area=repo/'evidence/correspondence-chain';assert not area.exists(), 'existing chain must be inspected, not restarted'
    jobs=[]
    for spec in JOBS:
        require_new_proof(repo/spec['proof'])
        _,pid,started,_=sample(spec,repo)
        jobs.append(dict(spec,status='waiting',producer_pid=pid,process_start=started,
            verifier_sha256=digest(repo/spec['verifier'])))
    area.mkdir();output=area/'execution.json'
    state=dict(status='running',driver_pid=os.getpid(),driver_sha256=digest(Path(__file__)),
        jobs=jobs,active_pid=None,main_integrated=False)
    completed=PinnedInputs()
    support=[Path(__file__),repo/'migration/pinned_verification_inputs.py',
        repo/'migration/compare_source_inventory.py',repo/'migration/qualify_original_size.py',
        repo/'migration/observation_cumulative_csv.py',repo/'migration/verify_observation_csv.py']
    state['support_pins']={str(p.relative_to(repo)):digest(p) for p in support}
    for name,fingerprint in state['support_pins'].items():completed.require(repo/name,fingerprint)
    def save():
        temporary=output.with_suffix('.tmp');temporary.write_text(json.dumps(state,indent=2)+'\n');temporary.replace(output)
    save()
    try:
        for job in jobs:
            receipt_path=repo/job['receipt'];proof_path=repo/job['proof']
            while True:
                _,_,_,ready=sample(job,repo,job['producer_pid'],job['process_start'])
                job['observed_unix']=time.time();save()
                if ready:break
                time.sleep(5)
            assert digest(repo/job['verifier'])==job['verifier_sha256']
            completed.check()
            require_new_proof(proof_path)
            log=area/(job['name']+'.log')
            with log.open('x') as stream:
                child=subprocess.Popen(['python3','-B',str(repo/job['verifier'])],cwd=repo,
                    stdout=stream,stderr=subprocess.STDOUT)
                state['active_pid']=child.pid;job['status']='verifying';save();code=child.wait()
            state['active_pid']=None
            job.update(exit_code=code,log_sha256=digest(log));save()
            assert code==0, 'verifier refused: '+job['name']
            proof=completed.read(proof_path)
            assert proof['status']==job['expected'] and proof['verifier_sha256']==job['verifier_sha256']
            completed.require(receipt_path,proof[job['binding']])
            completed.require(repo/job['verifier'],job['verifier_sha256'])
            job.update(status='verified',proof_sha256=completed.fingerprint(proof_path),
                receipt_sha256=completed.fingerprint(receipt_path));save()
        completed.check()
        state['status']='three_cumulative_correspondence_gates_verified';save();print(state['status'])
    except BaseException as error:
        state.update(status='failed',error=str(error));save();raise


if __name__=='__main__':
    main()
