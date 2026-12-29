"""Color by set difference, no geometry mutation: two independently computed worlds."""
import csv,json,math,hashlib
from pathlib import Path
root=Path(__file__).parent;g=root/'game'/'models'
corners=[(1,1),(0,2),(-1,1),(-1,-1),(0,-2),(1,-1)]
def read(n):return {(int(r['q']),int(r['r']),int(r['z'])) for r in csv.DictReader((root/'results'/f'{n}.csv').open()) if r['solid']=='1'}
(g/'comparison.mtl').write_text('newmtl common\nKd 0.47 0.79 0.94\nillum 2\nnewmtl lost\nKd 1.0 0.62 0.20\nillum 2\nnewmtl gained\nKd 0.85 0.37 0.72\nillum 2\n')
pairs=[]
for which,ts in [('far',[120,240]),('medium',[180,360]),('close',[150,300]),('closed',[120,240])]:
 for t in ts:
  a,i=(f'{which}-{mode}-{t:04}' for mode in ('actual','independent'))
  aa,ii=read(a),read(i)
  d={"case":which,"time":t,"actual":len(aa),"independent":len(ii),"common":len(aa&ii),"lost":len(ii-aa),"gained":len(aa-ii)}
  for name,occ,other,exclusive in [(a,aa,ii,'gained'),(i,ii,aa,'lost')]:
   # Current game's source OBJ already passed full exact geometry/topological checks.
   # Rebuild vertex + face maps independently in sorted surface-ID order to check correspondence.
   path=g/f'{name}.obj';assert path.exists(),name
   src=path.read_text().splitlines();vs=[l for l in src if l.startswith('v ')];fs=[l for l in src if l.startswith('f ')]
   ids=[tuple(map(int,l.split(','))) for l in (root/'results'/f'{name}.faces').read_text().splitlines()]
   coords=[];idx={};tris=[];ns=[];labels=[]
   def vi(p):
    if p not in idx:idx[p]=len(coords)+1;coords.append(p)
    return idx[p]
   for q,r,z,k in sorted(ids):
    p=q,r,z;assert p in occ
    x,y=2*q+r,3*r;top=[(x+dx,y+dy,2*z+1) for dx,dy in corners];bottom=[(x+dx,y+dy,2*z-1) for dx,dy in corners]
    if k==6:poly=top
    elif k==7:poly=bottom[::-1]
    else:j=(k-1)%6;poly=[bottom[j],bottom[k],top[k],top[j]]
    vi_list=[vi(x) for x in poly]
    for n in range(1,len(vi_list)-1):tris.append((vi_list[0],vi_list[n],vi_list[n+1]));ns.append(k);labels.append('common' if p in other else exclusive)
   assert vs==[f'v {x*.5:.8f} {z*.225:.8f} {-y*math.sqrt(3)/6:.8f}' for x,y,z in coords]
   assert fs==[f'f {a} {b} {c}' for a,b,c in tris]
   xyz=[(x*.5,z*.225,-y*math.sqrt(3)/6) for x,y,z in coords];normals={}
   for (aa0,b,c),k in zip(tris,ns):
    A,B,C=(xyz[n-1] for n in (aa0,b,c));u=tuple(y-x for x,y in zip(A,B));v=tuple(y-x for x,y in zip(A,C));n=(u[1]*v[2]-u[2]*v[1],u[2]*v[0]-u[0]*v[2],u[0]*v[1]-u[1]*v[0]);m=math.sqrt(sum(x*x for x in n));n=tuple(x/m for x in n)
    if k in normals:assert sum(x*y for x,y in zip(n,normals[k]))>1-1e-10
    else:normals[k]=n
   nf=[f'f {a}//{k+1} {b}//{k+1} {c}//{k+1}' for (a,b,c),k in zip(tris,ns)]
   with (g/f'{name}-compare.obj').open('w') as out:
    out.write(f'mtllib comparison.mtl\no {name}-compare\n'+'\n'.join(vs)+'\n')
    for k in range(8):out.write('vn '+' '.join(f'{v:.8f}' for v in normals[k])+'\n')
    for lab in ('common','lost','gained'):
     if lab in labels:out.write(f'usemtl {lab}\n'+''.join(f+'\n' for f,m in zip(nf,labels) if m==lab))
   colored=(g/f'{name}-compare.obj').read_text().splitlines()
   v2=[l for l in colored if l.startswith('v ')];f2=['f '+' '.join(x.split('/')[0] for x in l.split()[1:]) for l in colored if l.startswith('f ')]
   assert v2==vs and sorted(f2)==sorted(fs)
  print('PASS comparison',d)
  pairs.append(d)
(root/'results'/'comparison.json').write_text(json.dumps(pairs,indent=2));(root/'game'/'comparison.json').write_text(json.dumps(pairs,indent=2))
