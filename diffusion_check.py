"""Separate 1-D diffusion-kernel convergence check, not an ice morphology validation."""
import math
T=1/64
for scale in (256,65536,2**32):
    prev=None
    for n in (16,32,64,128):
        # periodic domain length 1, diffusivity 1, dt=dx^2/16.
        # No attachment. Retain the same antisymmetric integer flux rule.
        u=[round(scale*(100+20*math.cos(2*math.pi*i/n))) for i in range(n)]
        total=sum(u)
        for _ in range(n*n//4):
            f=[(abs(u[(i+1)%n]-u[i])//16)*(1 if u[(i+1)%n]>=u[i] else -1) for i in range(n)]
            u=[u[i]+f[i]-f[i-1] for i in range(n)]
            assert sum(u)==total
        err=math.sqrt(sum((u[i]/scale-(100+20*math.exp(-4*math.pi**2*T)*math.cos(2*math.pi*i/n)))**2 for i in range(n))/n)
        print(f"scale={scale} n={n} rms={err:.9g} ratio={prev/err if prev is not None else float('nan'):.4f}")
        prev=err
