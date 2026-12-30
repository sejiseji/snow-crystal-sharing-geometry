"""Independent documentation-only checks; no rerun of the underlying simulations."""
from pathlib import Path
import struct,zlib,re
P=Path(__file__).resolve().parent;ROOT=P.parent.parent
for p in sorted(P.glob('*.png')):
 data=p.read_bytes()
 assert data[:8]==b'\x89PNG\r\n\x1a\n'
 pos=8;chunks=0
 while pos<len(data):
  n,kind=struct.unpack('>I4s',data[pos:pos+8]);chunk=data[pos+8:pos+8+n]
  assert len(chunk)==n and struct.unpack('>I',data[pos+8+n:pos+12+n])[0]==zlib.crc32(kind+chunk)&0xffffffff
  if kind==b'IHDR': assert struct.unpack('>II',chunk[:8])==(1800,1240)
  pos+=12+n;chunks+=1
  if kind==b'IEND':assert pos==len(data);break
 assert chunks>=3
 print(p.name, 'PNG CRC/dimensions verified')
assert len(list(P.glob('*.png')))==10
refs=0
for p in (ROOT/'README.md',ROOT/'README.ja.md',P/'README.md'):
 s=p.read_text()
 if p.parent==ROOT:
  s=s[s.index('\n## '):]
  s=s[:s.index('\n## ',1)]
 for m in re.finditer(r'\]\(([^)]+)\)',s):
  d=m.group(1).split('#')[0]
  if d.startswith(('http://','https://')) or not d:continue
  assert (p.parent/d).exists(),(p,d)
  refs+=1
print(refs,'relative links verified')
# Independent simple checks of the two explicit formulas shown in guides.
def R(q,r,z):return -r,q+r,z
def c(q,r,z):return (q-r+z)%3
n=0
N=[(1,0,0),(0,1,0),(-1,1,0),(-1,0,0),(0,-1,0),(1,-1,0),(0,0,1),(0,0,-1)]
for q in range(-8,9):
 for r in range(-8,9):
  for z in range(-3,4):
   pt=q,r,z;rt=pt
   for _ in range(6):rt=R(*rt)
   assert rt==pt and c(*R(*pt))==(2*z-c(*pt))%3
   for dq,dr,dz in N:assert c(q+dq,r+dr,z+dz)!=c(*pt)
   n+=1
print(n,'rotation/color sanity cases passed')
