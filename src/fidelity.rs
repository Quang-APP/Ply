//! Native source-compatible interpolation, bone inheritance and ordered IK.
use crate::model::{Runtime,RigMap,Pose,Id,Transform,angle_mix,Result};
use glam::{Affine2,Mat2,Vec2};
use serde::{Serialize,Deserialize};
use std::collections::{BTreeMap,HashSet};
#[derive(Clone,Copy,Debug,Default,Serialize,Deserialize,PartialEq,Eq)]
#[serde(rename_all="snake_case")]
pub enum Inherit{#[default] Normal,OnlyTranslation,NoScale,NoRotationOrReflection}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq)]
pub struct ImportedIk{pub id:Id,pub upper:Id,pub lower:Id,pub target:Id,pub bend:i8,pub softness:f32,pub stretch:bool,pub mix:f32}
#[derive(Clone,Debug,Default,Serialize,Deserialize,PartialEq)]
pub struct ImportedRig{#[serde(default)]pub inherit:BTreeMap<Id,Inherit>,#[serde(default)]pub ik:Vec<ImportedIk>}
impl ImportedRig{
 pub fn validate(&self,r:&Runtime,rig:&RigMap)->Result<()>{
  if self.inherit.len()>r.bones.len()||self.ik.len()>r.bones.len(){return Err("Imported compatibility data exceeds rig limits.".into())}
  if self.inherit.keys().any(|b|!rig.by_id.contains_key(b)){return Err("Unknown imported inheritance bone.".into())}
  let mut ids:HashSet<&Id>=r.constraints.iter().map(|c|&c.id).chain(r.live_ik.iter().map(|c|&c.id)).chain(r.transform_constraints.iter().map(|c|&c.id)).chain(r.path_constraints.iter().map(|c|&c.id)).chain(r.clipping.iter().map(|c|&c.id)).collect();
  for c in &self.ik{let (Some(&u),Some(&l),Some(&t))=(rig.by_id.get(&c.upper),rig.by_id.get(&c.lower),rig.by_id.get(&c.target))else{return Err("Unknown imported IK reference.".into())};
   if c.id.is_empty()||c.id.len()>128||c.id.chars().any(char::is_control)||!ids.insert(&c.id)||rig.parent[l]!=Some(u)||u==t||l==t||rig.is_descendant(t,u)||!matches!(c.bend,-1|1)||!(0.0..=1.0).contains(&c.mix)||!c.softness.is_finite()||!(0.0..=1.0e7).contains(&c.softness)||r.bones[l].length<=0.{return Err("Invalid imported IK geometry.".into())}
  }Ok(())
 }
}
/// Basis mapping local x-axis direction to world direction. NoScale preserves
/// this direction after normalizing its length; OnlyTranslation inherits none.
pub fn rotation_basis(parent:Affine2,inherit:Inherit)->Mat2{
 let m=parent.matrix2;
 match inherit{
  Inherit::Normal|Inherit::NoScale=>m,
  Inherit::OnlyTranslation=>Mat2::IDENTITY,
  Inherit::NoRotationOrReflection=>{
   let x=m.x_axis.try_normalize().unwrap_or(Vec2::X);
   let basis=Mat2::from_cols(x,Vec2::new(-x.y,x.x));
   let mut scale_shear=basis.transpose()*m;
   if scale_shear.determinant()<0.{scale_shear.y_axis=-scale_shear.y_axis;}
   scale_shear
  }
 }
}
pub fn compose(parent:Affine2,local:Transform,inherit:Inherit)->Affine2{
 let position=parent.transform_point2(Vec2::new(local.x,local.y));
 let m=parent.matrix2;let local_matrix=local.affine().matrix2;
 let linear=match inherit{
  Inherit::Normal=>m*local_matrix,
  Inherit::OnlyTranslation=>local_matrix,
  Inherit::NoScale=>{
   let direction=m*Vec2::from_angle(local.rotation);
   let x=direction.try_normalize().unwrap_or(Vec2::X);
   let handed=if m.determinant()<0.{-1.}else{1.};
   Mat2::from_cols(x*local.scale_x,Vec2::new(-x.y,x.x)*handed*local.scale_y)
  },
  Inherit::NoRotationOrReflection=>rotation_basis(parent,inherit)*local_matrix,
 };
 Affine2::from_mat2_translation(linear,position)
}
/// Quadratic transition from free movement to full extension, with
/// continuous speed at both ends.
pub fn soft_distance(distance:f32,reach:f32,softness:f32)->f32{
 if softness<=0.||distance<=reach-softness{return distance}
 let q=(distance-(reach-softness)).clamp(0.,2.*softness);
 reach-softness+q-q*q/(4.*softness)+(distance-(reach+softness)).max(0.)
}
/// A two-link triangle preserving the actual authored lower pivot offset.
pub fn solve(r:&Runtime,rig:&RigMap,p:&mut Pose,c:&ImportedIk)->bool{
 if c.mix<=0.{return true}
 let (Some(&u),Some(&l),Some(&t))=(rig.by_id.get(&c.upper),rig.by_id.get(&c.lower),rig.by_id.get(&c.target))else{return false};
 let up=p.local[u];let lo=p.local[l];let parent=rig.parent[u].map(|i|p.world[i]).unwrap_or(Affine2::IDENTITY);
 if !parent.is_finite()||parent.matrix2.determinant().abs()<1e-8||up.scale_x<=0.||up.scale_y<=0.||lo.scale_x<=0.||rig.inherit[u]!=Inherit::Normal||rig.inherit[l]!=Inherit::Normal||(up.scale_x-up.scale_y).abs()>1e-5f32.max(1e-5*up.scale_x.abs().max(up.scale_y.abs())){return false}
 let delta=parent.inverse().transform_point2(p.world[t].translation)-Vec2::new(up.x,up.y);
 let joint=Vec2::new(lo.x*up.scale_x,lo.y*up.scale_y);let mut a=joint.length();let mut b=r.bones[l].length*lo.scale_x*up.scale_x;
 if !delta.is_finite()||a<=1e-5||b<=1e-5{return false}
 let d=delta.length();let reach=a+b;
 let mut next_up=up;let mut next_lo=lo;let mut elbow_offset=joint.y.atan2(joint.x);
 let effective=soft_distance(d,reach,c.softness);
 if c.stretch&&effective>reach{
  let factor=1.+(effective/reach-1.)*c.mix;
  next_up.scale_x*=factor;
  let stretched=Vec2::new(lo.x*next_up.scale_x,lo.y*next_up.scale_y);
  a=stretched.length();b*=factor;elbow_offset=stretched.y.atan2(stretched.x);
 }
 let distance=effective.clamp((a-b).abs()+1e-5,(a+b-1e-5).max((a-b).abs()+1e-5));
 let bend=((distance*distance-a*a-b*b)/(2.*a*b)).clamp(-1.,1.).acos()*c.bend as f32;
 let first=delta.y.atan2(delta.x)-(b*bend.sin()).atan2(a+b*bend.cos());
 let upper_angle=first-elbow_offset;
 next_up.rotation=angle_mix(up.rotation,upper_angle,c.mix);
 next_lo.rotation=angle_mix(lo.rotation,bend+elbow_offset,c.mix);
 if !next_up.valid()||!next_lo.valid(){return false}
 p.local[u]=next_up;p.local[l]=next_lo;rig.fk_imported_subtree(u,&p.local,&mut p.world);true
}

/// Evaluate an authored cubic with the source-compatible ten uniform parameter intervals.
/// The actual control values remain editable; this is interpolation, not baked keys.
pub fn valid_curve(c:[f32;4],imported:bool)->bool{
 c.iter().enumerate().all(|(i,x)|x.is_finite()&&if !imported{(0.0..=1.0).contains(x)}else if i%2==0{(-0.02..=1.02).contains(x)}else{(-10000.0..=10000.0).contains(x)})
}
pub fn curve_sample(c:[f32;4],x:f32)->f32{
 fn cubic(a:f32,b:f32,t:f32)->f32{let s=1.-t;3.*s*s*t*a+3.*s*t*t*b+t*t*t}
 if x<=0.{return 0.}if x>=1.{return 1.}let(mut px,mut py)=(0.,0.);
 for i in 1..=10 {let t=i as f32/10.;let(nx,ny)=(cubic(c[0],c[2],t),cubic(c[1],c[3],t));if x<=nx&&nx>px{return py+(ny-py)*(x-px)/(nx-px)}px=nx;py=ny;}
 1.
}
