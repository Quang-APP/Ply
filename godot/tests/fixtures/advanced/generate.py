#!/usr/bin/env python3
"""Original synthetic v2 contract fixture; independent reference affine maths."""
import json, math, struct, zlib
from pathlib import Path
ROOT=Path(__file__).resolve().parent
TEX=ROOT/'textures';TEX.mkdir(exist_ok=True)
def png(name,color):
 def chunk(k,b):return struct.pack('>I',len(b))+k+b+struct.pack('>I',zlib.crc32(k+b)&0xffffffff)
 w=h=16;raw=b''.join(b'\0'+bytes(color)*w for _ in range(h));(TEX/f'{name}.png').write_bytes(b'\x89PNG\r\n\x1a\n'+chunk(b'IHDR',struct.pack('>IIBBBBB',w,h,8,6,0,0,0))+chunk(b'IDAT',zlib.compress(raw))+chunk(b'IEND',b''))
for name,col in [('red',(255,0,0,255)),('green',(0,255,0,255)),('blue',(0,0,255,255)),('yellow',(255,240,0,255))]:png(name,col)
def tr(x=0,y=0,r=0,sx=1,sy=1):return dict(x=x,y=y,rotation=r,scale_x=sx,scale_y=sy)
def bone(i,parent,rest):return dict(id=i,name=i,parent=parent,rest=rest,length=20)
root_rest=tr(110,30,.3,1.2,.8);child_rest=tr(20,5,-.4,1.1,.9);mesh_rest=tr(5,3,.2,.7,1.2)
bones=[bone('stage',None,tr()),bone('root',None,root_rest),bone('child','root',child_rest)]
def slot(i,b,a):return dict(id=i,name=i,bone=b,attachment=a,visible=True,color=[1,1,1,1])
slots=[slot('back','stage','red'),slot('front','stage','blue'),slot('cloth','child','mesh')]
def attach(i,s,tx,tt,w=64,h=64,mesh=None):return dict(id=i,name=i,slot=s,texture=f'textures/{tx}.png',width=w,height=h,transform=tt,mesh=mesh)
verts=[dict(x=0,y=0,u=0,v=0,weights=[]),dict(x=20,y=0,u=1,v=0,weights=[dict(bone='root',weight=.4,x=9,y=3),dict(bone='child',weight=.6,x=12,y=-2)]),dict(x=0,y=20,u=0,v=1,weights=[dict(bone='child',weight=1,x=0,y=15)])]
attachments=[attach('red','back','red',tr(16,16)),attach('green','back','green',tr(16,16)),attach('blue','front','blue',tr(40,40)),attach('mesh','cloth','yellow',mesh_rest,20,20,dict(vertices=verts,triangles=[0,1,2]))]
def key(t,v,interp=None,curve=None):
 k=dict(time=t,value=v)
 if interp:k['interpolation']=interp
 if curve:k['curve']=curve
 return k
curve=[.25,.1,.25,1]
track=dict(id='advanced',name='Advanced',duration=1,loop=True,
 tracks=[dict(bone='root',property='rotation',keys=[key(0,.3,'linear'),key(1,1,'linear')]),dict(bone='child',property='x',keys=[key(0,20,'linear'),key(1,30,'linear')])],
 visibility_tracks=[dict(slot='front',keys=[key(.1,True),key(.4,False),key(.6,True)])],
 color_tracks=[dict(slot='back',keys=[key(0,[1,1,1,1],'bezier',curve),key(.5,[.5,.5,1,1],'linear'),key(1,[1,1,1,1],'linear')])],
 attachment_tracks=[dict(slot='back',keys=[key(.1,'red'),key(.4,'green'),key(.9,None)])],
 draw_order_keys=[key(.2,['back','front','cloth']),key(.6,['front','back','cloth'])],
 deform_tracks=[dict(attachment='mesh',keys=[key(0,[[0,0],[0,0],[0,0]],'bezier',curve),key(.5,[[4,-3],[5,7],[-2,3]],'step'),key(1,[[8,0],[10,2],[-4,6]],'linear')])],
 events=[dict(time=0,name='begin',value=''),dict(time=.5,name='half',value='mark'),dict(time=1,name='end',value='')])
rest=dict(id='rest',name='Rest',duration=1,loop=False,tracks=[],events=[])
doc=dict(schema='ply.runtime',version=2,canvas=dict(width=240,height=160),bones=bones,slots=slots,attachments=attachments,skins=[dict(id='alternate',name='Alternate',slots={'back':'green'})],default_skin='alternate',animations=[track,rest],constraints=[])
# Independent 2x3 matrices in [a,b,c,d,tx,ty], column order like glam/Godot.
def mat(t):
 c,s=math.cos(t['rotation']),math.sin(t['rotation']);return (c*t['scale_x'],s*t['scale_x'],-s*t['scale_y'],c*t['scale_y'],t['x'],t['y'])
def mul(a,b):return (a[0]*b[0]+a[2]*b[1],a[1]*b[0]+a[3]*b[1],a[0]*b[2]+a[2]*b[3],a[1]*b[2]+a[3]*b[3],a[0]*b[4]+a[2]*b[5]+a[4],a[1]*b[4]+a[3]*b[5]+a[5])
def basis(a,v):return (a[0]*v[0]+a[2]*v[1],a[1]*v[0]+a[3]*v[1])
def point(a,v):x,y=basis(a,v);return x+a[4],y+a[5]
def inv(a):
 d=a[0]*a[3]-a[1]*a[2];m=(a[3]/d,-a[1]/d,-a[2]/d,a[0]/d,0,0);x,y=basis(m,(-a[4],-a[5]));return m[:4]+(x,y)
def blend(a,b,u):return [x+(y-x)*u for x,y in zip(a,b)]
def bezier(u,curve):
 if u<=0:return 0
 if u>=1:return 1
 x1,y1,x2,y2=curve;lo=0;hi=1
 for _ in range(16):
  m=(lo+hi)/2;q=1-m;x=3*q*q*m*x1+3*q*m*m*x2+m*m*m
  if x<u:lo=m
  else:hi=m
 m=(lo+hi)/2;q=1-m;return 3*q*q*m*y1+3*q*m*m*y2+m*m*m
def sample(keys,t,interp=False):
 if t<=keys[0]['time']:return keys[0]['value']
 if t>=keys[-1]['time']:return keys[-1]['value']
 i=max(i for i,k in enumerate(keys) if k['time']<=t);a,b=keys[i:i+2]
 if not interp or a.get('interpolation')=='step':return a['value']
 u=(t-a['time'])/(b['time']-a['time']);u=bezier(u,a['curve']) if a.get('interpolation')=='bezier' else u
 if isinstance(a['value'][0],list):return [blend(x,y,u) for x,y in zip(a['value'],b['value'])]
 return blend(a['value'],b['value'],u)
rr=mat(root_rest);cr=mul(rr,mat(child_rest));mr=mul(cr,mat(mesh_rest));rest_world={'root':rr,'child':cr};expected=[]
# Bind each influence to the same undeformed mesh vertex at rest, so the shape
# is a well-conditioned triangle and the screen-space coverage is testable.
for v in verts:
 for w in v['weights']:
  w['x'],w['y']=point(inv(rest_world[w['bone']]),point(mr,(v['x'],v['y'])))
(ROOT/'rig.plyanim').write_text(json.dumps(doc,indent=2)+'\n')
for t in [0,.1,.25,.4,.5,.6,.75,.9,1]:
 rt=root_rest|{'rotation':.3+.7*t};ct=child_rest|{'x':20+10*t};rw=mat(rt);cw=mul(rw,mat(ct));mw=mul(cw,mat(mesh_rest));world={'root':rw,'child':cw};offsets=sample(track['deform_tracks'][0]['keys'],t,True);mesh=[]
 for v,o in zip(verts,offsets):
  if not v['weights']:mesh.append(point(mw,(v['x']+o[0],v['y']+o[1])));continue
  total=[0.,0.]
  for w in v['weights']:
   d=basis(mul(inv(rest_world[w['bone']]),mr),o);p=point(world[w['bone']],(w['x']+d[0],w['y']+d[1]));total=[a+b*w['weight'] for a,b in zip(total,p)]
  mesh.append(total)
 expected.append(dict(time=t,world={'root':rw,'child':cw},mesh=mesh,color=sample(track['color_tracks'][0]['keys'],t,True),visible=sample(track['visibility_tracks'][0]['keys'],t),attachment=sample(track['attachment_tracks'][0]['keys'],t),order=sample(track['draw_order_keys'],t)))
(ROOT/'expected.json').write_text(json.dumps(expected,indent=2)+'\n')
