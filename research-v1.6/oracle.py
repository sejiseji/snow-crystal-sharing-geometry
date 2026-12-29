"""Independent graph round and connected-component/distance certificates."""
from collections import deque
import csv
from pathlib import Path
D=[(1,0,0),(0,1,0),(-1,1,0),(-1,0,0),(0,-1,0),(1,-1,0),(0,0,1),(0,0,-1)]
def ns(p):return {tuple(a+b for a,b in zip(p,d)) for d in D}
def comps(occ):
 pending=set(occ);n=0
 while pending:
  n+=1;todo=[pending.pop()]
  while todo:
   for q in ns(todo.pop())&pending:pending.remove(q);todo.append(q)
 return n
for name in ['fern','multi']:
 orig={tuple(map(int,l.split(','))) for l in Path(f'fixtures/{name}.csv').read_text().splitlines()}
 for k in (0,1,2,4,8):
  x=set(orig);removed=[]
  for _ in range(k):
   leaves={p for p in x if len(ns(p)&x)==1}
   drop={p for p in leaves if not (ns(p)&x)<=leaves}
   if not drop:break
   x-=drop;removed.append(drop)
  rows=csv.DictReader(Path(f'results/{name}-{k:04}.csv').open())
  got={tuple(int(r[a]) for a in ('q','r','z')) for r in rows if r['solid']=='1'}
  assert got==x
  distances={p:0 for p in got};todo=deque(got)
  while todo:
   p=todo.popleft()
   for q in ns(p)&orig:
    if q not in distances:distances[q]=distances[p]+1;todo.append(q)
  assert set(distances)==orig and max(distances.values())<=k and comps(orig)==comps(got)
  for r in reversed(removed):x|=r
  assert x==orig
  print(f'PASS {name} k={k} original={len(orig)} retained={len(got)} max_graph_distance={max(distances.values())} components={comps(got)}')
