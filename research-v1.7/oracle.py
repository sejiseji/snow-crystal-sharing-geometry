"""Independent undirected-edge mass exchange; compare every cell and gross ledger."""
import csv
from pathlib import Path
D=((1,0,0),(0,1,0),(-1,1,0),(-1,0,0),(0,-1,0),(1,-1,0),(0,0,1),(0,0,-1))
S=256;T=220*S;C=512*S
P=[(q,r,z) for z in range(-2,3) for q in range(-8,9) for r in range(-8,9) if max(abs(q),abs(r),abs(q+r))<=8]
def trunc(x):return (abs(x)//16)*(1 if x>=0 else -1)
def add(p,d):return tuple(a+b for a,b in zip(p,d))
edges=[(p,add(p,d)) for p in P for d in D if add(p,d) in P and p<add(p,d)]
boundary=[p for p in P for d in D if add(p,d) not in P]
state={p:[0,400*S] if p[2]==0 and max(abs(p[0]),abs(p[1]),abs(p[0]+p[1]))<=1 else [53*S,0] for p in P}
initial=sum(sum(x) for x in state.values());net=0;count=0
with (Path(__file__).parent/'results/oracle.csv').open() as file:
 rows=iter(csv.DictReader(file))
 for t in range(64):
  if t==8:state[(6,0,0)][0]=min(C,state[(6,0,0)][0]+1)
  if t==16:
   for j,p in enumerate(P):
    if state[p][1]<T:state[p][0]=(j%512)*S
  if t==40:state={p:[0,400*S] if p[2]==0 and max(abs(p[0]),abs(p[1]),abs(p[0]+p[1]))<=1 else [53*S,0] for p in P}
  if t in (8,16,40):initial=sum(sum(x) for x in state.values());net=0
  thaw=t%12>=10;res=(0 if thaw else 53)*S
  sol={p for p in P if state[p][1]>=T};out={p:x.copy() for p,x in state.items()}
  for p,q in edges:
   if p not in sol and q not in sol:
    f=trunc(state[q][0]-state[p][0]);out[p][0]+=f;out[q][0]-=f
   elif thaw and ((p in sol)!=(q in sol)):
    a,b=(p,q) if p in sol else (q,p)
    f=min(S//8,state[a][1]//16,(C-state[b][0])//16)
    out[a][1]-=f;out[b][0]+=f
  inc=dec=0
  for p in boundary:
   if p in sol:continue
   f=trunc(res-state[p][0]);out[p][0]+=f;inc+=max(f,0);dec+=max(-f,0)
  for p in P:
   if p in sol:continue
   v,i=out[p]
   if thaw:
    a=min(S//8,i,C-v);out[p]=[v+a,i-a]
   else:
    h=sum(add(p,d) in sol for d in D[:6])
    rates=[0,38,1,0,0,0,0]
    a=min(v,rates[h]*S);out[p]=[0,i+v] if i+a>=T else [v-a,i+a]
  state=out;net+=inc-dec
  assert sum(sum(x) for x in state.values())==initial+net
  for p in P:
   row=next(rows)
   assert [int(row[k]) for k in ('t','q','r','z','vapor','ice','supplied','released')]==[t+1,*p,*state[p],inc,dec],(t,p,row,state[p])
   count+=1
 assert next(rows,None) is None
print(f'PASS {count} cell states and 64 gross boundary ledgers')
