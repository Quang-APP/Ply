//! Animated polygon windows. Texture coordinates follow the clipped edges.
//! Geometry is kept separate from editable mesh data; raster and UI use the
//! same clipped triangles. The last eligible window wins for a slot.
use crate::model::{Id,Result,Runtime,RigMap,Pose};
use glam::Vec2;
use serde::{Deserialize,Serialize};
use std::collections::HashSet;
const MAX_CLIPS:usize=64;
const MAX_POINTS:usize=64;
const MAX_OUTPUT_VERTICES:usize=1_200_000;
#[derive(Clone,Debug,PartialEq,Serialize,Deserialize)]
pub struct ClipWindow{
 pub id:Id,pub name:String,pub bone:Id,pub polygon:Vec<[f32;2]>,pub start_slot:Id,pub end_slot:Id,
}
pub(crate) fn validate(r:&Runtime,rig:&RigMap)->Result<()>{
 if r.clipping.len()>MAX_CLIPS{return Err("Too many clipping windows.".into())}
 let mut ids:HashSet<&str>=r.constraints.iter().map(|c|c.id.as_str()).chain(r.live_ik.iter().map(|c|c.id.as_str())).chain(r.transform_constraints.iter().map(|c|c.id.as_str())).chain(r.path_constraints.iter().map(|c|c.id.as_str())).collect();let mut max_ears=0usize;
 for c in &r.clipping{
  if c.id.is_empty()||c.id.len()>128||c.id.chars().any(char::is_control)||!ids.insert(c.id.as_str())||!rig.by_id.contains_key(&c.bone)||!rig.slot_by_id.contains_key(&c.start_slot)||!rig.slot_by_id.contains_key(&c.end_slot)||!(3..=MAX_POINTS).contains(&c.polygon.len()){return Err("Invalid clipping window.".into())}
  let points:Vec<_>=c.polygon.iter().map(|&p|Vec2::from_array(p)).collect();crate::mesh_edit::triangulate_outline(&points)?;
  max_ears=max_ears.max(points.len()-2);
 }
 let tris=r.attachments.iter().map(|a|a.mesh.as_ref().map_or(2,|m|m.triangles.len()/3)).sum::<usize>();
 if tris.saturating_mul(max_ears).saturating_mul(6)>MAX_OUTPUT_VERTICES{return Err("Clipping geometry exceeds the supported work budget. Simplify the window or meshes.".into())}
 Ok(())
}
#[derive(Clone,Copy,Debug,Default)]
struct ClipVertex{position:Vec2,uv:Vec2}
#[derive(Clone,Debug,Default)]
pub struct ClipGeometry{pub active:bool,pub positions:Vec<Vec2>,pub uv:Vec<Vec2>,pub indices:Vec<u32>}
impl ClipGeometry{
 pub fn geometry<'a>(&'a self,p:&'a [Vec2],uv:&'a [Vec2],indices:&'a [u32])->(&'a [Vec2],&'a [Vec2],&'a [u32]){if self.active{(&self.positions,&self.uv,&self.indices)}else{(p,uv,indices)}}
 fn clear(&mut self){self.positions.clear();self.uv.clear();self.indices.clear();}
}
#[derive(Clone,Debug)]
pub(crate) struct PreparedClip{bone:usize,start:usize,end:usize,points:Vec<Vec2>,triangles:Vec<u32>,pub world:Vec<[Vec2;3]>}
impl PreparedClip{
 pub fn new(c:&ClipWindow,rig:&RigMap)->Option<Self>{
  let bone=*rig.by_id.get(&c.bone)?;let start=*rig.slot_by_id.get(&c.start_slot)?;let end=*rig.slot_by_id.get(&c.end_slot)?;
  let points=c.polygon.iter().map(|&p|Vec2::from_array(p)).collect::<Vec<_>>();let triangles=crate::mesh_edit::triangulate_outline(&points).ok()?;
  Some(Self{bone,start,end,points,world:Vec::with_capacity(triangles.len()/3),triangles})
 }
 pub fn update(&mut self,p:&Pose){self.world.clear();let m=p.world[self.bone];if !m.is_finite()||m.matrix2.determinant().abs()<1e-8{return}
  for tri in self.triangles.chunks_exact(3){let mut q=[m.transform_point2(self.points[tri[0]as usize]),m.transform_point2(self.points[tri[1]as usize]),m.transform_point2(self.points[tri[2]as usize])];
   let area=(q[1]-q[0]).perp_dot(q[2]-q[0]);if !area.is_finite()||area.abs()<1e-8{continue}if area<0.{q.swap(1,2)}self.world.push(q);}
 }
 pub fn covers(&self,ranks:&[usize],slot:usize)->bool{ranks[self.start]<=ranks[slot]&&ranks[slot]<=ranks[self.end]}
}
fn intersect(triangle:[ClipVertex;3],mask:[Vec2;3],out:&mut ClipGeometry)->bool{
 let mut a=[ClipVertex::default();8];let mut b=[ClipVertex::default();8];a[..3].copy_from_slice(&triangle);let mut n=3;
 // Intersect subject triangle against each oriented half plane; at most six vertices.
 for e in 0..3{
  let start=mask[e];let edge=mask[(e+1)%3]-start;
  if n==0{return true}let mut count=0;
  let mut prev=a[n-1];let mut d0=edge.perp_dot(prev.position-start);
  for &cur in &a[..n]{let d1=edge.perp_dot(cur.position-start);
   if (d0>=0.)!=(d1>=0.){let t=(d0/(d0-d1)).clamp(0.,1.);b[count]=ClipVertex{position:prev.position.lerp(cur.position,t),uv:prev.uv.lerp(cur.uv,t)};count+=1;}
   if d1>=0.{b[count]=cur;count+=1;}
   prev=cur;d0=d1;
  }
  std::mem::swap(&mut a,&mut b);n=count;
 }
 if n<3{return true}
 if out.positions.len()+n>MAX_OUTPUT_VERTICES{return false}
 let base=out.positions.len()as u32;
 for v in &a[..n]{out.positions.push(v.position);out.uv.push(v.uv);}
 for j in 1..n-1{if (a[j].position-a[0].position).perp_dot(a[j+1].position-a[0].position).abs()>1e-8{out.indices.extend([base,base+j as u32,base+j as u32+1]);}}
 true
}
pub(crate) fn clip_geometry(p:&[Vec2],uv:&[Vec2],indices:&[u32],clip:&PreparedClip,out:&mut ClipGeometry){
 out.active=true;out.clear();
 for t in indices.chunks_exact(3){let mut tri=[ClipVertex::default();3];let mut min=Vec2::splat(f32::INFINITY);let mut max=Vec2::splat(f32::NEG_INFINITY);
  for i in 0..3{let j=t[i]as usize;tri[i]=ClipVertex{position:p[j],uv:uv[j]};min=min.min(p[j]);max=max.max(p[j]);}
  if !min.is_finite()||!max.is_finite(){continue}
  for &mask in &clip.world{
   let lo=mask[0].min(mask[1]).min(mask[2]);let hi=mask[0].max(mask[1]).max(mask[2]);if (max.cmplt(lo)|hi.cmplt(min)).any(){continue}
   if !intersect(tri,mask,out){out.clear();return}
  }
 }
}
