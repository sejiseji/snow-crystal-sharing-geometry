import os,sys,subprocess,hashlib,json
from pathlib import Path
root=Path(__file__).resolve().parent;os.chdir(root);results=root/'results';results.mkdir(exist_ok=True)
def run(name,args,env=None,godot=False):
 p=subprocess.run([str(x) for x in args],stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,timeout=300,env=env)
 (results/f'repro-{name}.log').write_text(p.stdout)
 assert p.returncode==0 and not(godot and ('ERROR:' in p.stdout or 'SCRIPT ERROR' in p.stdout)),p.stdout[-4000:]
 print('PASS',name,flush=True)
cargo=os.environ.get('CARGO','cargo');lean=os.environ.get('LEAN','lean');godot=os.environ.get('GODOT','godot')
for p in sorted((root/'theory').glob('*.lean')):
 run('lean-'+p.stem,[lean,p]);assert 'sorryAx' not in (results/f'repro-lean-{p.stem}.log').read_text()
run('rust-debug',[cargo,'test']);run('rust-release',[cargo,'test','--release']);run('build',[cargo,'build','--release','--bin','scsg_runtime'])
binary=root/'target'/'release'/('scsg_runtime.exe' if os.name=='nt' else 'scsg_runtime')
# The preset executable path is configurable, but clean reproduction uses Cargo's standard target path.
expected=json.loads((root/'payload-hashes.json').read_text())
for name in ['single','multi','layered']:
 run(name,[binary,name,results/f'{name}.json'])
 assert hashlib.sha256((results/f'{name}.json').read_bytes()).hexdigest()==expected[name]
run('oracle',[sys.executable,'oracle.py'])
# Rejection must neither overwrite an existing payload nor leave a partial file.
ref=results/'single.json';before=ref.read_bytes()
p=subprocess.run([str(binary),'unrecognized',str(ref)],capture_output=True)
assert p.returncode!=0 and ref.read_bytes()==before and not ref.with_suffix('.scsg-tmp').exists()
print('PASS invalid runtime preset preserves existing payload')
if '--render' in sys.argv:
 (results/'captures').mkdir(exist_ok=True)
 run('godot-import',[godot,'--headless','--path','game','--editor','--import'],godot=True)
 env={**os.environ,'SCSG_CAPTURE':str(results/'captures'),'SCSG_HASHES':json.dumps(expected)}
 env.pop('SCSG_RUNTIME',None)
 run('godot-render',[godot,'--path','game','--script','res://Capture.gd'],env=env,godot=True)
 assert 'PASS controls' in (results/'repro-godot-render.log').read_text()
print('PASS all 3 payload hashes, independent mesh checks and reproducible runtime')
