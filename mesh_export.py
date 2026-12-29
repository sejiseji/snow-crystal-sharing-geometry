"""Stable Rust boundary-face IDs -> exact welded prism exterior; independent QA.
No smoothing, topology repair, collision proxy or artificial fill.
"""
import csv, math, json
from pathlib import Path
from collections import Counter
root=Path(__file__).resolve().parent
corners=[(1,1),(0,2),(-1,1),(-1,-1),(0,-2),(1,-1)]
directions=[(1,0,0),(0,1,0),(-1,1,0),(-1,0,0),(0,-1,0),(1,-1,0),(0,0,1),(0,0,-1)]
bounds={"thin":(34,5),"needle":(12,35),"low":(38,4),"high":(38,4),"history":(23,20),"reverse":(23,20),"local":(23,5),"closed":(10,4),"open":(10,4),"drain":(10,4),"oracle":(7,4)}
bounds.update({f"fern-{c}":(40,3) for c in "abcdef"})
def topology(faces, n):
    invalid=sum(len(set(tri))!=3 or not all(1<=i<=n for i in tri) for tri in faces)
    if invalid:return {"edge":0,"orientation":0,"vertex":0,"degenerate":invalid}
    edges=Counter(tuple(sorted((a,b))) for tri in faces for a,b in zip(tri,tri[1:]+tri[:1]))
    oriented=Counter((a,b) for tri in faces for a,b in zip(tri,tri[1:]+tri[:1]))
    links={i:{} for i in range(1,n+1)}
    for tri in faces:
        for i in range(3):
            a,b,c=tri[i],tri[(i+1)%3],tri[(i+2)%3]
            links[a].setdefault(b,[]).append(c);links[a].setdefault(c,[]).append(b)
    bad_vertices=0
    for adj in links.values():
        if not adj or any(len(ns)!=2 for ns in adj.values()):bad_vertices+=1;continue
        stack=[next(iter(adj))];visited=set(stack)
        while stack:
            for k in adj[stack.pop()]:
                if k not in visited:visited.add(k);stack.append(k)
        if len(visited)!=len(adj):bad_vertices+=1
    return {"edge":sum(v!=2 for v in edges.values()),"orientation":sum(oriented[(a,b)]!=oriented[(b,a)] for a,b in edges),"vertex":bad_vertices,"degenerate":invalid}
def fixtures():
    def tet(a,b,c,d):return [(a,c,b),(a,b,d),(a,d,c),(b,c,d)]
    f=tet(1,2,3,4)
    assert topology(f,4)==dict(edge=0,orientation=0,vertex=0,degenerate=0)
    point_weld=topology(f+tet(1,5,6,7),7)
    assert point_weld==dict(edge=0,orientation=0,vertex=1,degenerate=0),point_weld
    assert topology(f+[f[0]],4)["edge"]>0
    assert topology([f[0][::-1]]+f[1:],4)["orientation"]>0
    assert topology([(1,1,2)],2)["degenerate"]==1
    print("PASS topology fixtures: tetrahedron accepted; point-weld (edges=0 violations, vertex=1), doubled face, reversed face and degenerate triangle rejected")
def export(name):
    rows=list(csv.DictReader((root/'results'/f'{name}.csv').open()))
    occupied={(int(r['q']),int(r['r']),int(r['z'])) for r in rows if r['solid']=='1'}
    assert occupied
    R,L=bounds[name.rsplit('-',1)[0]]
    touched=any(max(abs(q),abs(r),abs(q+r))>=R or abs(z)>=L for q,r,z in occupied)
    expected={(q,r,z,k) for q,r,z in occupied for k,(a,b,c) in enumerate(directions) if (q+a,r+b,z+c) not in occupied}
    ids=[tuple(map(int,l.split(','))) for l in (root/'results'/f'{name}.faces').read_text().splitlines()]
    assert len(ids)==len(set(ids)) and set(ids)==expected,(name,"Rust surface differs from full independent face enumeration")
    verts=[];indices={};faces=[]
    def vi(v):
        if v not in indices:indices[v]=len(verts)+1;verts.append(v)
        return indices[v]
    def face(vs):
        assert len(set(vs))==len(vs)
        ids=[vi(v) for v in vs]
        faces.extend((ids[0],ids[i],ids[i+1]) for i in range(1,len(ids)-1))
    for q,r,z,k in sorted(ids):
        x,y=2*q+r,3*r
        top=[(x+dx,y+dy,2*z+1) for dx,dy in corners];bottom=[(x+dx,y+dy,2*z-1) for dx,dy in corners]
        if k==6:face(top)
        elif k==7:face(bottom[::-1])
        else:
            i=(k-1)%6;j=k
            face([bottom[i],bottom[j],top[j],top[i]])
    # Verify one face-connected component.
    stack=[next(iter(occupied))];seen=set(stack)
    while stack:
        q,r,z=stack.pop()
        for a,b,c in directions:
            n=q+a,r+b,z+c
            if n in occupied and n not in seen:seen.add(n);stack.append(n)
    conn=seen==occupied
    xyz=[(x*.5,z*.225,-y*math.sqrt(3)/6) for x,y,z in verts]
    topo=topology(faces,len(verts));volume=0.;zero_area=0
    def cross(A,B):return (A[1]*B[2]-A[2]*B[1],A[2]*B[0]-A[0]*B[2],A[0]*B[1]-A[1]*B[0])
    for a,b,c in faces:
        A,B,C=(xyz[i-1] for i in (a,b,c))
        N=cross(tuple(y-x for x,y in zip(A,B)),tuple(y-x for x,y in zip(A,C)))
        if sum(x*x for x in N)<1e-18:zero_area+=1
        volume+=sum(x*y for x,y in zip(A,cross(B,C)))/6
    want=len(occupied)*math.sqrt(3)/2*.45
    volume_ok=math.isclose(volume,want,rel_tol=1e-10)
    reject=bool(sum(topo.values()) or touched or not conn or not volume_ok or zero_area)
    path=(root/'results'/f'rejected-{name}.obj') if reject else root/'game'/'models'/f'{name}.obj'
    stale=(root/'game'/'models'/f'{name}.obj') if reject else root/'results'/f'rejected-{name}.obj'
    if stale.exists():stale.unlink()
    with path.open('w') as f:
        f.write(f'# SCSG v1.0: {len(occupied)} exact hexagonal prism cells; no repair\no {name}\n')
        for x,y,z in xyz:f.write(f'v {x:.8f} {y:.8f} {z:.8f}\n')
        for a,b,c in faces:f.write(f'f {a} {b} {c}\n')
    print(f'{"REJECT_GAME" if reject else "PASS"} {name}: cells={len(occupied)} exposed_faces={len(ids)} triangles={len(faces)} topology={topo} boundary={touched} connected={conn} volume_ok={volume_ok} zero_area={zero_area}')
    return {"name":name,"solid":len(occupied),"triangles":len(faces),"exposed_faces":len(ids),"topology":topo,"touches_boundary":touched,"connected":conn,"volume_ok":volume_ok,"zero_area":zero_area,"accepted":not reject}
if __name__=="__main__":
    fixtures()
    result=[export(p.stem) for p in sorted((root/'results').glob('*.csv')) if p.stem.rsplit('-',1)[0] in bounds]
    (root/'results'/'mesh-report.json').write_text(json.dumps(result,indent=2))
    (root/'game'/'mesh-report.json').write_text(json.dumps([r for r in result if r["accepted"]],indent=2))
