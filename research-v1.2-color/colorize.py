"""Independent geometry and label check; color annotation only, same vertices/faces."""
import csv,math,json,hashlib
from pathlib import Path
root=Path(__file__).resolve().parent
corners=[(1,1),(0,2),(-1,1),(-1,-1),(0,-2),(1,-1)]
dirs=[(1,0,0),(0,1,0),(-1,1,0),(-1,0,0),(0,-1,0),(1,-1,0),(0,0,1),(0,0,-1)]
# Deliberately distinguishable, soft palette; actual rendered illumination separate.
palette=[(0.32,0.72,0.88),(0.97,0.76,0.41),(0.66,0.49,0.88)]
palettes={'lattice':palette,'epoch':[(0.96,0.86,0.66),(0.68,0.57,0.87),(0.30,0.69,0.88)]}
for mode,pal in palettes.items():
 mtl=root/'game/models'/f'{mode}.mtl'
 mtl.write_text(''.join(f'newmtl C{i}\nKd {r:.4f} {g:.4f} {b:.4f}\nKa 0.2 0.2 0.2\nKs 0.05 0.05 0.05\nNs 22\nd 1\nillum 2\n\n' for i,(r,g,b) in enumerate(pal)))
def readocc(n):return {tuple(map(int,x.split(','))) for x in (root/'inputs'/f'{n}.occ').read_text().splitlines()}
for name in ['fern','branch']:
 old=readocc(name+'-early');mid=readocc(name+'-middle');end=readocc(name+'-final')
 assert old<=mid<=end
 rows=list(csv.DictReader((root/'results'/f'{name}-labels.csv').open()))
 expected={(q,r,z,k) for q,r,z in end for k,(a,b,c) in enumerate(dirs) if (q+a,r+b,z+c) not in end}
 assert {tuple(int(r[k]) for k in ('q','r','z','side')) for r in rows}==expected and len(expected)==len(rows)
 verts=[];index={};faces=[];normal_ids=[];normal_map={};labels={k:[] for k in ['lattice','epoch','phase1']}
 def vi(p):
  if p not in index:index[p]=len(verts)+1;verts.append(p)
  return index[p]
 for row in sorted(rows,key=lambda r:tuple(int(r[k]) for k in ('q','r','z','side'))):
  q,r,z,k=(int(row[k]) for k in ('q','r','z','side'));p=q,r,z
  c=(q-r+z)%3;a=0 if p in old else 1 if p in mid else 2
  assert tuple(int(row[k]) for k in ('lattice','epoch','phase1'))==(c,a,(c+1)%3)
  x,y=2*q+r,3*r
  top=[(x+dx,y+dy,2*z+1) for dx,dy in corners];bottom=[(x+dx,y+dy,2*z-1) for dx,dy in corners]
  if k==6:vs=top
  elif k==7:vs=bottom[::-1]
  else:i=(k-1)%6;vs=[bottom[i],bottom[k],top[k],top[i]]
  ids=[vi(p) for p in vs]
  for i in range(1,len(ids)-1):
   faces.append((ids[0],ids[i],ids[i+1]));normal_ids.append(k)
   for key in labels:labels[key].append(int(row[key]))
 source=(root/'inputs'/f'{name}.obj').read_text().splitlines()

 v=[l for l in source if l.startswith('v ')];f=[l for l in source if l.startswith('f ')]
 wantv=[f'v {x*.5:.8f} {z*.225:.8f} {-y*math.sqrt(3)/6:.8f}' for x,y,z in verts]
 wantf=[f'f {a} {b} {c}' for a,b,c in faces]
 assert v==wantv and f==wantf,(name,'source mesh and face IDs do not match')
 # Shared explicit flat normals for original and all color variants.
 xyz=[(x*.5,z*.225,-y*math.sqrt(3)/6) for x,y,z in verts]
 for (a,b,c),k in zip(faces,normal_ids):
  A,B,C=(xyz[i-1] for i in (a,b,c));u=tuple(y-x for x,y in zip(A,B));w=tuple(y-x for x,y in zip(A,C))
  n=(u[1]*w[2]-u[2]*w[1],u[2]*w[0]-u[0]*w[2],u[0]*w[1]-u[1]*w[0]);length=math.sqrt(sum(x*x for x in n));n=tuple(x/length for x in n)
  if k in normal_map:assert sum(x*y for x,y in zip(n,normal_map[k]))>1-1e-10
  else:normal_map[k]=n
 assert len(normal_map)==8
 normals=[f'vn {x:.8f} {y:.8f} {z:.8f}' for x,y,z in [normal_map[k] for k in range(8)]]
 newf=[f'f {a}//{k+1} {b}//{k+1} {c}//{k+1}' for (a,b,c),k in zip(faces,normal_ids)]
 geom='\n'.join(v+sorted(f))+'\n';digest=hashlib.sha256(geom.encode()).hexdigest()
 def verify_geometry(path):
  l=path.read_text().splitlines();vs=[t for t in l if t.startswith('v ')]
  fs=['f '+' '.join(token.split('/')[0] for token in t.split()[1:]) for t in l if t.startswith('f ')]
  assert hashlib.sha256(('\n'.join(vs+sorted(fs))+'\n').encode()).hexdigest()==digest
 base=root/'game/models'/f'{name}-base.obj'
 base.write_text(f'o {name}-base\n'+'\n'.join(v+normals+newf)+'\n');verify_geometry(base)
 for kind,ls in labels.items():
  dest=root/'game/models'/f'{name}-{kind}.obj'
  with dest.open('w') as out:
   out.write(f'# SCSG/CSG colors; identical vertex list and oriented triangle multiset\nmtllib {"epoch" if kind=="epoch" else "lattice"}.mtl\no {name}-{kind}\n'+'\n'.join(v+normals)+'\n')
   for c in range(3):
    out.write(f'usemtl C{c}\n')
    out.write(''.join(face+'\n' for face,lab in zip(newf,ls) if lab==c))
  verify_geometry(dest)
  assert set(ls)=={0,1,2}
  print(f'PASS {name}-{kind}: {len(verts)} vertices and {len(faces)} triangles unchanged; labels {tuple(ls.count(i) for i in range(3))}; SHA256 geometry {digest}')
print('PASS 6 colored models, verified color assignment and geometry preserved')
