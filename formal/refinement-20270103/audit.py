"""Exhaustive eligible partition enumeration on bounded actual axial-grid fixtures.
Only partitions refining the complete seed labels are enumerated.
No performance/physical claim. Python implementation independent of Rust.
"""
import collections,itertools,json,pathlib,random
def grid(r,z):
    pts=[(q,s,k) for k in range(-z,z+1) for q in range(-r,r+1) for s in range(-r,r+1) if max(abs(q),abs(s),abs(q+s))<=r]
    idx={p:i for i,p in enumerate(pts)}
    offsets=[(1,0,0),(0,1,0),(-1,1,0),(-1,0,0),(0,-1,0),(1,-1,0),(0,0,1),(0,0,-1)]
    ns=[tuple(idx.get((q+d,s+e,k+f),-1) for d,e,f in offsets) for q,s,k in pts]
    return pts,ns
def labels(keys):
    ids={};return tuple(ids.setdefault(k,len(ids)) for k in keys)
def sig(f,ns):
    a=tuple(-1 if j<0 else f[j] for j in ns);return tuple(sorted(a[:6])),tuple(sorted(a[6:]))
def counts(f,ns):
    a=[None if j<0 else f[j] for j in ns]
    # Independently count each typed class, including missing slots.
    return collections.Counter(a[:6]),collections.Counter(a[6:])
def stable(f,ns):
    for i in range(len(f)):
        for j in range(i):
            if f[i]==f[j] and counts(f,ns[i])!=counts(f,ns[j]):return False
    return True
def refines(new,old):
    seen={}
    return all(seen.setdefault(j,k)==k for j,k in zip(new,old))
def refine(seed,ns):
    f=labels(seed);stages=[f]
    while True:
        g=labels((f[i],sig(f,n)) for i,n in enumerate(ns))
        assert refines(g,f)
        if len(set(g))==len(set(f)):
            assert g==f and stable(f,ns)
            return stages
        stages.append(g);f=g
        assert len(stages)-1<=len(f)-len(set(stages[0]))
def rgs(n):
    if n==0:yield ();return
    def go(a):
        if len(a)==n:yield tuple(a);return
        for j in range(max(a)+2):yield from go(a+[j])
    yield from go([0])
def eligible(seed):
    groups={}
    for i,k in enumerate(seed):groups.setdefault(k,[]).append(i)
    for parts in itertools.product(*(list(rgs(len(g))) for g in groups.values())):
        f=[None]*len(seed)
        for (s,g),p in zip(groups.items(),parts):
            for i,j in zip(g,p):f[i]=(s,j)
        yield labels(f)
def audit(seed,ns):
    stages=refine(seed,ns);final=stages[-1];n=0;stable_n=0;projections=0
    for f in eligible(seed):
        n+=1;assert refines(f,labels(seed))
        if stable(f,ns):
            stable_n+=1
            for coarse in stages:
                assert refines(f,coarse)
                # Independently check projected class multiplicity, not just refinement relation.
                pi=dict(zip(f,coarse))
                for i in range(len(f)):
                    for j in range(i):
                        if f[i]==f[j]:
                            for a,b in zip(counts(f,ns[i]),counts(f,ns[j])):
                                m=lambda x:collections.Counter({k:sum(n for key,n in x.items() if (None if key is None else pi[key])==k) for k in {None if key is None else pi[key] for key in x}})
                                assert m(a)==m(b);projections+=1
            assert refines(f,final)
    assert stable_n>0
    return dict(candidates=n,stable=stable_n,projections=projections,rounds=len(stages)-1,seed_classes=len(set(seed)),final_classes=len(set(final)))
def main():
    rng=random.Random(20270103);result=[]
    # Exhaust all seed partitions of actual seven-cell radius-one layer.
    pts,ns=grid(1,0)
    for seed in rgs(len(pts)):
        result.append((0,'all_seed_partitions',audit(seed,ns)))
    # Actual 3D grid, controlled seed groups of at most seven cells:
    # exhaust all compatible refinements, not all 21-cell partitions.
    for z in [1,2]:
        pts,ns=grid(1,z)
        for t in range(30):
            n=len(pts);group=7 if t%3==0 else 5 if t%3==1 else 4
            if t==0:inds=list(range(group))
            elif t==1:inds=[i for i,p in enumerate(pts) if p[2]==0][:group]
            elif t==2:inds=[i for i,p in enumerate(pts) if p[0]==0][:group]
            else:inds=rng.sample(range(n),group)
            seed=[(i,0) for i in range(n)]
            for i in inds:seed[i]=(999,0)
            result.append((z,'typed_seed',audit(seed,ns)))
            # Edit equality can split/merge seed; new certification must start from patched exact state.
            if len(inds)>1:
                seed[inds[0]]=(1001,0)
                result.append((z,'edited_split',audit(seed,ns)))
                seed[inds[0]]=seed[inds[1]]
                result.append((z,'edited_restore',audit(seed,ns)))
    for z in [1,2]:
        pts,ns=grid(1,z)
        for kind in ['horizontal','vertical']:
            seed=[min(p, (p[1],p[0],p[2]) if kind=='horizontal' else (p[0],p[1],-p[2])) for p in pts]
            result.append((z,kind+'_mirror',audit(seed,ns)))
            # Break one mirrored class and check every stable refinement of the new seed.
            i=next(i for i,s in enumerate(seed) if seed.count(s)>1)
            seed[i]=(999,999,999)
            result.append((z,kind+'_mirror_edit',audit(seed,ns)))
    pts,ns=grid(2,1);f=tuple(0 for p in pts)
    dup_pair=next((i,j) for i in range(len(f)) for j in range(i) if tuple(map(set,sig(f,ns[i])))==tuple(map(set,sig(f,ns[j]))) and counts(f,ns[i])!=counts(f,ns[j]))
    # Fixed actual H/V counterexample with one labeled solid neighbor in each direction.
    # Use two interior centers on a wider grid to keep boundary counts equal.
    pts2,ns2=grid(4,2);pos2={p:i for i,p in enumerate(pts2)}
    f2=[0]*len(pts2);f2[pos2[-2,0,0]]=1;f2[pos2[2,0,1]]=1
    i,j=pos2[-1,0,0],pos2[2,0,0]
    assert sorted(sum(sig(f2,ns2[i]),()))==sorted(sum(sig(f2,ns2[j]),()))
    assert sig(f2,ns2[i])!=sig(f2,ns2[j])
    assert sum(-1==a for a in ns[dup_pair[0]])!=sum(-1==a for a in ns[dup_pair[1]])
    out={'conditions':len(result),'by_case':{},'totals':{},
         'negative':{'dropping_repeated_labels': [pts[k] for k in dup_pair],
                     'axis_blind': [pts2[i],pts2[j]],
                     'axis_blind_typed_signatures':[sig(f2,ns2[i]),sig(f2,ns2[j])]}}

    for z,kind,r in result:
        dest=out['by_case'].setdefault(f'z{z}_{kind}',collections.Counter());dest['conditions']+=1
        for k,v in r.items():dest[k]+=v
    for k in ['candidates','stable','projections','rounds']:
        out['totals'][k]=sum(r[k] for _,_,r in result)
    out['totals']['max_strict_rounds']=max(r['rounds'] for _,_,r in result)
    print(json.dumps(out,indent=2,sort_keys=True))
if __name__=='__main__':main()
