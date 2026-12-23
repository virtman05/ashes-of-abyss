"""Small original architecture textures; no external source or image files."""
from pathlib import Path
import numpy as np
from PIL import Image, ImageDraw, ImageFilter

out=Path(__file__).resolve().parents[1]/'assets/textures/arena'
out.mkdir(parents=True,exist_ok=True)
rng=np.random.default_rng(6326)
w,h=1024,256
def noise(n,m,w,h):
    return np.asarray(Image.fromarray(np.uint8(rng.random((m,n))*255)).resize((w,h),Image.Resampling.BICUBIC),dtype=float)/255-.5
mottling=noise(64,16,w,h)*17+noise(17,5,w,h)*12+noise(192,48,w,h)*8+rng.normal(0,1.8,(h,w))
Y,X=np.mgrid[:h,:w]
wall=np.zeros((h,w,3),float)
for y in range(4):
    row=(Y>=y*64)&(Y<(y+1)*64)
    shift=42*(y%2)
    brick=((X+shift)//85)
    bx=(X+shift)%85;by=Y%64
    edge=np.minimum.reduce([bx,84-bx,by,63-by])
    shade=np.clip(edge/4,0,1)
    for i in np.unique(brick):
        mask=row&(brick==i)
        stone=np.array([103,98,89])+rng.uniform(-13,13)
        wall[mask]=stone+mottling[mask,None]
        wall[mask]*=(.56+.44*shade[mask,None])
wall[Y%64<2]*=.65
im=Image.fromarray(np.uint8(np.clip(wall,0,255)),'RGB')
draw=ImageDraw.Draw(im)
# Sparse weather-darkened fissures, deliberately not red combat cues.
for _ in range(21):
    x=int(rng.integers(10,w-10));y=int(rng.integers(3,h-14))
    pts=[(x,y)]
    for j in range(4):
        x+=int(rng.integers(-4,5)); y+=int(rng.integers(2,5));pts.append((x,min(h-1,y)))
    draw.line(pts,fill=(57,55,50),width=1)
im.save(out/'wall-masonry.jpg',quality=90,optimize=True)
# Woven cloth grayscale, tintable by the arena's faction color.
w,h=144,208
Y,X=np.mgrid[:h,:w]
cloth=148+14*np.cos(X/10)+7*np.cos(X/4.5)+noise(15,21,w,h)*11+((Y%2)*2-1)*3
vign=np.minimum.reduce([X,w-1-X,Y,h-1-Y]);cloth-=np.maximum(0,7-vign)*3.2
cloth=Image.fromarray(np.uint8(np.clip(cloth,0,255)),'L').convert('RGB')
d=ImageDraw.Draw(cloth)
d.rounded_rectangle((8,8,w-9,h-9),radius=3,outline=(222,222,222),width=2)
d.rectangle((13,14,w-14,h-15),outline=(177,177,177),width=1)
# Original symmetrical crescent/blade heraldry, visible when tinted.
cx=72;cy=96
d.polygon([(cx,36),(cx+31,cy),(cx,156),(cx-31,cy)],outline=(231,231,231),width=3)
d.ellipse((cx-22,cy-22,cx+22,cy+22),outline=(216,216,216),width=3)
d.polygon([(cx,53),(cx+5,91),(cx+2,133),(cx-2,133),(cx-5,91)],fill=(238,238,238))
d.line((cx-16,103,cx+16,103),fill=(238,238,238),width=3)
for y in (22,181):
    d.polygon([(cx,y-4),(cx+4,y),(cx,y+4),(cx-4,y)],fill=(232,232,232))
cloth=cloth.filter(ImageFilter.GaussianBlur(.25))
cloth.save(out/'banner-woven.jpg',quality=93,optimize=True)
for path in (out/'wall-masonry.jpg',out/'banner-woven.jpg'):
    print(path.name,path.stat().st_size)
