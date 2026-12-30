#!/usr/bin/env python3
"""Measure actual native toolbar screenshots, not simulated geometry.
Only Python standard library and ImageMagick (already used by CI) required.
Args: screenshot scale expected logical center-y expected physical w h.
"""
import collections
import math
import subprocess
import sys

file,scale,cy,width,height=sys.argv[1:]
scale=float(scale);cy=float(cy)*scale;width=int(width);height=int(height)
actual=subprocess.check_output(['identify','-format','%w %h',file],text=True).strip()
assert actual==f'{width} {height}',(file,actual,width,height)
# Previous width/hit targets are deliberately preserved: x positions remain
# the same at each logical size; x scale independently verifies real DPI.
centers=[20.5,50.5,83.5,116.5,146.5]
def lum(rgb):
    c=[v/255 for v in rgb]
    c=[v/12.92 if v<=.04045 else ((v+.055)/1.055)**2.4 for v in c]
    return sum(k*v for k,v in zip((.2126,.7152,.0722),c))
def contrast(a,b):
    x,y=sorted((lum(a),lum(b)))
    return (y+.05)/(x+.05)
measure=[]
for name,x in zip(['First','Previous','Play/Pause','Next','Last'],centers):
    radius=int(math.ceil(10*scale));side=2*radius
    left=round(x*scale)-radius;top=round(cy)-radius
    raw=subprocess.check_output(['convert',file,'-crop',f'{side}x{side}+{left}+{top}','+repage','-depth','8','rgb:-'])
    assert len(raw)==3*side*side,(file,name,len(raw))
    pixels=[tuple(raw[i:i+3]) for i in range(0,len(raw),3)]
    bg=collections.Counter(pixels).most_common(1)[0][0]
    # Detect ink including disabled state; exclude nearly invisible AA noise.
    points=[]
    for i,p in enumerate(pixels):
        dist=sum(abs(v-b) for v,b in zip(p,bg))/3
        if dist>12:
            points.append((i%side,i//side,dist))
    assert len(points)>=4,(file,name,bg,len(points))
    total=sum(w for _,_,w in points)
    center=top+sum(y*w for _,y,w in points)/total
    glyph_height=max(y for _,y,_ in points)-min(y for _,y,_ in points)+1
    assert 11*scale-1.5 <= glyph_height <= 15*scale+1.5,(file,name,glyph_height,scale)
    assert abs(center-cy)<=1.25*scale,(file,name,center,cy)
    # A compact Animate screenshot must actually enable playback (not simply
    # differ because of a pointer position or titlebar repaint).
    readable=sum(contrast(p,bg)>=3 for p in pixels)
    if name=='Play/Pause':
        disabled=('setup' in file or 'disabled-hover' in file)
        assert (readable==0 if disabled else readable>=4),(file,name,readable,disabled)
    measure.append((name,center,glyph_height))
y=[v[1] for v in measure];h=[v[2] for v in measure]
assert max(y)-min(y)<=max(1.,0.9*scale),(file,'baseline',measure)
assert max(h)-min(h)<=math.ceil(2*scale),(file,'height',measure)
print(f'{file} @{scale:g}×: baseline spread={max(y)-min(y):.3f}px, height spread={max(h)-min(h)}px, centers/heights={measure}')
