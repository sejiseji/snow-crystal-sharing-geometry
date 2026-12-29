"""Independent exact mesh/label/LOD validator from exported occupied cells."""
import json
from collections import Counter,deque
from pathlib import Path
D=((1,0,0),(0,1,0),(-1,1,0),(-1,0,0),(0,-1,0),(1,-1,0),(0,0,1),(0,0,-1))
C=((1,1),(0,2),(-1,1),(-1,-1),(0,-2),(1,-1))
def ns(p):return {tuple(x+y for x,y in zip(p,d)) for d in D}
def canon(t):return min(t,t[1:]+t[:1],t[2:]+t[:2])
def determinant(a,b,c):return a[0]*(b[1]*c[2]-b[2]*c[1])+a[1]*(b[2]*c[0]-b[0]*c[2])+a[2]*(b[0]*c[1]-b[1]*c[0])
def verify(m):
 occ={tuple(p) for p in m['occupancy']};assert len(occ)==m['cells']==len(m['occupancy'])
 vertices=[tuple(p) for p in m['vertices']];assert len(set(vertices))==len(vertices)
 expected=Counter()
 for q,r,z in occ:
  upper=[(2*q+r+a,3*r+b,2*z+1) for a,b in C];lower=[(2*q+r+a,3*r+b,2*z-1) for a,b in C]
  for k,d in enumerate(D):
   if (q+d[0],r+d[1],z+d[2]) in occ:continue
   if k==6:face=upper
   elif k==7:face=lower[::-1]
   else:i=(k-1)%6;face=[lower[i],lower[k],upper[k],upper[i]]
   for j in range(1,len(face)-1):expected[canon((face[0],face[j],face[j+1])),(q-r+z)%3]+=1
 got=Counter();edges=Counter();volume=0
 for a,b,c,k in m['triangles']:
  u,v,w=vertices[a],vertices[b],vertices[c];got[canon((u,v,w)),k]+=1;volume+=determinant(u,v,w)
  for x,y in ((a,b),(b,c),(c,a)):edges[x,y]+=1
 assert got==expected
 assert all(n==1 and edges[b,a]==1 for (a,b),n in edges.items())
 assert volume==72*len(occ)
 return occ,len(m['triangles'])
def components(x):
 x=set(x);n=0
 while x:
  n+=1;q=[x.pop()]
  while q:
   for i in ns(q.pop())&x:x.remove(i);q.append(i)
 return n
count=triangles=0
for name in ('single','multi','layered'):
 data=json.loads(Path(f'results/{name}.json').read_text());assert data['version']==2 and data['preset']==name
 assert data['rejected_ticks']==([190] if name=='layered' else [])
 for f in data['frames']:
  x,n=verify(f['full']);y,m=verify(f['coarse']);assert y<=x and components(x)==components(y)
  dist={p:0 for p in y};q=deque(y)
  while q:
   p=q.popleft()
   for j in ns(p)&x:
    if j not in dist:dist[j]=dist[p]+1;q.append(j)
  assert set(dist)==x and max(dist.values(),default=0)==f['lod_bound']<=2
  count+=2;triangles+=n+m
  print(name, f['tick'], len(x), len(y),n,m,f['lod_bound'])
print(f'PASS {count} meshes, {triangles} oriented colored triangles, independent occupied-solid LOD & volume')
