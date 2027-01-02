#!/usr/bin/env python3
"""Independent typed partition relation oracle; small exhaustive directed graphs."""
from itertools import product,permutations
from random import Random
import json

def partitions(n):
    def go(blocks,i):
        if i==n:
            f=[0]*n
            for k,b in enumerate(blocks):
                for x in b:f[x]=k
            yield tuple(f);return
        for k in range(len(blocks)):
            yield from go(blocks[:k]+[blocks[k]+[i]]+blocks[k+1:],i+1)
        yield from go(blocks+[[i]],i+1)
    yield from go([],0)

def relation(f):
    return {(i,j) for i in range(len(f)) for j in range(len(f)) if f[i]==f[j]}

def match(a,b,R):
    # Explicit typed multiset bijection; missing may match only missing.
    if len(a)!=len(b):return False
    def ok(x,y):return (x is None and y is None) or (x is not None and y is not None and (x,y) in R)
    return any(all(ok(x,y) for x,y in zip(a,p)) for p in permutations(b))

def sigmatch(graph,u,v,R):
    return all(match(a,b,R) for a,b in zip(graph[u],graph[v]))

def stable(graph,R):
    return all(sigmatch(graph,u,v,R) for u,v in R)

def splits(graph,seed):
    R=relation(seed);history=[R]
    while True:
        nxt={(u,v) for u,v in R if sigmatch(graph,u,v,R)}
        # Check equivalence relation by explicit seed/transitivity.
        assert all((i,i) in nxt for i in range(len(seed)))
        assert all((v,u) in nxt for u,v in nxt)
        assert all((u,w) in nxt for u,v in nxt for vv,w in nxt if vv==v)
        if nxt==R:return history
        assert nxt<R
        c=lambda E:sum(not any((i,j) in E for j in range(i)) for i in range(len(seed)))
        assert c(nxt)>c(R)
        history.append(nxt);R=nxt
        assert len(history)-1<=len(seed)-len(set(seed))

C=dict(graphs=0,conditions=0,candidate_partitions=0,stable_refinements=0,projected_pair_types=0,
       strict_rounds=0,max_strict_rounds=0,seed_edits=0,order_permutations=0)
def audit(graph,seed,parts):
    C['conditions']+=1
    history=splits(graph,seed)
    C['strict_rounds']+=len(history)-1;C['max_strict_rounds']=max(C['max_strict_rounds'],len(history)-1)
    sr=relation(seed)
    for f,S in parts:
        if not S<=sr:continue
        C['candidate_partitions']+=1
        if not stable(graph,S):continue
        C['stable_refinements']+=1
        # For every certified fine relation, every stage is coarser.
        for R in history:
            assert S<=R
            # A matching bijection fine -> coarse remains matching even if
            # different fine labels merge under projection.
            for u,v in S:
                if u==v:continue
                for a,b in zip(graph[u],graph[v]):
                    assert match(a,b,S) and match(a,b,R)
                    C['projected_pair_types']+=1
    assert stable(graph,history[-1])
    return history[-1]

for n,H,V in [(2,2,1),(3,1,1)]:
    ps=[(p,relation(p)) for p in partitions(n)]
    for xs in product([None,*range(n)],repeat=n*(H+V)):
        graph=[(xs[i*(H+V):i*(H+V)+H],xs[i*(H+V)+H:(i+1)*(H+V)]) for i in range(n)]
        C['graphs']+=1
        for seed,_ in ps:audit(graph,seed,ps)
R=Random(301202711)
for n in range(4,7):
    ps=[(p,relation(p)) for p in partitions(n)]
    for k in range(30):
        # Include variable typed lengths and repeated/missing slots.
        graph=[tuple(tuple(R.choice([None,*range(n)]) for _ in range(R.randrange(4))) for k in range(2)) for i in range(n)]
        C['graphs']+=1
        seed=tuple(R.randrange(max(1,n//2)) for i in range(n))
        a=audit(graph,seed,ps)
        order=[tuple(tuple(R.sample(list(t),len(t))) for t in g) for g in graph]
        assert splits(order,seed)[-1]==a;C['order_permutations']+=1
        edit=list(seed);i=R.randrange(n);edit[i]=n+1
        audit(graph,tuple(edit),ps);C['seed_edits']+=1
        edit[i]=seed[i];assert audit(graph,tuple(edit),ps)==a;C['seed_edits']+=1
# Negative controls: flatten axis types can merge incompatible pair,
# deduplicating slots erases multiplicity, omitted Some/None confusion.
S=relation((0,0,1))
assert not sigmatch([((2,), (None,)),((None,), (2,)),((),())],0,1,S)
assert match((2,None),(None,2),S)
assert not match((2,2,None),(2,None,None),S)
assert set((2,2,None))==set((2,None,None))
assert not match((None,),(0,),S)
# Dropping fixed missing slots entirely can be safe if slot arity known and
# complete remaining lengths recover misses, but substituting a real class
# for None is unsound. A shorter arity graph demonstrates absence matters.
assert not match((None,),(None,None),S)
# Different seed state equality, same graph (isolated vertices) => cannot
# blindly use prior class map after edit; fresh seed may restore sharing.
g=[((None,),()),((None,),())]
assert splits(g,(0,0))[-1]==relation((0,0))
assert splits(g,(0,1))[-1]==relation((0,1))
# Numeric labels may be renumbered while partition equal; no label equality requisite.
assert relation((0,0,1))==relation((7,7,3))
print(json.dumps(dict(status='PASS',counts=C,negatives={'axis':True,'multiplicity':True,'none_some':True,'missing_arity':True,'seed_recertification':True,'label_renumbering':True}),indent=2))
