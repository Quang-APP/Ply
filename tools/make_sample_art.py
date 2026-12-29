"""Original geometric puppet art for Ply: a small clockwork courier.
No source images; each independent part is drawn into its own transparent PNG.
"""
from PIL import Image, ImageDraw
from pathlib import Path
import math
OUT=Path(__file__).resolve().parents[1]/'assets/sample'; OUT.mkdir(exist_ok=True)
S=3
INK='#263746'; DARK='#334a54'; TEAL='#569d94'; TEAL2='#32746f'; CREAM='#f2d9b8'; SHADE='#c4a184'; LITE='#fff0d5'; RED='#c86752'; RED2='#94463d'; GOLD='#e2ab67'; GLASS='#233e4a'; BLUE='#afd9c9'
class Art:
 def __init__(self,name,box):
  self.name=name;self.box=box; self.img=Image.new('RGBA',((box[2]-box[0])*S,(box[3]-box[1])*S)); self.d=ImageDraw.Draw(self.img)
 def p(self,p):return tuple(round((v-self.box[i%2])*S) for i,v in enumerate(p))
 def poly(self,points,fill,outline=INK,width=3):
  pts=[self.p(p) for p in points]; self.d.polygon(pts,fill=fill)
  if outline:self.d.line(pts+[pts[0]],fill=outline,width=width*S,joint='curve')
 def ellipse(self,box,fill,outline=INK,width=3):
  self.d.ellipse(self.p(box),fill=fill,outline=outline,width=width*S)
 def rr(self,box,r,fill,outline=INK,width=3):self.d.rounded_rectangle(self.p(box),radius=r*S,fill=fill,outline=outline,width=width*S)
 def line(self,pts,fill=INK,width=3):self.d.line([self.p(p) for p in pts],fill=fill,width=width*S,joint='curve')
 def circle(self,x,y,r,fill=GOLD,outline=INK,width=2):self.ellipse((x-r,y-r,x+r,y+r),fill,outline,width)
 def save(self):
  self.img.resize((self.img.width//S,self.img.height//S),Image.Resampling.LANCZOS).save(OUT/(self.name+'.png'),optimize=True)
def capsule(a,p,q,r,fill):
 d=math.hypot(q[0]-p[0],q[1]-p[1]); nx=-(q[1]-p[1])/d*r;ny=(q[0]-p[0])/d*r
 a.poly([(p[0]+nx,p[1]+ny),(q[0]+nx,q[1]+ny),(q[0]-nx,q[1]-ny),(p[0]-nx,p[1]-ny)],fill)
 a.circle(*p,r,fill,INK,3);a.circle(*q,r,fill,INK,3)
def limb(name,box,p,q,r,fill,accent):
 a=Art(name,box); capsule(a,p,q,r,fill)
 off=5
 a.line([(p[0]+off,p[1]),(q[0]+off,q[1])],accent,4)
 a.circle(*p,r*.68,DARK,INK,2);a.circle(*p,r*.25,GOLD,INK,1)
 a.circle(*q,r*.68,DARK,INK,2);a.circle(*q,r*.25,GOLD,INK,1);a.save()
# back-mounted satchel
a=Art('pack',(315,302,455,430));a.rr((321,308,449,416),18,DARK);a.rr((326,315,443,408),14,TEAL2);a.rr((334,323,437,345),9,TEAL);a.line([(329,389),(441,389)],INK,3);a.rr((370,384,398,405),4,GOLD);a.save()
# Legs, boots. Upper and lower are separate around their actual joint pivots.
limb('left_thigh',(318,405,387,513),(365,425),(345,490),19,CREAM,LITE)
limb('right_thigh',(382,405,451,513),(403,425),(423,490),19,CREAM,LITE)
limb('left_shin',(321,474,369,573),(345,490),(344,550),18,TEAL,BLUE)
limb('right_shin',(399,474,447,573),(423,490),(424,550),18,TEAL,BLUE)
for side,box,x,sign in [('left',(287,530,369,577),344,-1),('right',(399,530,481,577),424,1)]:
 a=Art(side+'_boot',box);a.rr((min(x,x+sign*42)-12,542,max(x,x+sign*42)+13,570),10,TEAL2);a.rr((min(x,x+sign*42)-10,552,max(x,x+sign*42)+11,568),6,TEAL);a.line([(min(x,x+sign*42)-9,570),(max(x,x+sign*42)+10,570)],INK,4);a.circle(x,547,9,GOLD);a.save()
# Arms
limb('left_upper',(266,307,359,419),(335,330),(287,396),18,CREAM,LITE)
limb('right_upper',(429,307,522,419),(453,330),(501,396),18,CREAM,LITE)
limb('left_lower',(244,376,307,486),(287,396),(268,462),16,TEAL,BLUE)
limb('right_lower',(481,376,544,486),(501,396),(520,462),16,TEAL,BLUE)
for name,box,x,y in [('left_hand',(243,449,289,500),268,462),('right_hand',(499,449,545,500),520,462)]:
 a=Art(name,box);a.ellipse((x-17,y-6,x+17,y+24),CREAM);a.rr((x-16,y+5,x+16,y+29),11,SHADE);a.line([(x-5,y+12),(x-5,y+25)],INK,2);a.line([(x+6,y+12),(x+6,y+25)],INK,2);a.circle(x,y,8,DARK);a.save()
# Torso, belt, scarf.
a=Art('torso',(315,298,453,447));a.poly([(337,305),(431,305),(448,337),(437,414),(419,435),(349,435),(331,414),(320,337)],CREAM,INK,4);a.poly([(337,319),(431,319),(435,344),(425,394),(343,394),(333,344)],TEAL,INK,3);a.rr((350,337,418,385),11,GLASS);a.rr((357,344,411,378),6,TEAL2,None);a.circle(384,361,10,GOLD,INK,2);a.line([(384,356),(384,366)],LITE,2);a.line([(379,361),(389,361)],LITE,2)
a.line([(339,411),(429,411)],SHADE,5);a.rr((346,414,422,435),6,DARK);a.rr((373,415,395,434),4,GOLD);a.circle(337,323,5,GOLD);a.circle(431,323,5,GOLD);a.save()
# neck scarf textured as its own deformable piece.
a=Art('scarf',(320,284,450,347));a.rr((328,292,441,318),11,RED);a.poly([(422,310),(443,319),(438,342),(427,334),(420,343),(412,316)],RED2,INK,3);a.line([(337,303),(430,303)],'#ed9672',3);a.save()
# head with original visor panel, antenna, highlight and mechanical ears.
a=Art('head',(306,172,462,316));a.line([(410,193),(423,176)],INK,4);a.circle(425,177,7,RED,INK,2)
a.rr((322,207,445,295),29,CREAM,INK,4);a.rr((330,190,437,281),26,CREAM,INK,4)
a.rr((336,197,430,268),22,LITE,None);a.rr((337,210,430,267),16,GLASS,INK,4)
a.rr((344,217,423,260),11,'#405c61',None);a.rr((348,220,419,258),10,'#304d57',None)
a.ellipse((357,230,369,242),BLUE,None);a.ellipse((399,230,411,242),BLUE,None)
a.line([(379,247),(389,247)],BLUE,2);a.rr((313,224,332,263),8,TEAL,INK);a.rr((436,224,455,263),8,TEAL,INK)
a.circle(322,244,6,GOLD);a.circle(446,244,6,GOLD)
a.rr((348,271,420,290),6,SHADE,INK,2);a.line([(362,280),(405,280)],INK,2);a.rr((366,292,402,309),6,TEAL2,INK,3)
a.rr((348,196,386,201),2,LITE,None);a.save()
