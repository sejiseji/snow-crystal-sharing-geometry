"""Independent undirected-edge reference; compares both ledger columns every step."""
import csv
from pathlib import Path
root=Path(__file__).parent/'results'
S=256;T=220*S
points=[(x,y,z) for z in range(-4,5) for x in range(-7,8) for y in range(-7,8) if max(abs(x),abs(y),abs(x+y))<=7]
v={p:0 if p[2]==0 and max(abs(p[0]),abs(p[1]),abs(p[0]+p[1]))<=1 else 72*S for p in points}
ice={p:400*S if v[p]==0 else 0 for p in points}
edges=[];degree=dict.fromkeys(points,0)
for x,y,z in points:
    a=x,y,z
    for dx,dy,dz,axis in [(1,0,0,0),(0,1,0,0),(-1,1,0,0),(0,0,1,1)]:
        b=x+dx,y+dy,z+dz
        if b in v:edges.append((a,b,axis));degree[a]+=1;degree[b]+=1
def trunc16(x):return abs(x)//16*(1 if x>=0 else -1)
def profile(t,p):
    if 12<=t<36 and p==(7,0,0):return [0,38,9,3,3,3,3],1,115
    if 12<=t<36 and p==(3,0,0):return [0,1,1,1,1,1,1],30,None
    if t<20:return [0,1,1,1,1,1,1],18,80
    if t<40:return [0,38,9,3,3,3,3],0,0
    return [0,38,9,3,3,3,3],1,None
trace=[]
mass=sum(v.values())+sum(ice.values())
for t in range(60):
    solid={p for p in points if ice[p]>=T}
    flux=dict.fromkeys(points,0);h=flux.copy();b=h.copy()
    for x,y,k in edges:
        if x not in solid and y not in solid:
            f=trunc16(v[y]-v[x]);flux[x]+=f;flux[y]-=f
        elif (x in solid)!=(y in solid):(b if k else h)[y if x in solid else x]+=1
    supply=release=0
    for p in points:
        if p in solid:continue
        prism,basal,res=profile(t,p)
        if res is not None:
            f=trunc16(res*S-v[p])*(8-degree[p]);flux[p]+=f
            supply+=max(f,0);release+=max(-f,0)
        available=v[p]+flux[p];a=min(available,(prism[h[p]]+basal*b[p])*S)
        if ice[p]+a>=T:ice[p]+=available;v[p]=0
        else:ice[p]+=a;v[p]=available-a
    mass+=supply-release;assert mass==sum(v.values())+sum(ice.values())
    trace.append((t+1,supply,release,mass))
expected=[tuple(map(int,l.split(','))) for l in (root/'oracle-trace.txt').read_text().splitlines()]
assert trace==expected
rows=list(csv.DictReader((root/'oracle-0060.csv').open()))
assert len(rows)==len(points)
for row in rows:
    p=tuple(int(row[k]) for k in ('q','r','z'))
    assert (int(row['vapor']),int(row['ice']))==(v[p],ice[p]),p
print(f'PASS independent reference {len(points)} cells; 60 per-step supply/release/mass ledgers and all final state values exactly match.')
