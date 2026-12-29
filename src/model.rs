//! Native rig and animation model. No windowing or GPU dependency.
use glam::{Affine2, Vec2};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, HashSet};

pub const RUNTIME_SCHEMA: &str = "ply.runtime";
pub const VERSION: u32 = 1;
pub type Result<T> = std::result::Result<T, String>;
pub type Id = String;
pub const MAX_BONES: usize = 4096;
pub const MAX_ASSETS: usize = 4096;
pub const MAX_VERTICES: usize = 200_000;
pub const MAX_KEYS: usize = 500_000;
pub const MAX_DIM: u32 = 8192;
const EPS: f32 = 1e-4;

fn one() -> f32 { 1.0 }
fn yes() -> bool { true }
fn white() -> [f32;4] { [1.0;4] }
fn default_curve() -> [f32;4] { [0.25,0.1,0.25,1.0] }
fn finite(x: f32) -> bool { x.is_finite() && x.abs() <= 1.0e7 }
fn near(x: f32,y: f32) -> bool { (x-y).abs() <= EPS.max(EPS*x.abs().max(y.abs())) }

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Canvas { pub width: u32, pub height: u32 }
impl Default for Canvas { fn default() -> Self { Self{width:768,height:768} } }

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Transform {
    #[serde(default)] pub x: f32, #[serde(default)] pub y: f32,
    #[serde(default)] pub rotation: f32,
    #[serde(default="one")] pub scale_x: f32, #[serde(default="one")] pub scale_y: f32,
}
impl Default for Transform { fn default()->Self { Self{x:0.,y:0.,rotation:0.,scale_x:1.,scale_y:1.} } }
impl Transform {
    pub fn at(x:f32,y:f32,rotation:f32)->Self { Self{x,y,rotation,..Default::default()} }
    pub fn affine(self)->Affine2 { Affine2::from_scale_angle_translation(Vec2::new(self.scale_x,self.scale_y),self.rotation,Vec2::new(self.x,self.y)) }
    pub fn valid(self)->bool { [self.x,self.y,self.rotation,self.scale_x,self.scale_y].into_iter().all(finite) && self.scale_x.abs()>=EPS && self.scale_y.abs()>=EPS }
    /// TRS decomposition, refusing a reparent operation that would discard shear.
    pub fn from_affine(m:Affine2)->Result<Self> {
        let x=m.matrix2.x_axis; let y=m.matrix2.y_axis; let sx=x.length();
        if !m.is_finite() || sx<EPS { return Err("Singular transform".into()); }
        let sy=m.matrix2.determinant()/sx;
        if sy.abs()<EPS || x.dot(y).abs()>EPS*(x.length()*y.length()).max(1.) {return Err("Reparenting would introduce shear; keep the current parent or adjust its scale.".into())}
        let t=Self{x:m.translation.x,y:m.translation.y,rotation:x.y.atan2(x.x),scale_x:sx,scale_y:sy}; if t.valid(){Ok(t)}else{Err("Invalid transform".into())}
    }
    pub fn get(self,p:Property)->f32 {match p{Property::X=>self.x,Property::Y=>self.y,Property::Rotation=>self.rotation,Property::ScaleX=>self.scale_x,Property::ScaleY=>self.scale_y}}
    pub fn set(&mut self,p:Property,v:f32) {
        let v=if finite(v){v}else{self.get(p)};
        match p{Property::X=>self.x=v,Property::Y=>self.y=v,Property::Rotation=>self.rotation=v,Property::ScaleX=>self.scale_x=scale_safe(v),Property::ScaleY=>self.scale_y=scale_safe(v)}
    }
}
fn scale_safe(x:f32)->f32 { if x.abs()<EPS { if x<0.{-EPS}else{EPS} } else { x } }

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Bone { pub id:Id, pub name:String, #[serde(default)] pub parent:Option<Id>, #[serde(default)] pub rest:Transform, pub length:f32 }
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Slot {
    pub id:Id, pub name:String, pub bone:Id,
    #[serde(default)] pub attachment:Option<Id>,
    #[serde(default="yes")] pub visible:bool,
    #[serde(default="white")] pub color:[f32;4],
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Attachment {
    pub id:Id, pub name:String, pub slot:Id, pub texture:String,
    pub width:u32, pub height:u32, #[serde(default)] pub transform:Transform,
    #[serde(default)] pub mesh:Option<Mesh>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Mesh { pub vertices:Vec<Vertex>, pub triangles:Vec<u32> }
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Vertex {
    pub x:f32, pub y:f32, pub u:f32, pub v:f32,
    #[serde(default)] pub weights:Vec<Weight>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Weight { pub bone:Id, pub weight:f32, pub x:f32, pub y:f32 }
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Skin { pub id:Id, pub name:String, #[serde(default)] pub slots:BTreeMap<Id,Id> }
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Ik {
    pub id:Id, pub name:String, pub upper:Id, pub lower:Id, pub target:Id,
    #[serde(default="one")] pub mix:f32, pub bend:i8,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all="snake_case")]
pub enum Property { X,Y,Rotation,ScaleX,ScaleY }
impl Property {
    pub const ALL:[Self;5]=[Self::X,Self::Y,Self::Rotation,Self::ScaleX,Self::ScaleY];
    pub fn label(self)->&'static str{match self{Self::X=>"X",Self::Y=>"Y",Self::Rotation=>"Rotation",Self::ScaleX=>"Scale X",Self::ScaleY=>"Scale Y"}}
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all="snake_case")]
pub enum Interpolation {#[default] Linear,Step,Bezier}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Key { pub time:f32,pub value:f32,#[serde(default)]pub interpolation:Interpolation,#[serde(default="default_curve",skip_serializing_if="curve_default")]pub curve:[f32;4] }
fn curve_default(v:&[f32;4])->bool{*v==default_curve()}
impl Key { pub fn new(time:f32,value:f32)->Self{Self{time,value,interpolation:Interpolation::Linear,curve:default_curve()}} }
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Track { pub bone:Id,pub property:Property,#[serde(default)]pub keys:Vec<Key> }
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Event {pub time:f32,pub name:String,#[serde(default)] pub value:String}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Animation {
    pub id:Id,pub name:String,pub duration:f32,
    #[serde(rename="loop",default="yes")]pub looping:bool,
    #[serde(default)]pub tracks:Vec<Track>,#[serde(default)]pub events:Vec<Event>,
}
impl Animation {
    pub fn track(&self,bone:&str,p:Property)->Option<&Track>{self.tracks.iter().find(|t|t.bone==bone&&t.property==p)}
    pub fn set_key(&mut self,bone:&str,property:Property,time:f32,value:f32)->Result<()>{
        if !finite(time)||!finite(value)||time<0.||time>self.duration{return Err("Key is outside the animation range.".into())}
        if !self.tracks.iter().any(|t|t.bone==bone&&t.property==property){self.tracks.push(Track{bone:bone.into(),property,keys:vec![]});}
        let tr=self.tracks.iter_mut().find(|t|t.bone==bone&&t.property==property).unwrap();
        tr.set_key(time,value);Ok(())
    }
    pub fn move_key(&mut self,track:usize,key:usize,time:f32)->Result<usize>{
        if !finite(time)||time<0.||time>self.duration{return Err("Key is outside the animation range.".into())}
        let t=self.tracks.get_mut(track).ok_or("Missing track")?;
        if key>=t.keys.len(){return Err("Missing key".into())}
        let mut k=t.keys.remove(key);k.time=time;
        let duplicate=t.keys.iter().position(|x|(x.time-time).abs()<EPS);if let Some(i)=duplicate{t.keys.remove(i);}
        let i=t.keys.partition_point(|x|x.time<time);t.keys.insert(i,k);Ok(i)
    }
    pub fn duration_set(&mut self,duration:f32)->Result<()>{
        if !finite(duration)||!(0.01..=3600.).contains(&duration){return Err("Animation duration must be 0.01–3600 seconds.".into())}
        if self.tracks.iter().flat_map(|t|&t.keys).any(|k|k.time>duration)||self.events.iter().any(|e|e.time>duration){return Err("Move or delete keys and events beyond the new duration first.".into())}
        self.duration=duration;Ok(())
    }
}
impl Track {
    pub fn set_key(&mut self,time:f32,value:f32) {
        if let Some(k)=self.keys.iter_mut().find(|k|(k.time-time).abs()<EPS){k.value=value;return;}
        let i=self.keys.partition_point(|k|k.time<time);self.keys.insert(i,Key::new(time,value));
    }
    pub fn sample(&self,t:f32)->Option<f32>{
        let t=if t.is_finite(){t}else{0.};let first=self.keys.first()?;if t<=first.time{return Some(first.value)}
        let last=self.keys.last()?;if t>=last.time{return Some(last.value)}
        let right=self.keys.partition_point(|k|k.time<=t);let a=&self.keys[right-1];let b=&self.keys[right];
        let mut u=((t-a.time)/(b.time-a.time)).clamp(0.,1.);
        u=match a.interpolation{Interpolation::Linear=>u,Interpolation::Step=>0.,Interpolation::Bezier=>bezier(a.curve,u)};
        Some(a.value+(b.value-a.value)*u)
    }
}
/// Invert the time component of cubic Bezier; deterministic 16-iteration bisection.
pub fn bezier(c:[f32;4],x:f32)->f32{
    fn cubic(a:f32,b:f32,t:f32)->f32{let s=1.-t;3.*s*s*t*a+3.*s*t*t*b+t*t*t}
    if x<=0.{return 0.}if x>=1.{return 1.}
    let mut lo=0.;let mut hi=1.;
    for _ in 0..16{let m=(lo+hi)*0.5;if cubic(c[0],c[2],m)<x{lo=m}else{hi=m}}
    cubic(c[1],c[3],(lo+hi)*0.5)
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Runtime {
    pub schema:String,pub version:u32,pub canvas:Canvas,
    #[serde(default)]pub bones:Vec<Bone>,#[serde(default)]pub slots:Vec<Slot>,
    #[serde(default)]pub attachments:Vec<Attachment>,#[serde(default)]pub skins:Vec<Skin>,
    #[serde(default)]pub default_skin:Option<Id>,#[serde(default)]pub animations:Vec<Animation>,
    #[serde(default)]pub constraints:Vec<Ik>,
}
impl Runtime {
    pub fn empty(canvas:Canvas)->Self{Self{schema:RUNTIME_SCHEMA.into(),version:VERSION,canvas,bones:vec![],slots:vec![],attachments:vec![],skins:vec![],default_skin:None,animations:vec![],constraints:vec![]}}
    pub fn bone(&self,id:&str)->Option<&Bone>{self.bones.iter().find(|b|b.id==id)}
    pub fn slot(&self,id:&str)->Option<&Slot>{self.slots.iter().find(|b|b.id==id)}
    pub fn attachment(&self,id:&str)->Option<&Attachment>{self.attachments.iter().find(|a|a.id==id)}
    pub fn animation(&self,id:&str)->Option<&Animation>{self.animations.iter().find(|a|a.id==id)}
    pub fn animation_mut(&mut self,id:&str)->Option<&mut Animation>{self.animations.iter_mut().find(|a|a.id==id)}
    pub fn attachment_for(&self,slot:&Slot,skin:Option<&str>)->Option<&Attachment>{
        let skin=skin.or(self.default_skin.as_deref()).and_then(|id|self.skins.iter().find(|s|s.id==id));
        let id=skin.and_then(|s|s.slots.get(&slot.id)).or(slot.attachment.as_ref())?;
        self.attachment(id)
    }
    pub fn validate(&self)->Result<RigMap>{
        if self.schema!=RUNTIME_SCHEMA||self.version!=VERSION{return Err("Unsupported Ply runtime version.".into())}
        if self.canvas.width==0||self.canvas.height==0||self.canvas.width>MAX_DIM||self.canvas.height>MAX_DIM{return Err("Invalid canvas dimensions.".into())}
        if self.bones.len()>MAX_BONES||self.slots.len()>MAX_ASSETS||self.attachments.len()>MAX_ASSETS||self.skins.len()>MAX_ASSETS||self.animations.len()>1024||self.constraints.len()>MAX_BONES{return Err("Rig exceeds supported size.".into())}
        let rig=RigMap::new(&self.bones)?;
        let mut slots=HashMap::new();
        for s in &self.slots{
            id_ok(&s.id)?;if slots.insert(s.id.as_str(),s).is_some(){return Err(format!("Duplicate slot {}",s.id))}
            if !rig.by_id.contains_key(&s.bone)||s.color.iter().any(|x|!x.is_finite()||!(0.0..=1.0).contains(x)){return Err(format!("Invalid slot {}",s.name))}
        }
        let mut attachments=HashMap::new();let mut vertices=0usize;
        for a in &self.attachments{
            id_ok(&a.id)?;if attachments.insert(a.id.as_str(),a).is_some(){return Err(format!("Duplicate attachment {}",a.id))}
            if !slots.contains_key(a.slot.as_str())||!relative_png(&a.texture)||a.width==0||a.height==0||a.width>MAX_DIM||a.height>MAX_DIM||!a.transform.valid(){return Err(format!("Invalid attachment {}",a.name))}
            if let Some(m)=&a.mesh{
                vertices=vertices.checked_add(m.vertices.len()).ok_or("Mesh limit")?;
                if vertices>MAX_VERTICES||m.vertices.len()<3||m.triangles.is_empty()||m.triangles.len()%3!=0||m.triangles.len()>MAX_VERTICES*6||m.triangles.iter().any(|i|*i as usize>=m.vertices.len()){return Err(format!("Invalid mesh {}",a.name))}
                for v in &m.vertices{
                    if ![v.x,v.y,v.u,v.v].into_iter().all(finite)||!(0.0..=1.0).contains(&v.u)||!(0.0..=1.0).contains(&v.v)||v.weights.len()>16{return Err("Invalid mesh vertex".into())}
                    let mut sum=0.;let mut unique=HashSet::new();
                    for w in &v.weights{
                        if !rig.by_id.contains_key(&w.bone)||!finite(w.x)||!finite(w.y)||!w.weight.is_finite()||w.weight<0.||!unique.insert(&w.bone){return Err("Invalid mesh weight".into())}sum+=w.weight;
                    }
                    if !v.weights.is_empty()&&(sum-1.).abs()>0.002{return Err("Mesh weights must sum to one.".into())}
                }
            }
        }
        for s in &self.slots{if let Some(a)=&s.attachment{if attachments.get(a.as_str()).is_none_or(|a|a.slot!=s.id){return Err(format!("Slot attachment does not belong to {}",s.name))}}}
        let mut skin_ids=HashSet::new();
        for s in &self.skins{
            id_ok(&s.id)?;if !skin_ids.insert(s.id.as_str()){return Err("Duplicate skin ID".into())}
            for (slot,att) in &s.slots{if !slots.contains_key(slot.as_str())||attachments.get(att.as_str()).is_none_or(|a|a.slot!=*slot){return Err("Invalid skin mapping".into())}}
        }
        if self.default_skin.as_ref().is_some_and(|s|!skin_ids.contains(s.as_str())){return Err("Missing default skin".into())}
        let mut anim_ids=HashSet::new();let mut keys=0usize;
        for a in &self.animations{
            id_ok(&a.id)?;if !anim_ids.insert(a.id.as_str())||!finite(a.duration)||!(0.01..=3600.).contains(&a.duration){return Err("Invalid animation".into())}
            let mut tracks=HashSet::new();
            for tr in &a.tracks{
                if !rig.by_id.contains_key(&tr.bone)||!tracks.insert((&tr.bone,tr.property)){return Err("Invalid or duplicate track".into())}
                keys=keys.checked_add(tr.keys.len()).ok_or("Key limit")?;if keys>MAX_KEYS{return Err("Too many keyframes.".into())}
                let mut prev=-1.;for k in &tr.keys{
                    if !finite(k.time)||!finite(k.value)||k.time<0.||k.time>a.duration||k.time<=prev||k.curve.iter().any(|x|!x.is_finite()||!(0.0..=1.0).contains(x)){return Err("Invalid keyframe".into())}
                    prev=k.time;
                }
            }
            if a.events.len()>100_000||a.events.iter().any(|e|!finite(e.time)||e.time<0.||e.time>a.duration||e.name.trim().is_empty()||e.name.len()>256||e.value.len()>4096){return Err("Invalid animation event".into())}
        }
        let mut ids=HashSet::new();
        for c in &self.constraints{
            id_ok(&c.id)?;if !ids.insert(&c.id)||!c.mix.is_finite()||!(0.0..=1.0).contains(&c.mix)||!matches!(c.bend,-1|1)||!rig.ik_indices(c).is_some(){return Err(format!("Invalid IK constraint {}",c.name))}
        }
        Ok(rig)
    }
}
fn id_ok(s:&str)->Result<()>{if s.is_empty()||s.len()>128||s.chars().any(char::is_control){Err("Invalid stable ID".into())}else{Ok(())}}
pub fn relative_png(p:&str)->bool{
    !p.is_empty() && p.len()<512 && p.ends_with(".png") && !p.contains(['\\',':','\0']) &&
    p.split('/').all(|x|!x.is_empty()&&x!="."&&x!=".."&&!x.chars().any(char::is_control))
}

#[derive(Clone,Debug)]
pub struct RigMap { pub by_id:HashMap<Id,usize>, pub parent:Vec<Option<usize>> }
impl RigMap {
    pub fn new(bones:&[Bone])->Result<Self>{
        let mut by_id=HashMap::with_capacity(bones.len());let mut parent=Vec::with_capacity(bones.len());
        for (i,b) in bones.iter().enumerate(){
            id_ok(&b.id)?;if !b.rest.valid()||!finite(b.length)||b.length<0.||b.length>1e6{return Err(format!("Invalid bone {}",b.name))}
            let p=match &b.parent{Some(p)=>Some(*by_id.get(p).ok_or_else(||format!("Bone {} must follow its parent (or has a cycle).",b.name))?),None=>None};
            if by_id.insert(b.id.clone(),i).is_some(){return Err("Duplicate bone ID".into())}parent.push(p);
        }
        Ok(Self{by_id,parent})
    }
    pub fn is_descendant(&self,mut child:usize,ancestor:usize)->bool{
        while let Some(p)=self.parent.get(child).copied().flatten(){if p==ancestor{return true}child=p;}false
    }
    pub fn ik_indices(&self,c:&Ik)->Option<(usize,usize,usize)>{
        let u=*self.by_id.get(&c.upper)?;let l=*self.by_id.get(&c.lower)?;let t=*self.by_id.get(&c.target)?;
        if self.parent.get(l).copied().flatten()!=Some(u)||t==u||t==l||self.is_descendant(t,u){return None}Some((u,l,t))
    }
    fn fk(&self,local:&[Transform],world:&mut [Affine2]) {
        for (i,l) in local.iter().enumerate(){world[i]=self.parent[i].map(|p|world[p]).unwrap_or(Affine2::IDENTITY)*l.affine();}
    }
    pub fn evaluate(&self,r:&Runtime,animation:Option<&Animation>,time:f32,looping:bool)->Pose {
        let mut p=Pose::default();self.evaluate_into(r,animation,time,looping,&mut p);p
    }
    /// Reuse local/world buffers throughout playback. The RigMap is rebuilt only on topology edits.
    pub fn evaluate_into(&self,r:&Runtime,animation:Option<&Animation>,time:f32,looping:bool,p:&mut Pose) {
        p.local.clear();p.local.extend(r.bones.iter().map(|b|b.rest));
        p.world.resize(r.bones.len(),Affine2::IDENTITY);p.skipped_ik=0;
        if let Some(a)=animation{
            let time=if time.is_finite(){time}else{0.};
            let t=if looping&&a.looping{time.rem_euclid(a.duration)}else{time.clamp(0.,a.duration)};
            for tr in &a.tracks{if let Some(&i)=self.by_id.get(&tr.bone){if let Some(v)=tr.sample(t){p.local[i].set(tr.property,v)}}}
        }
        self.fk(&p.local,&mut p.world);
        for c in &r.constraints{
            if c.mix<=0.{continue}
            if !self.solve_ik(r,p,c){p.skipped_ik+=1}
        }
    }
    fn solve_ik(&self,r:&Runtime,p:&mut Pose,c:&Ik)->bool{
        let Some((u,l,t))=self.ik_indices(c)else{return false};
        let up=p.local[u];let lo=p.local[l];
        if up.scale_x<=EPS||!near(up.scale_x,up.scale_y)||lo.scale_x<=EPS||!near(lo.x,r.bones[u].length)||!near(lo.y,0.){return false}
        let len1=r.bones[u].length*up.scale_x;let len2=r.bones[l].length*up.scale_x*lo.scale_x;
        if len1<=EPS||len2<=EPS{return false}
        let parent=self.parent[u].map(|i|p.world[i]).unwrap_or(Affine2::IDENTITY);
        if parent.matrix2.determinant().abs()<EPS{return false}
        let target=parent.inverse().transform_point2(p.world[t].translation);
        let delta=target-Vec2::new(up.x,up.y);let min=(len1-len2).abs()+EPS;let max=(len1+len2-EPS).max(min);
        let d=delta.length().clamp(min,max);
        let elbow=((d*d-len1*len1-len2*len2)/(2.*len1*len2)).clamp(-1.,1.).acos()*c.bend as f32;
        let upper=delta.y.atan2(delta.x)-(len2*elbow.sin()).atan2(len1+len2*elbow.cos());
        let mix=c.mix.clamp(0.,1.);
        p.local[u].rotation=angle_mix(up.rotation,upper,mix);
        p.local[l].rotation=angle_mix(lo.rotation,elbow,mix);
        self.fk(&p.local,&mut p.world);true
    }
}
pub fn angle_mix(a:f32,b:f32,mix:f32)->f32{a+((b-a+std::f32::consts::PI).rem_euclid(std::f32::consts::TAU)-std::f32::consts::PI)*mix}

#[derive(Clone,Debug,Default)]
pub struct Pose {pub local:Vec<Transform>,pub world:Vec<Affine2>,pub skipped_ik:usize}
impl Pose {
    pub fn point(&self,rig:&RigMap,id:&str,p:Vec2)->Option<Vec2>{rig.by_id.get(id).map(|i|self.world[*i].transform_point2(p))}
    pub fn slot_transform(&self,rig:&RigMap,slot:&Slot,a:&Attachment)->Option<Affine2>{rig.by_id.get(&slot.bone).map(|i|self.world[*i]*a.transform.affine())}
    pub fn vertices(&self,rig:&RigMap,slot:&Slot,a:&Attachment)->Option<(Vec<Vec2>,Vec<Vec2>,Vec<u32>)>{
        let m=self.slot_transform(rig,slot,a)?;
        if let Some(mesh)=&a.mesh{
            let mut pos=Vec::with_capacity(mesh.vertices.len());let mut uv=Vec::with_capacity(mesh.vertices.len());
            for v in &mesh.vertices{
                let p=if v.weights.is_empty(){m.transform_point2(Vec2::new(v.x,v.y))}else{
                    v.weights.iter().map(|w|self.world[rig.by_id[&w.bone]].transform_point2(Vec2::new(w.x,w.y))*w.weight).sum()
                };pos.push(p);uv.push(Vec2::new(v.u,v.v));
            }
            Some((pos,uv,mesh.triangles.clone()))
        }else{let w=a.width as f32;let h=a.height as f32;
            Some(([Vec2::ZERO,Vec2::new(w,0.),Vec2::new(w,h),Vec2::new(0.,h)].into_iter().map(|v|m.transform_point2(v)).collect(),vec![Vec2::ZERO,Vec2::X,Vec2::ONE,Vec2::Y],vec![0,1,2,0,2,3]))
        }
    }
}
/// Generate a regular mesh from the attachment dimensions; weights are assigned separately.
pub fn grid_mesh(width:u32,height:u32,columns:u32,rows:u32)->Result<Mesh>{
    if width==0||height==0||!(1..=32).contains(&columns)||!(1..=32).contains(&rows){return Err("Mesh grid must be 1–32 by 1–32.".into())}
    let mut vertices=Vec::with_capacity(((columns+1)*(rows+1))as usize);let mut triangles=Vec::new();
    for y in 0..=rows{for x in 0..=columns{let u=x as f32/columns as f32;let v=y as f32/rows as f32;vertices.push(Vertex{x:u*width as f32,y:v*height as f32,u,v,weights:vec![]});}}
    for y in 0..rows{for x in 0..columns{let a=y*(columns+1)+x;let b=a+1;let c=a+columns+1;triangles.extend([a,b,c+1,a,c+1,c]);}}
    Ok(Mesh{vertices,triangles})
}
/// Assign normalized weights without moving the vertex in the supplied bind pose.
pub fn bind_vertex(v:&mut Vertex,attachment_world:Affine2,rig:&RigMap,pose:&Pose,bones:&[(Id,f32)])->Result<()>{
    let pos=if v.weights.is_empty(){attachment_world.transform_point2(Vec2::new(v.x,v.y))}else{
        v.weights.iter().map(|w|pose.world[rig.by_id[&w.bone]].transform_point2(Vec2::new(w.x,w.y))*w.weight).sum()
    };
    if bones.is_empty(){let m=attachment_world;if m.matrix2.determinant().abs()<EPS{return Err("Singular attachment".into())}let p=m.inverse().transform_point2(pos);v.x=p.x;v.y=p.y;v.weights.clear();return Ok(())}
    if bones.len()>16{return Err("At most 16 weights per vertex.".into())}
    let total:f32=bones.iter().map(|(_,w)|*w).sum();if !total.is_finite()||total<=EPS{return Err("Weights must be positive.".into())}
    let mut out=vec![];let mut seen=HashSet::new();for (id,w) in bones{
        if !w.is_finite()||*w<0.||!seen.insert(id){return Err("Invalid bone weight.".into())}
        if *w==0.{continue}let i=*rig.by_id.get(id).ok_or("Unknown bone")?;let m=pose.world[i];if m.matrix2.determinant().abs()<EPS{return Err("Singular bind transform.".into())}
        let p=m.inverse().transform_point2(pos);out.push(Weight{bone:id.clone(),weight:*w/total,x:p.x,y:p.y});
    }
    v.weights=out;Ok(())
}

pub fn crossed_events<'a>(a:&'a Animation,from:f32,to:f32,wrap:bool)->Vec<&'a Event>{
    // Events at t=0 fire on loop wrap, not on ordinary forward scrub.
    let mut out:Vec<_>=a.events.iter().filter(|e| if wrap&&to<from{e.time>from||e.time<=to}else{e.time>from&&e.time<=to}).collect();
    out.sort_by(|a,b|{let aa=wrap&&to<from&&a.time<=to;let bb=wrap&&to<from&&b.time<=to;aa.cmp(&bb).then(a.time.total_cmp(&b.time))});out
}

/// Compiled attachment/weight and slot resolution. No O(slots × attachments)
/// lookups on each frame. Rebuild on topology, skin, or mesh edits only.
#[derive(Clone,Debug)]
pub struct PreparedDraw {
    pub slot:usize,pub attachment:usize,pub bone:usize,
    pub uv:Vec<Vec2>,pub indices:Vec<u32>,
    bind:Vec<Vec2>, weights:Vec<Vec<(usize,f32,Vec2)>>,
    pub positions:Vec<Vec2>,
}
#[derive(Clone,Debug,Default)]
pub struct DrawList {pub items:Vec<PreparedDraw>}
impl DrawList {
    pub fn new(r:&Runtime,rig:&RigMap,skin:Option<&str>)->Self{
        let by_attachment:HashMap<_,_>=r.attachments.iter().enumerate().map(|(i,a)|(a.id.as_str(),i)).collect();
        let skin=skin.or(r.default_skin.as_deref()).and_then(|id|r.skins.iter().find(|s|s.id==id));
        let mut items=Vec::with_capacity(r.slots.len());
        for (si,s) in r.slots.iter().enumerate(){
            let Some(id)=skin.and_then(|k|k.slots.get(&s.id)).or(s.attachment.as_ref())else{continue};
            let Some(&ai)=by_attachment.get(id.as_str())else{continue};let a=&r.attachments[ai];
            let Some(&bone)=rig.by_id.get(&s.bone)else{continue};
            let (bind,uv,indices,weights)=if let Some(m)=&a.mesh{
                (m.vertices.iter().map(|v|Vec2::new(v.x,v.y)).collect::<Vec<_>>(),
                 m.vertices.iter().map(|v|Vec2::new(v.u,v.v)).collect::<Vec<_>>(),
                 m.triangles.clone(),
                 m.vertices.iter().map(|v|v.weights.iter().filter_map(|w|rig.by_id.get(&w.bone).map(|&i|(i,w.weight,Vec2::new(w.x,w.y)))).collect::<Vec<_>>()).collect::<Vec<_>>())
            }else{
                let w=a.width as f32;let h=a.height as f32;(vec![Vec2::ZERO,Vec2::new(w,0.),Vec2::new(w,h),Vec2::new(0.,h)],vec![Vec2::ZERO,Vec2::X,Vec2::ONE,Vec2::Y],vec![0,1,2,0,2,3],vec![vec![];4])
            };
            let positions=vec![Vec2::ZERO;bind.len()];items.push(PreparedDraw{slot:si,attachment:ai,bone,uv,indices,bind,weights,positions});
        }Self{items}
    }
    pub fn deform(&mut self,r:&Runtime,pose:&Pose){
        for d in &mut self.items{
            let m=pose.world[d.bone]*r.attachments[d.attachment].transform.affine();
            for i in 0..d.bind.len(){d.positions[i]=if d.weights[i].is_empty(){m.transform_point2(d.bind[i])}else{
                d.weights[i].iter().map(|(b,w,p)|pose.world[*b].transform_point2(*p)* *w).sum()
            };}
        }
    }
}
