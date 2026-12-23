"""Small original material modulation textures for the eight sculpted enemies.
No external assets; each texture is deterministic with a deliberately restrained
contrast so warning colors, body silhouette and low-detail rendering survive.
"""
from pathlib import Path
import numpy as np
from PIL import Image, ImageDraw, ImageFilter

N=128
root=Path(__file__).resolve().parents[1]/"assets/textures/arena"
root.mkdir(exist_ok=True,parents=True)
rng=np.random.default_rng(20261223)
yy,xx=np.mgrid[0:N,0:N]
def noise(k):
    return np.asarray(Image.fromarray(np.uint8(rng.random((k,k))*255)).resize((N,N),Image.Resampling.BICUBIC),dtype=np.float32)/255-.5
for name in ["iron","bone","rot","cloth"]:
    low,med,high=noise(6),noise(24),noise(54)
    base=208+low*39+med*27+high*10+rng.normal(0,2,(N,N))
    if name=="iron":
        # Patches of hammered oxidation, crossed by shallow brushed scoring.
        flecks=np.maximum(0,(med-.14)*2.1)*np.maximum(0,(low+.35))
        base-=flecks*52+5*np.sin((xx+yy*.17)*.72)
    elif name=="bone":
        # Mineral porosity, fine branching cracks, not gore.
        base+=10
        base-=np.maximum(0,high-.12)*43
    elif name=="rot":
        # Twisted bark weave, dark crevices running along the growth.
        stripe=np.sin(xx*.31+low*4.8+np.sin(yy*.09)*.75)
        base-=np.maximum(0,stripe-.25)*65
        base-=np.maximum(0,med-.06)*33
    else:
        # Coarse woven fabric with a gentle irregular fold.
        base-=17
        base+=4*np.sin(xx*np.pi*.8)*np.cos(yy*np.pi*.8)+np.sin((xx+low*9)*.18)*9
    img=Image.fromarray(np.uint8(np.clip(base,80,250)),"L").convert("RGBA")
    if name in ["bone","iron","rot"]:
        layer=Image.new("RGBA",(N,N));d=ImageDraw.Draw(layer)
        for k in range(7 if name=="iron" else 4):
            x=int(rng.integers(10,118));y=int(rng.integers(2,98));pts=[(x,y)]
            for j in range(3 if name=="iron" else 6):
                x=int(np.clip(x+rng.integers(-7,8),1,N-2));y=min(N-2,y+int(rng.integers(4,11)));pts.append((x,y))
                if y==N-2:break
            d.line(pts,fill=(48,43,35,55 if name=="bone" else 36),width=1)
        img=Image.alpha_composite(img,layer.filter(ImageFilter.GaussianBlur(.35)))
    dst=root/f"enemy-{name}.jpg";img.convert("RGB").save(dst,quality=88,optimize=True)
    print(dst.name,dst.stat().st_size)
