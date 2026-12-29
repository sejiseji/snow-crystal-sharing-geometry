import os,sys,subprocess,hashlib,json
from pathlib import Path
root=Path(__file__).resolve().parent;os.chdir(root);results=root/'results';results.mkdir(exist_ok=True)
def run(name,args,env=None,godot=False):
 p=subprocess.run([str(x) for x in args],stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,timeout=300,env=env)
 (results/f'repro-{name}.log').write_text(p.stdout)
 assert p.returncode==0 and not(godot and ('ERROR:' in p.stdout or 'SCRIPT ERROR' in p.stdout)),p.stdout[-4000:]
 print('PASS',name,flush=True)
def hashes():return {p.name:hashlib.sha256(p.read_bytes()).hexdigest() for p in sorted((root/'game/models').glob('*')) if p.suffix in ('.obj','.mtl')}
exp=json.loads((root/'mesh-hashes.json').read_text());assert hashes()==exp
cargo=os.environ.get('CARGO','cargo');lean=os.environ.get('LEAN','lean');godot=os.environ.get('GODOT','godot')
for p in sorted((root/'theory').glob('*.lean')):
 run('lean-'+p.stem,[lean,p]);assert 'sorryAx' not in (results/f'repro-lean-{p.stem}.log').read_text()
run('rust-debug',[cargo,'test']);run('rust-release',[cargo,'test','--release']);run('composition',[cargo,'run','--release','--bin','scsg'])
run('oracle-rust',[cargo,'run','--release','--bin','ecs_oracle']);run('oracle',[sys.executable,'oracle.py'])
run('mesh',[sys.executable,'mesh_export.py']);run('compare-mesh',[sys.executable,'compare_mesh.py']);run('vapor-plot',[sys.executable,'vapor_plot.py'])
assert hashes()==exp and len(exp)==33
if '--render' in sys.argv:
 (results/'captures').mkdir(exist_ok=True)
 run('godot-import',[godot,'--headless','--path','game','--editor','--import'],godot=True)
 run('godot-render',[godot,'--path','game','--script','res://Capture.gd'],env={**os.environ,'ECS_CAPTURE':str(results/'captures')},godot=True)
 run('godot-interaction',[godot,'--path','game','--script','res://InteractionTest.gd'],godot=True)
 run('godot-plot',[godot,'--headless','--path','game','--script','res://Plot.gd'],env={**os.environ,'ECS_RESULTS':str(results)},godot=True)
 for n in ['godot-render','godot-interaction','godot-plot']:assert 'PASS' in (results/f'repro-{n}.log').read_text()
print('PASS 33 deterministic OBJ/MTL hashes and all independent checks')
