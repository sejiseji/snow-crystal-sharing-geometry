#!/usr/bin/env python3
"""Independent Python integer direct solver and subgroup/ledger audit for Rust trace.

No candidate orbit mapping or transition implementation is imported. Input phase
and initial/edit states are explicit fixture data, not inferred from outputs.
"""
from collections import Counter
import json, sys, hashlib
from pathlib import Path
SCALE=256
TH=220*SCALE
MAXV=512*SCALE
D=((1,0,0),(0,1,0),(-1,1,0),(-1,0,0),(0,-1,0),(1,-1,0),(0,0,1),(0,0,-1))
ORDER={"C6":6,"C3":3,"C2":2,"C1":1}
def rot(p): q,r,z=p;return -r,q+r,z
def orbit(p,mode):
    out=set()
    for _ in range(ORDER[mode]):
        out.add(p)
        for _ in range(6//ORDER[mode]):p=rot(p)
    return out
def valid(c):return 0<=c[0]<=MAXV and 0<=c[1]<=TH+MAXV and (c[1]<TH or c[0]==0)
def trunc(n,d=16):return n//d if n>=0 else -((-n)//d)
def transfer(ice,vapor,rate):return min(rate,ice//16,(MAXV-vapor)//16)
def solve(s,points,neighbors,phase):
    # Independent gather on frozen input; horizontal/vertical contributions
    # aggregate before the one attachment rule. Gross reservoir ledgers separate.
    answer=[]; supplied=released=0
    for p,ns,c in zip(points,neighbors,s):
        v,i=c; ns=[None if n is None else s[n] for n in ns]; solid=i>=TH
        if phase[0]=="G":
            if solid:answer.append(c);continue
            rates=phase[1:8];basal,rho=phase[8:10]
            h=sum(n is not None and n[1]>=TH for n in ns[:6])
            k=sum(n is not None and n[1]>=TH for n in ns[6:])
            flux=0
            for n in ns:
                if n is None:
                    f=0 if rho==-1 else trunc(rho-v);flux+=f
                    supplied+=max(0,f);released+=max(0,-f)
                elif n[1]<TH:flux+=trunc(n[0]-v)
            u=v+flux;a=min(u,rates[h]+basal*k)
            c=(0,i+u) if i+a>=TH else (u-a,i+a)
        else:
            rate,rho=phase[1:3]
            if solid:
                loss=sum(transfer(i,n[0],rate) for n in ns if n is not None and n[1]<TH)
                c=(0,i-loss)
            else:
                u=v
                for n in ns:
                    if n is None:
                        f=0 if rho==-1 else trunc(rho-v);u+=f;supplied+=max(0,f);released+=max(0,-f)
                    elif n[1]>=TH:u+=transfer(n[1],v,rate)
                    else:u+=trunc(n[0]-v)
                a=min(rate,i,MAXV-u);c=(u+a,i-a)
        assert valid(c), (p,c,phase)
        answer.append(c)
    assert sum(sum(c) for c in answer)==sum(sum(c) for c in s)+supplied-released
    return answer,supplied,released
def verify(path):
    with path.open() as f:
        total=0; cases=[]; state_values=0; ledger_values=0; mode_counter=Counter(); refinement_counter=Counter();signature_checks=0;orbit_size_checks=0
        while line:=f.readline():
            tok=line.split(); assert tok[0]=='CASE'
            _,name,r,l,declared=tok;r=int(r);l=int(l)
            points=[(q,s,z) for z in range(-l,l+1) for q in range(-r,r+1) for s in range(-r,r+1) if max(abs(q),abs(s),abs(q+s))<=r]
            index={p:i for i,p in enumerate(points)}; neighbors=[[index.get(tuple(a+b for a,b in zip(p,d))) for d in D] for p in points]
            orbit_ix={m:[tuple(index[x] for x in sorted(orbit(p,m))) for p in points] for m in ORDER}
            repr_count={m:len(set(orbit_ix[m]))for m in ORDER}
            # Independently check exact orbit sizes and grouped-neighbor signatures.
            # The None sentinel is distinct from every real representative.
            for m in ORDER:
                keys=[min(o) for o in orbit_ix[m]]
                signatures=[(tuple(sorted(-1 if j is None else keys[j] for j in ns[:6])),
                             tuple(sorted(-1 if j is None else keys[j] for j in ns[6:]))) for ns in neighbors]
                for i,p in enumerate(points):
                    assert len(orbit_ix[m][i])==(1 if p[0]==p[1]==0 else ORDER[m]);orbit_size_checks+=1
                    assert signatures[i]==signatures[keys[i]];signature_checks+=1
            def inv(x,m):return all(all(x[j]==x[i] for j in o) for i,o in enumerate(orbit_ix[m]))
            def strongest(x):return next(m for m in ORDER if inv(x,m))
            x=[]
            for p in points:
                k=f.readline().split();assert k[0]=='I' and tuple(map(int,k[1:4]))==p
                c=tuple(map(int,k[4:6]));assert valid(c);x.append(c)
            assert strongest(x)==declared
            mode=declared;frames=0;proof_checks=0
            while True:
                k=f.readline().split();assert k
                if k[0]=='END':break
                if k[0]=='E':
                    t,n,before,after,delta,inspected,written=k[1:];n=int(n);assert before==mode
                    old_mass=sum(sum(c) for c in x);seen=set()
                    for _ in range(n):
                        q=f.readline().split();assert q[0]=='D';i=int(q[1]);c=tuple(map(int,q[2:]))
                        assert i not in seen and 0<=i<len(x) and valid(c);seen.add(i);x[i]=c
                    assert sum(sum(c) for c in x)-old_mass==int(delta)
                    expected=next(m for m in ORDER if ORDER[before]%ORDER[m]==0 and inv(x,m))
                    assert expected==after,(name,t,before,after,expected)
                    assert int(written)==(repr_count[after] if after!=before else len({orbit_ix[before][i] for i in seen}))
                    mode=after;refinement_counter[f'{before}->{after}']+=1;proof_checks+=1
                    continue
                if k[0]=='R':
                    _,t,before,after=k;assert before==mode and after==strongest(x);mode=after
                    refinement_counter[f'{before}->{after} (recertify)']+=1;proof_checks+=1
                    continue
                assert k[0]=='P'; t=int(k[1]);assert t==frames;phase=(k[2],*map(int,k[3:]))
                y,sup,rel=solve(x,points,neighbors,phase)
                a=f.readline().split();assert a[0]=='S';_,ts,reported,ev,fs,fr,mass,acs=a
                assert int(ts)==t and reported==mode and inv(y,mode)
                assert int(ev)==repr_count[mode];assert int(fs)==sup and int(fr)==rel and int(mass)==sum(sum(c) for c in y)
                for c in y:
                    b=f.readline().split();assert b[0]=='X' and tuple(map(int,b[1:]))==c,(name,t,c,b)
                frames+=1;total+=1;state_values+=2*len(y);ledger_values+=2;mode_counter[mode]+=1;x=y
            assert frames==64
            cases.append(dict(name=name,cells=len(points),frames=frames,repr_count=repr_count,edit_and_recertify_checks=proof_checks))
    data=dict(status="PASS",cases=cases,total_frames=total,state_values=state_values,gross_ledger_values=ledger_values,mode_counter=mode_counter,refinements=refinement_counter,signature_checks=signature_checks,orbit_size_checks=orbit_size_checks,trace_sha256=hashlib.sha256(path.read_bytes()).hexdigest())
    print(json.dumps(data,indent=2))
if __name__=="__main__":verify(Path(sys.argv[1]))
