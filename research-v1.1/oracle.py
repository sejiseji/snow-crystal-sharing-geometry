"""Undirected-edge independent oracle; 4 branches, every state and gross ledger."""
import csv
from pathlib import Path
R,L,S=4,2,256;T=220*S
points=[(x,y,z) for z in range(-L,L+1) for x in range(-R,R+1) for y in range(-R,R+1) if max(abs(x),abs(y),abs(x+y))<=R]
edges=[];degree=dict.fromkeys(points,0)
for x,y,z in points:
    a=x,y,z
    for dx,dy,dz,axis in [(1,0,0,0),(0,1,0,0),(-1,1,0,0),(0,0,1,1)]:
        b=x+dx,y+dy,z+dz
        if b in degree:edges.append((a,b,axis));degree[a]+=1;degree[b]+=1
v0={p:0 if p[2]==0 and max(abs(p[0]),abs(p[1]),abs(p[0]+p[1]))<=1 else 52*S for p in points};ice0={p:400*S if v0[p]==0 else 0 for p in points}
vs=[v0.copy() for _ in range(4)];ics=[ice0.copy() for _ in range(4)];ledger=[[0,0] for _ in range(4)];mass0=sum(v0.values())+sum(ice0.values())
star=[0,38,9,3,3,3,3];column=[0,1,1,1,1,1,1];block=[0,15,15,15,15,15,15]
def profile(t,i,p):
    if t<10:return [0,38,1,0,0,0,0],0,52
    if i==0:return star,1,70
    if i==1:return column,38,45
    if i==2:
        if 12<=t<30 and p==(4,0,0):return star,1,120
        if 12<=t<30 and p==(2,0,0):return column,15,None
        return star,0,None
    return block,15,0
def trunc16(n):return abs(n)//16*(1 if n>=0 else -1)
root=Path(__file__).parent/'results'
states=iter(csv.DictReader((root/'oracle-states.csv').open()))
ledgers=iter(csv.DictReader((root/'oracle-ledger.csv').open()))
for t in range(40):
 for i in range(4):
    v=vs[i];ice=ics[i];solid={p for p in points if ice[p]>=T}
    flux=dict.fromkeys(points,0);h=flux.copy();b=h.copy()
    for x,y,k in edges:
        if x not in solid and y not in solid:
            f=trunc16(v[y]-v[x]);flux[x]+=f;flux[y]-=f
        elif (x in solid)!=(y in solid):(b if k else h)[y if x in solid else x]+=1
    for p in points:
        if p in solid:continue
        prism,basal,res=profile(t,i,p)
        if res is not None:
            f=trunc16(res*S-v[p])*(8-degree[p]);flux[p]+=f;ledger[i][0]+=max(f,0);ledger[i][1]+=max(-f,0)
        available=v[p]+flux[p];a=min(available,(prism[h[p]]+basal*b[p])*S)
        if ice[p]+a>=T:ice[p]+=available;v[p]=0
        else:ice[p]+=a;v[p]=available-a
    assert mass0+ledger[i][0]-ledger[i][1]==sum(v.values())+sum(ice.values())
    for p in points:
        r=next(states);assert tuple(int(r[k]) for k in ('time','path','q','r','z','vapor','ice'))==(t+1,i,*p,v[p],ice[p]),(t,i,p)
    row=next(ledgers);assert tuple(int(row[k]) for k in ('time','path','supplied','released'))==(t+1,i,*ledger[i])
assert next(states,None) is None and next(ledgers,None) is None
print(f'PASS independent Python {len(points)} cells × 4 histories × 40 times = {len(points)*160} cell records, 160 path gross ledgers')
