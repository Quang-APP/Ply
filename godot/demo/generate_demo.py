"""Original sprite and rig fixture; no third-party art or runtimes."""
from PIL import Image, ImageDraw
from pathlib import Path
import json, math
here=Path(__file__).parent/'assets'
tex=here/'textures'
tex.mkdir(parents=True,exist_ok=True)
S=3
INK='#172A3B'; METAL='#C7E4E3'; CYAN='#5ECFC6'; DEEP='#307C8C'; AMBER='#F1BC69'; PALE='#E8F0DF'
def art(name,w,h,paint):
    im=Image.new('RGBA',(w*S,h*S))
    d=ImageDraw.Draw(im)
    class D:
        def rr(self,box,r,fill,outline=None,width=1):
            d.rounded_rectangle(tuple(round(x*S) for x in box),radius=round(r*S),fill=fill,outline=outline,width=round(width*S))
        def ellipse(self,box,fill,outline=None,width=1):
            d.ellipse(tuple(round(x*S) for x in box),fill=fill,outline=outline,width=round(width*S))
        def line(self,pts,fill,width=1):
            d.line([(round(x*S),round(y*S)) for x,y in pts],fill=fill,width=round(width*S),joint='curve')
        def polygon(self,pts,fill):
            d.polygon([(round(x*S),round(y*S)) for x,y in pts],fill=fill)
    paint(D())
    im.resize((w,h),Image.Resampling.LANCZOS).save(tex/(name+'.png'),optimize=True)
def torso(d,accent):
    d.rr((4,3,116,121),32,INK,PALE,2)
    d.rr((9,7,111,113),28,DEEP)
    d.polygon([(20,21),(100,21),(92,91),(27,91)],accent)
    d.rr((35,33,85,76),9,INK)
    d.rr((43,42,77,67),5,METAL)
    d.line([(51,55),(58,55),(63,48),(69,55)],DEEP,2)
    d.rr((19,98,101,117),8,INK)
    d.rr((45,98,75,117),6,AMBER)
    d.line([(32,25),(87,25)],PALE,2)
def head(d,accent):
    d.line([(96,15),(106,2)],METAL,4)
    d.ellipse((102,0,112,10),AMBER,INK,1)
    d.rr((4,14,146,116),44,INK,PALE,2)
    d.rr((10,19,140,109),39,accent)
    d.rr((19,31,131,93),23,INK)
    d.rr((24,36,126,88),19,'#214B5C')
    d.line([(37,44),(99,44),(114,50)],'#73B7C0',2)
    d.rr((43,54,54,71),5,PALE)
    d.rr((95,54,106,71),5,PALE)
    d.line([(65,75),(75,78),(85,75)],CYAN,2)
    d.rr((22,52,30,72),3,AMBER)
    d.rr((120,52,128,72),3,AMBER)
def limb(d,w,h,accent,lower=False):
    d.rr((2,2,w-2,h-2),h/2-2,INK,PALE,1.5)
    d.rr((6,6,w-6,h-6),h/2-6,accent)
    d.ellipse((4,4,h-4,h-4),METAL,INK,1)
    d.ellipse((h/2-4,h/2-4,h/2+4,h/2+4),DEEP)
    d.line([(h+3,h*.32),(w-9,h*.32)],PALE,1.5)
    if lower:
        d.rr((w-15,5,w-4,h-5),5,AMBER)
def boot(d):
    d.rr((2,4,62,29),11,INK,PALE,1.5)
    d.rr((8,7,52,23),8,DEEP)
    d.rr((42,7,62,25),7,AMBER)
    d.line([(6,29),(57,29)],METAL,2)
def scarf(d):
    d.rr((0,1,119,31),5,AMBER,INK,2)
    d.line([(4,8),(112,8)],PALE,2)
    d.line([(9,25),(112,25)],'#D39752',3)
    d.polygon([(104,1),(119,1),(113,15),(119,31),(104,31)],'#D39752')
for color,name in [(CYAN,'teal'),('#B09BEE','violet')]:
    art('torso_'+name,120,124,lambda d,c=color:torso(d,c))
    art('helmet_'+name,150,120,lambda d,c=color:head(d,c))
art('arm_upper',82,32,lambda d:limb(d,82,32,CYAN))
art('arm_lower',75,32,lambda d:limb(d,75,32,METAL,True))
art('leg_upper',91,38,lambda d:limb(d,91,38,DEEP))
art('leg_lower',82,36,lambda d:limb(d,82,36,METAL,True))
art('boot',64,32,boot)
art('scarf',120,32,scarf)
def tr(x=0,y=0,r=0,sx=1,sy=1):return dict(x=x,y=y,rotation=r,scale_x=sx,scale_y=sy)
bones=[]
def bone(id,parent,x,y,r=0,length=0):
    bones.append(dict(id=id,name=id.replace('_',' ').title(),parent=parent,rest=tr(x,y,r),length=length))
bone('root',None,0,0)
bone('torso','root',0,-51,0,85)
bone('head','torso',0,-72)
bone('leg_l','root',-27,31,1.82,68);bone('shin_l','leg_l',68,0,-.19,60);bone('foot_l','shin_l',60,0,-1.48)
bone('leg_r','root',27,31,1.33,68);bone('shin_r','leg_r',68,0,.19,60);bone('foot_r','shin_r',60,0,-1.48)
bone('arm_l','torso',-47,-27,1.94,60);bone('forearm_l','arm_l',60,0,-.30,52)
bone('arm_r','torso',47,-27,.60,60);bone('forearm_r','arm_r',60,0,.50,52)
bone('hand_target','root',133,-20)
bone('scarf_a','torso',-48,-50,2.95,54);bone('scarf_b','scarf_a',54,0,.15,62)
slots=[];attachments=[]
def slot(id,bone_id,tex_name,w,h,x,y,r=0):
    a=id+'_base'
    slots.append(dict(id=id,name=id,bone=bone_id,attachment=a,visible=True,color=[1,1,1,1]))
    attachments.append(dict(id=a,name=a,slot=id,texture='textures/'+tex_name+'.png',width=w,height=h,transform=tr(x,y,r),mesh=None))
def alt(id,tex_name,w,h,x,y,r=0):
    a=id+'_violet';attachments.append(dict(id=a,name=a,slot=id,texture='textures/'+tex_name+'.png',width=w,height=h,transform=tr(x,y,r),mesh=None));return a
slot('left_heel','foot_l','boot',64,32,-18,-13)
slot('right_heel','foot_r','boot',64,32,-15,-13)
slot('left_shin','shin_l','leg_lower',82,36,-11,-18)
slot('right_shin','shin_r','leg_lower',82,36,-11,-18)
slot('left_leg','leg_l','leg_upper',91,38,-13,-19)
slot('right_leg','leg_r','leg_upper',91,38,-13,-19)
slot('left_arm','arm_l','arm_upper',82,32,-10,-16)
slot('left_forearm','forearm_l','arm_lower',75,32,-10,-16)
slot('scarf','scarf_a','scarf',120,32,0,-16)
# Weighted ribbon with unambiguous rest positions in each of two local bone frames.
vertices=[];indices=[]
for j in range(7):
    x=j*20
    for y in (-16,16):
        mix=max(0,min(1,(x-34)/40))
        vertices.append(dict(x=x,y=y+16,u=x/120,v=(y+16)/32,weights=[dict(bone='scarf_a',weight=1-mix,x=x,y=y),dict(bone='scarf_b',weight=mix,x=x-54,y=y)]))
for j in range(6):
    k=j*2;indices.extend([k,k+1,k+2,k+1,k+3,k+2])
attachments[-1]['mesh']=dict(vertices=vertices,triangles=indices)
slot('body','torso','torso_teal',120,124,-60,-55)
slot('helmet','head','helmet_teal',150,120,-75,-77)
slot('right_arm','arm_r','arm_upper',82,32,-10,-16)
slot('right_forearm','forearm_r','arm_lower',75,32,-10,-16)
violet=dict(body=alt('body','torso_violet',120,124,-60,-55),helmet=alt('helmet','helmet_violet',150,120,-75,-77))
def track(b,p,vals,kind='bezier'):
    return dict(bone=b,property=p,keys=[dict(time=t,value=v,interpolation=kind,curve=[.42,0,.58,1]) for t,v in vals])
def anim(id,name,dur,loop,tracks,events=[]):
    return dict(id=id,name=name,duration=dur,loop=loop,tracks=tracks,events=events)
idle=anim('idle','Idle',2,True,[
    track('torso','y',[(0,-51),(1,-55),(2,-51)]),
    track('head','rotation',[(0,-.045),(1,.045),(2,-.045)]),
    track('arm_l','rotation',[(0,1.94),(1,2.04),(2,1.94)]),
    track('scarf_a','rotation',[(0,2.95),(1,3.07),(2,2.95)]),
    track('scarf_b','rotation',[(0,.10),(.5,.24),(1,-.10),(1.5,.10),(2,.10)]),
    track('hand_target','y',[(0,-20),(1,-27),(2,-20)])
])
wave=anim('wave','Wave',1.8,True,[
    track('hand_target','x',[(0,133),(.35,104),(.70,130),(1.05,104),(1.4,130),(1.8,133)]),
    track('hand_target','y',[(0,-20),(.35,-145),(.70,-125),(1.05,-145),(1.4,-125),(1.8,-20)]),
    track('head','rotation',[(0,-.045),(.6,.14),(1.2,.10),(1.8,-.045)]),
    track('torso','rotation',[(0,0),(.6,.06),(1.8,0)]),
    track('scarf_b','rotation',[(0,.1),(.6,.28),(1.2,-.2),(1.8,.1)])
], [dict(time=.35,name='wave_peak',value='hello'),dict(time=1.05,name='wave_peak',value='hello')])
walk=anim('walk','Walk',1,True,[
    track('leg_l','rotation',[(0,1.3),(.5,2.1),(1,1.3)]),track('leg_r','rotation',[(0,2.1),(.5,1.3),(1,2.1)]),
    track('shin_l','rotation',[(0,.15),(.25,-.5),(.5,.25),(1,.15)]),track('shin_r','rotation',[(0,.25),(.5,.15),(.75,-.5),(1,.25)]),
    track('root','y',[(0,0),(.25,-8),(.5,0),(.75,-8),(1,0)]),
    track('arm_l','rotation',[(0,2.3),(.5,1.3),(1,2.3)]),track('hand_target','x',[(0,125),(.5,85),(1,125)]),
    track('scarf_b','rotation',[(0,.1),(.5,.32),(1,.1)])
], [dict(time=0,name='footstep',value='left'),dict(time=.5,name='footstep',value='right')])
rig=dict(schema='ply.runtime',version=1,canvas=dict(width=960,height=600),bones=bones,slots=slots,attachments=attachments,skins=[dict(id='teal',name='Teal',slots={}),dict(id='violet',name='Violet',slots=violet)],default_skin='teal',animations=[idle,wave,walk],constraints=[dict(id='right_arm_ik',name='Right arm IK',upper='arm_r',lower='forearm_r',target='hand_target',mix=1,bend=-1)])
(here/'courier.plyanim').write_text(json.dumps(rig,indent=2)+'\n')
