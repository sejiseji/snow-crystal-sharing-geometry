"""CSG declared one-factor width cost for the planar fern, not runtime memory."""
from pathlib import Path
import math
P=Path(__file__).parent/'inputs/fern-final.occ'
pts=[tuple(map(int,x.split(','))) for x in P.read_text().splitlines()]
assert {z for q,r,z in pts}=={0}
def hull(pts):
    pts=sorted(set(pts))
    def cross(a,b,c):return (b[0]-a[0])*(c[1]-a[1])-(b[1]-a[1])*(c[0]-a[0])
    lo=[];hi=[]
    for p in pts:
        while len(lo)>1 and cross(*lo[-2:],p)<=0:lo.pop()
        lo.append(p)
    for p in pts[::-1]:
        while len(hi)>1 and cross(*hi[-2:],p)<=0:hi.pop()
        hi.append(p)
    return lo[:-1]+hi[:-1]
def width(points):
    h=hull([(2*q+r,r) for q,r,z in points])
    return sum(math.hypot((a[0]-b[0])/2,(a[1]-b[1])*math.sqrt(3)/2) for a,b in zip(h,h[1:]+h[:1]))/2
w=width(pts);rot=[(-r,q+r,z) for q,r,z in pts]
assert math.isclose(w,width(rot),rel_tol=1e-12)
print(f'PASS planar fern: cells/support={len(pts)}, normalized mean width W={w:.9f} lattice-distance units, declared shared phase factor G=W*log2(3)={w*math.log2(3):.9f} distance-bit; rotation invariant')
print('Fixed phase is not a varying factor. Independent per-cell color choices define a different state space.')
