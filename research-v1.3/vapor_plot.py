"""Plot exact vapor residuals (shared-field minus priority-merged isolated state), z=0."""
from pathlib import Path
import csv,math
root=Path(__file__).parent
for name,t in [('far',240),('close',300)]:
 rows=[r for r in csv.DictReader((root/'results'/f'{name}-delta-{t:04}.tsv').open(),delimiter='\t') if int(r['z'])==0]
 vals=[int(r['vapor_delta']) for r in rows];maxabs=max(map(abs,vals)) or 1
 # 1000x800 axial grid, color by signed residual. Actual ice shown in cyan.
 w,h=1200,950;scale=13.3;out=[f'<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}"><rect width="100%" height="100%" fill="#141e2d"/>']
 for r,val in zip(rows,vals):
  q,x=int(r['q']),int(r['r']);cx=600+scale*(q+x/2);cy=475+scale*math.sqrt(3)/2*x
  if r['actual_solid']=='1':rgb=(153,222,246)
  elif val==0:rgb=(28,39,54)
  else:
   ratio=abs(val)/maxabs;tar=(243,167,66) if val>0 else (71,123,226);base=(38,47,65);wgt=.16+.84*math.sqrt(ratio)
   rgb=tuple(round(a+(b-a)*wgt) for a,b in zip(base,tar))
  pts=' '.join(f'{cx+scale*.555*math.cos(math.radians(30+60*i)):.3f},{cy+scale*.555*math.sin(math.radians(30+60*i)):.3f}' for i in range(6))
  out.append(f'<polygon points="{pts}" fill="rgb({rgb[0]},{rgb[1]},{rgb[2]})"/>')
 out.append('</svg>')
 (root/'results'/f'{name}-vapor-residual.svg').write_text(''.join(out))
 print(f'PASS {name}: nonzero z0 vapor residual={sum(v!=0 for v in vals)}, extrema={min(vals)/256:.5f}..{max(vals)/256:.5f} finite vapor units, palette maxabs={maxabs/256:.5f}')
