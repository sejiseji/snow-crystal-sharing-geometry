"""Independent undirected-edge verification of two isolated and one interacting world."""
import csv
from pathlib import Path
R=7;L=2;S=256;T=220*S;V=55*S
points=[(x,y,z) for z in range(-L,L+1) for x in range(-R,R+1) for y in range(-R,R+1) if max(abs(x),abs(y),abs(x+y))<=R]
edges=[];degree=dict.fromkeys(points,0)
for x,y,z in points:
 a=x,y,z
 for dx,dy,dz,axis in [(1,0,0,0),(0,1,0,0),(-1,1,0,0),(0,0,1,1)]:
  b=x+dx,y+dy,z+dz
  if b in degree:edges.append((a,b,axis));degree[a]+=1;degree[b]+=1
centers=[[-3],[3],[-3,3]]
vs=[];ices=[];masses=[]
for cs in centers:
 v={};ice={}
 for q,r,z in points:
  solid=z==0 and any(max(abs(q-a),abs(r),abs(q-a+r))<=1 for a in cs)
  v[q,r,z]=0 if solid else V;ice[q,r,z]=400*S if solid else 0
 vs.append(v);ices.append(ice);masses.append(sum(v.values())+sum(ice.values()))
def trunc16(n):return abs(n)//16*(1 if n>=0 else -1)
root=Path(__file__).parent/'results'
rows=iter(csv.DictReader((root/'oracle-states.csv').open()))
trace=iter(csv.DictReader((root/'oracle-ledger.csv').open()))
for t in range(1,61):
 for i in range(3):
  v=vs[i];ice=ices[i];solid={p for p in points if ice[p]>=T}
  flux=dict.fromkeys(points,0);h=flux.copy();b=h.copy()
  for a,c,k in edges:
   if a not in solid and c not in solid:
    f=trunc16(v[c]-v[a]);flux[a]+=f;flux[c]-=f
   elif (a in solid)!=(c in solid):(b if k else h)[c if a in solid else a]+=1
  supplied=released=0
  for p in points:
   if p in solid:continue
   f=trunc16(V-v[p])*(8-degree[p]);flux[p]+=f;supplied+=max(f,0);released+=max(-f,0)
   available=v[p]+flux[p];move=min(available,([0,38,1,0,0,0,0][h[p]]+b[p])*S)
   if ice[p]+move>=T:ice[p]+=available;v[p]=0
   else:ice[p]+=move;v[p]=available-move
  masses[i]+=supplied-released;assert masses[i]==sum(v.values())+sum(ice.values())
  row=next(trace);assert tuple(int(row[k]) for k in ('time','world','supplied','released','mass'))==(t,i,supplied,released,masses[i])
  for p in points:
   row=next(rows);assert tuple(int(row[k]) for k in ('time','world','q','r','z','vapor','ice'))==(t,i,*p,v[p],ice[p]),(t,i,p)
assert next(rows,None) is None and next(trace,None) is None
print(f'PASS independent Python {len(points)} cells × 3 worlds × 60 steps={len(points)*180} records; 180 per-step gross ledgers')
