"""Generate a small original stone-slab atlas, no source images or external assets.

The game uses the atlas on one batched low-detail mesh. Each variant includes
a narrow edge vignette, irregular mineral mottling and a few subtle fissures.
The contrast is deliberately low so red/green combat telegraphs stay readable.
"""
from pathlib import Path
import numpy as np
from PIL import Image, ImageDraw, ImageFilter

N=128
rng=np.random.default_rng(62301)
atlas=Image.new("RGB",(4*N,4*N))
def noise(size):
    a=Image.fromarray(np.uint8(rng.random((size,size))*255))
    return np.asarray(a.resize((N,N),Image.Resampling.BICUBIC),dtype=np.float32)/255-.5
for idx in range(16):
    low,med,high=noise(5),noise(13),noise(41)
    yy,xx=np.mgrid[0:N,0:N]
    edge=np.clip(np.minimum.reduce([xx,yy,N-1-xx,N-1-yy])/9,0,1)
    mottled=20*low+12*med+5*high+rng.normal(0,1.8,(N,N))
    base=np.array([103,103,92],np.float32)+rng.uniform(-8,8,3)
    rgb=base[None,None,:]+mottled[:,:,None]-(1-edge)[:,:,None]*8
    moss=np.maximum(0,(low+0.12*med-.17)*1.6)*np.clip(1-edge+.25,0,1)
    rgb=rgb*(1-moss[:,:,None]*.17)+moss[:,:,None]*np.array([13,15,4])
    img=Image.fromarray(np.uint8(np.clip(rgb,0,255)),"RGB")
    if idx%3!=0:
        crack=Image.new("RGBA",(N,N));draw=ImageDraw.Draw(crack)
        x=int(rng.integers(10,110));y=int(rng.integers(5,30))
        points=[(x,y)]
        for _ in range(int(rng.integers(4,9))):
            x=int(np.clip(x+rng.integers(-14,15),3,N-4));y+=int(rng.integers(8,15))
            points.append((x,min(N-3,y)))
            if y>=N-3:break
        draw.line(points,fill=(38,39,33,66),width=1)
        if len(points)>3:
            x,y=points[2];draw.line([(x,y),(max(1,x-10),min(N-2,y+7)),(max(1,x-19),min(N-2,y+16))],fill=(51,52,43,47),width=1)
        img=Image.alpha_composite(img.convert("RGBA"),crack.filter(ImageFilter.GaussianBlur(.35))).convert("RGB")
    atlas.paste(img,((idx%4)*N,(idx//4)*N))
dest=Path(__file__).resolve().parents[1]/"assets/textures/arena/stone-slabs.jpg"
# Optional path when run as a standalone generator outside the repository.
import sys
if len(sys.argv)>1:dest=Path(sys.argv[1])
dest.parent.mkdir(parents=True,exist_ok=True)
atlas.save(dest,quality=91,subsampling=0,optimize=True)
print(dest,atlas.size,dest.stat().st_size)
