//! Ordered, live, original Ply v3 transform and cubic Bézier path constraints.
use crate::model::{Id,Result,Runtime,RigMap,Pose,Transform,angle_mix};
use glam::{Affine2,Vec2};
use serde::{Deserialize,Serialize};
use std::collections::HashSet;

pub const MAX_PATH_POINTS: usize=4096;
pub const MAX_PATH_FOLLOWERS:usize=4096;
const SUBDIVISIONS:usize=32;
const EPS:f32=1e-4;
fn one()->f32{1.}
fn default_stretch()->f32{1.5}
fn finite(x:f32)->bool{x.is_finite()&&x.abs()<=1e7}
fn mix_ok(x:f32)->bool{x.is_finite()&&(0.0..=1.0).contains(&x)}
#[derive(Clone,Debug,PartialEq,Serialize,Deserialize)]
pub struct LiveIk{
 pub id:Id,pub name:String,pub upper:Id,#[serde(default)]pub lower:Option<Id>,pub target:Id,
 #[serde(default="one")]pub mix:f32,pub bend:i8,#[serde(default)]pub stretch:bool,
 #[serde(default="default_stretch")]pub max_stretch:f32,
}
#[derive(Clone,Debug,PartialEq,Serialize,Deserialize)]
pub struct TransformConstraint {
 pub id:Id,pub name:String,pub bone:Id,pub target:Id,
 #[serde(default="one")]pub translate_mix:f32,
 #[serde(default="one")]pub rotate_mix:f32,
 #[serde(default)]pub scale_mix:f32,
 #[serde(default)]pub offset:Transform,
}
#[derive(Clone,Debug,PartialEq,Serialize,Deserialize)]
pub struct PathPoint{pub bone:Id,pub x:f32,pub y:f32,#[serde(default,skip_serializing_if="Vec::is_empty")]pub weights:Vec<PathWeight>}
#[derive(Clone,Debug,PartialEq,Serialize,Deserialize)]
pub struct PathWeight{pub bone:Id,pub x:f32,pub y:f32,pub weight:f32}
impl PathPoint{
 pub fn at(bone:Id,x:f32,y:f32)->Self{Self{bone,x,y,weights:vec![]}}
 pub fn world(&self,rig:&RigMap,p:&Pose)->Option<Vec2>{
  let get=|bone:&str,x:f32,y:f32|rig.by_id.get(bone).and_then(|&i|p.world.get(i)).map(|m|m.transform_point2(Vec2::new(x,y)));
  if self.weights.is_empty(){get(&self.bone,self.x,self.y)}else{
   let mut out=Vec2::ZERO;for w in &self.weights{out+=get(&w.bone,w.x,w.y)?*w.weight;}Some(out)
  }
 }
 /// Translate a weighted point in world space while each influence remains
 /// bone-local. Reject singular anchors without changing the original point.
 pub fn moved(&self,rig:&RigMap,p:&Pose,delta:Vec2)->Result<Self>{
  let local_delta=|bone:&str|->Result<Vec2>{let i=*rig.by_id.get(bone).ok_or("Missing path anchor.")?;let m=p.world[i];if !m.is_finite()||m.matrix2.determinant().abs()<EPS{return Err("Singular path anchor.".into())}Ok(m.inverse().transform_vector2(delta))};
  let mut out=self.clone();let d=local_delta(&out.bone)?;out.x+=d.x;out.y+=d.y;
  for w in &mut out.weights{let d=local_delta(&w.bone)?;w.x+=d.x;w.y+=d.y;}
  if !finite(out.x)||!finite(out.y)||out.weights.iter().any(|w|!finite(w.x)||!finite(w.y)){return Err("Path point is out of bounds.".into())}Ok(out)
 }
 /// Set one normalized influence, preserving the current setup world point.
 /// An unweighted anchor is an implicit 100% influence; removing the final
 /// influence reverts to that single anchor instead of moving the path.
 pub fn with_weight(&self,rig:&RigMap,p:&Pose,bone:&str,weight:f32)->Result<Self>{
  if !mix_ok(weight){return Err("Path influence must be between 0 and 1.".into())}
  let world=self.world(rig,p).ok_or("Unknown path anchor.")?;
  let local=|bone:&str|->Result<Vec2>{let i=*rig.by_id.get(bone).ok_or("Unknown path influence bone.")?;let m=p.world[i];if !m.is_finite()||m.matrix2.determinant().abs()<EPS{return Err("Singular path influence.".into())}let v=m.inverse().transform_point2(world);if !finite(v.x)||!finite(v.y){return Err("Path influence is out of bounds.".into())}Ok(v)};
  let mut influences=if self.weights.is_empty(){vec![PathWeight{bone:self.bone.clone(),x:self.x,y:self.y,weight:1.}]}else{self.weights.clone()};
  let old=influences.iter().find(|w|w.bone==bone).map_or(0.,|w|w.weight);
  if (old-weight).abs()<1e-6{return Ok(self.clone())}
  influences.retain(|w|w.bone!=bone);
  let sum=influences.iter().map(|w|w.weight).sum::<f32>();
  if sum<=1e-6&&weight<1.-1e-6{return Err("Add another path influence before reducing the sole anchor.".into())}
  if sum>1e-6{for w in &mut influences{w.weight*= (1.-weight)/sum;}}
  if weight>1e-6{let v=local(bone)?;influences.push(PathWeight{bone:bone.into(),x:v.x,y:v.y,weight});}
  influences.retain(|w|w.weight>1e-6);if influences.is_empty()||influences.len()>16{return Err("Path points support up to 16 influences.".into())}
  for w in &mut influences{let v=local(&w.bone)?;w.x=v.x;w.y=v.y;}
  let sum=influences.iter().map(|w|w.weight).sum::<f32>();for w in &mut influences{w.weight/=sum;}
  if influences.len()==1{let w=&influences[0];return Ok(Self::at(w.bone.clone(),w.x,w.y))}
  let fallback=local(&self.bone)?;Ok(Self{bone:self.bone.clone(),x:fallback.x,y:fallback.y,weights:influences})
 }
}
#[derive(Clone,Debug,PartialEq,Serialize,Deserialize)]
pub struct PathFollower{pub bone:Id,pub position:f32,#[serde(default)]pub rotation_offset:f32}
#[derive(Clone,Debug,PartialEq,Serialize,Deserialize)]
pub struct PathConstraint{
 pub id:Id,pub name:String,#[serde(default)]pub closed:bool,pub points:Vec<PathPoint>,pub followers:Vec<PathFollower>,
 #[serde(default)]pub driver:Option<Id>,#[serde(default)]pub position:f32,
 #[serde(default="one")]pub translate_mix:f32,#[serde(default="one")]pub rotate_mix:f32,
}
fn valid_id(id:&str)->bool{!id.is_empty()&&id.len()<=128&&!id.chars().any(char::is_control)}
fn dependent(rig:&RigMap,target:usize,driven:usize)->bool{target==driven||rig.is_descendant(target,driven)}
pub(crate) fn validate(r:&Runtime,rig:&RigMap)->Result<()> {
 let mut ids:HashSet<&str>=r.constraints.iter().map(|c|c.id.as_str()).collect();
 if r.transform_constraints.len()+r.path_constraints.len()+r.constraints.len()+r.live_ik.len()>crate::model::MAX_BONES{return Err("Too many constraints.".into())}
 for c in &r.live_ik{
  let (Some(&upper),Some(&target))=(rig.by_id.get(&c.upper),rig.by_id.get(&c.target))else{return Err("Unknown live IK bone.".into())};
  if !valid_id(&c.id)||!ids.insert(&c.id)||dependent(rig,target,upper)||!mix_ok(c.mix)||!matches!(c.bend,-1|1)||!c.max_stretch.is_finite()||!(1.0..=4.0).contains(&c.max_stretch)||c.lower.as_ref().is_some_and(|id|rig.by_id.get(id).is_none_or(|&l|rig.parent[l]!=Some(upper))){return Err(format!("Invalid live IK constraint {}.",c.name))}
 }
 for c in &r.transform_constraints{
  let (Some(&bone),Some(&target))=(rig.by_id.get(&c.bone),rig.by_id.get(&c.target))else{return Err("Unknown transform constraint bone.".into())};
  if !valid_id(&c.id)||!ids.insert(&c.id)||dependent(rig,target,bone)||!c.offset.valid()||![c.translate_mix,c.rotate_mix,c.scale_mix].into_iter().all(mix_ok){return Err(format!("Invalid transform constraint {}.",c.name))}
 }
 let mut total_points=0usize;let mut total_followers=0usize;
 for c in &r.path_constraints{
  total_points=total_points.saturating_add(c.points.len());total_followers=total_followers.saturating_add(c.followers.len());
  if !valid_id(&c.id)||!ids.insert(&c.id)||!finite(c.position)||!mix_ok(c.translate_mix)||!mix_ok(c.rotate_mix)||c.points.len()<4||(c.points.len()-1)%3!=0||c.followers.is_empty()||total_points>MAX_PATH_POINTS||total_followers>MAX_PATH_FOLLOWERS||c.closed&&c.points.first()!=c.points.last(){return Err(format!("Invalid cubic path {}.",c.name))}
  let mut inputs=Vec::new();
  for p in &c.points{
   if !finite(p.x)||!finite(p.y)||p.weights.len()>16{return Err("Invalid path anchor or influence count.".into())}
   inputs.push(*rig.by_id.get(&p.bone).ok_or("Unknown path anchor.")?);
   let mut seen=HashSet::new();let mut sum=0.;
   for w in &p.weights{if !finite(w.x)||!finite(w.y)||!mix_ok(w.weight)||w.weight<=0.||!seen.insert(&w.bone){return Err("Invalid or duplicate path influence.".into())}inputs.push(*rig.by_id.get(&w.bone).ok_or("Unknown path influence.")?);sum+=w.weight;}
   if !p.weights.is_empty()&&(sum-1.).abs()>0.002{return Err("Path weights must sum to one.".into())}
  }
  let driver=c.driver.as_ref().map(|id|rig.by_id.get(id).copied().ok_or("Unknown path driver.")).transpose()?;
  let mut followers=HashSet::new();
  for f in &c.followers{
   let bone=*rig.by_id.get(&f.bone).ok_or("Unknown path follower.")?;
   if !finite(f.position)||!finite(f.rotation_offset)||!followers.insert(bone)||inputs.iter().any(|&i|dependent(rig,i,bone))||driver.is_some_and(|i|dependent(rig,i,bone)){return Err("Path follower cannot drive its own path or appear twice.".into())}
  }
  for &bone in &followers{let mut parent=rig.parent[bone];while let Some(i)=parent{if followers.contains(&i){return Err("Path followers must not be ancestor/descendant of each other.".into())}parent=rig.parent[i];}}
 }
 Ok(())
}
fn parent_inverse(rig:&RigMap,p:&Pose,i:usize)->Option<Affine2>{
 let m=rig.parent[i].map(|i|p.world[i]).unwrap_or(Affine2::IDENTITY);
 if !m.is_finite()||m.matrix2.determinant().abs()<EPS{None}else{Some(m.inverse())}
}
fn apply_transform(rig:&RigMap,p:&mut Pose,c:&TransformConstraint)->bool{
 if c.translate_mix==0.&&c.rotate_mix==0.&&c.scale_mix==0.{return true}
 let (Some(&i),Some(&t))=(rig.by_id.get(&c.bone),rig.by_id.get(&c.target))else{return false};
 let Some(parent)=parent_inverse(rig,p,i)else{return false};
 let goal=parent*p.world[t]*c.offset.affine();
 if !goal.is_finite(){return false}
 let sx=goal.matrix2.x_axis.length();if sx<EPS{return false}let sy=goal.matrix2.determinant()/sx;
 if sy.abs()<EPS{return false}
 let mut v=p.local[i];v.x+=(goal.translation.x-v.x)*c.translate_mix;v.y+=(goal.translation.y-v.y)*c.translate_mix;
 v.rotation=angle_mix(v.rotation,goal.matrix2.x_axis.y.atan2(goal.matrix2.x_axis.x),c.rotate_mix);
 let scale=|a:f32,b:f32|{let x=a+(b-a)*c.scale_mix;if x.abs()<EPS{if x.is_sign_negative(){-EPS}else{EPS}}else{x}};
 v.scale_x=scale(v.scale_x,sx);v.scale_y=scale(v.scale_y,sy);
 if !v.valid(){return false}p.local[i]=v;true
}
#[derive(Clone,Copy,Debug,Default)]
pub(crate) struct ArcSample{length:f32,segment:usize,t:f32}
#[derive(Clone,Debug,Default)]
pub(crate) struct PathScratch{points:Vec<Vec2>,candidate_points:Vec<Vec2>,samples:Vec<ArcSample>,updates:Vec<(usize,Transform)>}
fn cubic(a:Vec2,b:Vec2,c:Vec2,d:Vec2,t:f32)->Vec2{let s=1.-t;a*(s*s*s)+b*(3.*s*s*t)+c*(3.*s*t*t)+d*(t*t*t)}
fn tangent(a:Vec2,b:Vec2,c:Vec2,d:Vec2,t:f32)->Vec2{let s=1.-t;(b-a)*(3.*s*s)+(c-b)*(6.*s*t)+(d-c)*(3.*t*t)}
impl PathScratch{
 fn build(&mut self,rig:&RigMap,p:&Pose,c:&PathConstraint)->bool{
  self.candidate_points.clear();self.updates.clear();
  for pt in &c.points{let Some(world)=pt.world(rig,p)else{return false};if !world.is_finite(){return false}self.candidate_points.push(world);}
  if self.candidate_points==self.points&&!self.samples.is_empty(){return self.samples.last().unwrap().length>EPS}
  std::mem::swap(&mut self.candidate_points,&mut self.points);self.samples.clear();
  let mut length=0.;let mut prev=self.points[0];self.samples.push(ArcSample::default());
  for (segment,q) in self.points.windows(4).step_by(3).enumerate(){
   for j in 1..=SUBDIVISIONS{let t=j as f32/SUBDIVISIONS as f32;let v=cubic(q[0],q[1],q[2],q[3],t);length+=(v-prev).length();if !length.is_finite(){self.samples.clear();return false}self.samples.push(ArcSample{length,segment,t});prev=v;}
  }
  length>EPS
 }
 fn sample(&self,f:f32)->Option<(Vec2,Vec2)>{
  let total=self.samples.last()?.length;let l=f.clamp(0.,1.)*total;
  let i=self.samples.partition_point(|s|s.length<l).clamp(1,self.samples.len()-1);
  let a=self.samples[i-1];let b=self.samples[i];let u=if b.length-a.length>EPS{(l-a.length)/(b.length-a.length)}else{0.};
  let t0=if a.segment==b.segment{a.t}else{0.};let t=t0+(b.t-t0)*u;
  let s=b.segment*3;let q=&self.points[s..s+4];let pos=cubic(q[0],q[1],q[2],q[3],t);
  let mut dir=tangent(q[0],q[1],q[2],q[3],t);
  if dir.length_squared()<EPS*EPS{dir=cubic(q[0],q[1],q[2],q[3],(t+0.001).min(1.))-cubic(q[0],q[1],q[2],q[3],(t-0.001).max(0.));}
  Some((pos,dir))
 }
}
fn apply_path(rig:&RigMap,p:&mut Pose,c:&PathConstraint,s:&mut PathScratch)->bool{
 if c.translate_mix==0.&&c.rotate_mix==0.{return true}
 if !s.build(rig,p,c){return false}
 let driver=c.driver.as_ref().and_then(|id|rig.by_id.get(id)).map_or(0.,|&i|p.local[i].x);
 for f in &c.followers{
  let Some(&i)=rig.by_id.get(&f.bone)else{return false};
  let fraction=c.position+driver+f.position;let fraction=if c.closed{fraction.rem_euclid(1.)}else{fraction.clamp(0.,1.)};
  let Some((point,dir))=s.sample(fraction)else{return false};let Some(parent)=parent_inverse(rig,p,i)else{return false};
  let point=parent.transform_point2(point);let dir=parent.transform_vector2(dir);let mut v=p.local[i];v.x+=(point.x-v.x)*c.translate_mix;v.y+=(point.y-v.y)*c.translate_mix;
  if dir.length_squared()>EPS*EPS{v.rotation=angle_mix(v.rotation,dir.y.atan2(dir.x)+f.rotation_offset,c.rotate_mix);}
  if !v.valid(){return false} s.updates.push((i,v));
 }
 for &(i,v) in &s.updates{p.local[i]=v;}true
}
fn apply_live_ik(r:&Runtime,rig:&RigMap,p:&mut Pose,c:&LiveIk)->bool{
 if c.mix<=0.{return true}
 let (Some(&u),Some(&t))=(rig.by_id.get(&c.upper),rig.by_id.get(&c.target))else{return false};
 let Some(inv)=parent_inverse(rig,p,u)else{return false};
 let delta=inv.transform_point2(p.world[t].translation)-Vec2::new(p.local[u].x,p.local[u].y);
 let old=p.local[u];let len1=r.bones[u].length*old.scale_x;
 if !delta.is_finite()||len1<=EPS{return false}
 if let Some(lower)=&c.lower{
  let Some(&l)=rig.by_id.get(lower)else{return false};
  let lo=p.local[l];if old.scale_x<=EPS||(old.scale_x-old.scale_y).abs()>EPS.max(EPS*old.scale_x.abs().max(old.scale_y.abs()))||lo.scale_x<=EPS|| (lo.x-r.bones[u].length).abs()>EPS.max(EPS*lo.x.abs().max(r.bones[u].length))||lo.y.abs()>EPS{return false}
  let len2=r.bones[l].length*old.scale_x*lo.scale_x;if len2<=EPS{return false}
  let distance=delta.length();if !distance.is_finite(){return false}
  let factor=if c.stretch{1.+((distance/(len1+len2)).clamp(1.,c.max_stretch)-1.)*c.mix}else{1.};
  let a=len1*factor;let b=len2*factor;let min=(a-b).abs()+EPS;let far=(a+b-EPS).max(min);let d=distance.clamp(min,far);
  let elbow=((d*d-a*a-b*b)/(2.*a*b)).clamp(-1.,1.).acos()*c.bend as f32;
  let goal=delta.y.atan2(delta.x)-(b*elbow.sin()).atan2(a+b*elbow.cos());
  let mut up=old;let mut low=lo;up.scale_x*=factor;up.scale_y*=factor;up.rotation=angle_mix(old.rotation,goal,c.mix);low.rotation=angle_mix(lo.rotation,elbow,c.mix);
  if !up.valid()||!low.valid(){return false}p.local[u]=up;p.local[l]=low;
 }else{
  let mut v=old;let distance=delta.length();if !distance.is_finite(){return false}
  if distance>EPS{v.rotation=angle_mix(v.rotation,delta.y.atan2(delta.x),c.mix);}
  if c.stretch{v.scale_x*=1.+((distance/len1).clamp(1.,c.max_stretch)-1.)*c.mix;}
  if !v.valid(){return false}p.local[u]=v;
 }true
}
pub(crate) fn apply(r:&Runtime,rig:&RigMap,p:&mut Pose){
 p.skipped_constraints=0;
 for c in &r.live_ik{if c.mix<=0.{continue}if apply_live_ik(r,rig,p,c){rig.fk(&p.local,&mut p.world)}else{p.skipped_constraints+=1}}
 for c in &r.transform_constraints{if c.translate_mix==0.&&c.rotate_mix==0.&&c.scale_mix==0.{continue}if apply_transform(rig,p,c){rig.fk(&p.local,&mut p.world)}else{p.skipped_constraints+=1}}
 let mut scratch=std::mem::take(&mut p.path_scratch);scratch.resize_with(r.path_constraints.len(),PathScratch::default);
 for (i,c) in r.path_constraints.iter().enumerate(){if c.translate_mix==0.&&c.rotate_mix==0.{continue}if apply_path(rig,p,c,&mut scratch[i]){rig.fk(&p.local,&mut p.world)}else{p.skipped_constraints+=1}}
 p.path_scratch=scratch;
}
