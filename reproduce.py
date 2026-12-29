"""Clean reproducibility gate; errors fail closed, verify deterministic mesh hashes."""
import os,sys,subprocess,hashlib,json,shutil
from pathlib import Path
root=Path(__file__).resolve().parent
os.chdir(root)
results=root/'results';results.mkdir(exist_ok=True)
def run(name,args,timeout=180,env=None,check_godot=False):
    p=subprocess.run([str(x) for x in args],stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,timeout=timeout,env=env)
    (results/f"repro-{name}.log").write_text(p.stdout)
    if p.returncode or (check_godot and ("SCRIPT ERROR" in p.stdout or "ERROR:" in p.stdout)):
        print(p.stdout[-4000:]);raise RuntimeError(name)
    print("PASS",name,flush=True)
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def hashes():
    return {p.name:sha(p) for p in sorted((root/'game'/'models').glob('*.obj'))}
expected=json.loads((root/'mesh-hashes.json').read_text())
assert hashes()==expected,"bundled asset hashes differ"
cargo=os.environ.get('CARGO','cargo');lean=os.environ.get('LEAN','lean');godot=os.environ.get('GODOT','godot')
for p in sorted((root/'theory').glob('*.lean')):
    run('lean-'+p.stem,[lean,p])
    assert 'sorryAx' not in (results/f"repro-lean-{p.stem}.log").read_text()
run('rust-debug',[cargo,'test'])
run('rust-release',[cargo,'test','--release'])
run('simulate',[cargo,'run','--release','--bin','scsg'])
run('sweep',[cargo,'run','--release','--bin','shape_sweep'])
run('oracle',[sys.executable,'oracle.py'])
run('diffusion',[sys.executable,'diffusion_check.py'])
run('mesh',[sys.executable,'mesh_export.py'])
assert hashes()==expected,"re-generated asset hashes differ"
records=json.loads((results/'mesh-report.json').read_text())
assert sum(r['accepted'] for r in records)==27 and sum(not r['accepted'] for r in records)==3
if '--render' in sys.argv:
    (results/'captures').mkdir(exist_ok=True)
    run('godot-import',[godot,'--headless','--path','game','--editor','--import'],check_godot=True)
    env={**os.environ,'SCSG_CAPTURE':str(results/'captures')}
    run('godot-capture',[godot,'--path','game','--script','res://Capture.gd'],timeout=180,env=env,check_godot=True)
    run('godot-interaction',[godot,'--path','game','--script','res://InteractionTest.gd'],timeout=60,check_godot=True)
    for tag in ('capture','interaction'):
        assert 'PASS' in (results/f'repro-godot-{tag}.log').read_text()
print("PASS deterministic 27 OBJ asset SHA-256 hashes, 3 rejected cases, independent checks"+(" and native render" if '--render' in sys.argv else ""))
