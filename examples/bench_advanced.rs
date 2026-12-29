//! Repeatable CPU-only steady-state playback/cache benchmark (no GPU draw/FPS claim).
use glam::Vec2;
use ply::model::*;
use std::{alloc::{GlobalAlloc,Layout,System},hint::black_box,sync::atomic::{AtomicBool,AtomicUsize,Ordering},time::Instant};
struct Counted;
static TRACK:AtomicBool=AtomicBool::new(false);
static CALLS:AtomicUsize=AtomicUsize::new(0);
static BYTES:AtomicUsize=AtomicUsize::new(0);
fn count(n:usize){if TRACK.load(Ordering::Relaxed){CALLS.fetch_add(1,Ordering::Relaxed);BYTES.fetch_add(n,Ordering::Relaxed);}}
unsafe impl GlobalAlloc for Counted {
 unsafe fn alloc(&self,l:Layout)->*mut u8{count(l.size());unsafe{System.alloc(l)}}
 unsafe fn alloc_zeroed(&self,l:Layout)->*mut u8{count(l.size());unsafe{System.alloc_zeroed(l)}}
 unsafe fn realloc(&self,p:*mut u8,l:Layout,n:usize)->*mut u8{count(n);unsafe{System.realloc(p,l,n)}}
 unsafe fn dealloc(&self,p:*mut u8,l:Layout){unsafe{System.dealloc(p,l)}}
}
#[global_allocator]static GLOBAL:Counted=Counted;
fn main()->Result<()>{
 let mut r=Runtime::empty(Canvas{width:1024,height:1024});
 for i in 0..256{
  r.bones.push(Bone{id:format!("b{i}"),name:format!("Bone {i}"),parent:if i==0{None}else{Some(format!("b{}",(i-1)/4))},rest:Transform::at(if i==0{512.}else{20.},if i==0{512.}else{0.},i as f32*0.021),length:20.});
  let sid=format!("s{i}");let aid=format!("a{i}");
  r.slots.push(Slot{id:sid.clone(),name:sid.clone(),bone:format!("b{i}"),attachment:Some(aid.clone()),visible:true,color:[1.;4]});
  r.attachments.push(Attachment{id:aid.clone(),name:aid,slot:sid,texture:"textures/fixture.png".into(),width:32,height:32,transform:Transform::at(-2.,-16.,0.),mesh:Some(grid_mesh(32,32,4,4)?)});
 }
 let rig=r.validate()?;
 // Mixed bind-consistent weighted/unweighted vertices, with two influences for
 // non-root slots. Alternate meshes are independently prepared in DrawList.
 for i in 0..256 {
  let a=&mut r.attachments[i];let rest_attachment=rig.bind_world[i]*a.transform.affine();
  if let Some(mesh)=a.mesh.as_mut(){for (j,v) in mesh.vertices.iter_mut().enumerate(){if j%2==0{
   let world=rest_attachment.transform_point2(Vec2::new(v.x,v.y));
   let parent=rig.parent[i].unwrap_or(i);let x=rig.bind_world[i].inverse().transform_point2(world);v.weights=if parent==i{vec![Weight{bone:format!("b{i}"),weight:1.,x:x.x,y:x.y}]}else{let y=rig.bind_world[parent].inverse().transform_point2(world);vec![Weight{bone:format!("b{i}"),weight:0.6,x:x.x,y:x.y},Weight{bone:format!("b{parent}"),weight:0.4,x:y.x,y:y.y}]};
  }}}
 }
 for i in (0..256).step_by(4){let mut alternate=r.attachments[i].clone();alternate.id=format!("alt{i}");alternate.name=alternate.id.clone();r.attachments.push(alternate);}
 let mut a=Animation::new("anim".into(),"Advanced Benchmark".into(),1.);
 for i in 0..200{for k in 0..5{a.set_key(&format!("b{i}"),Property::Rotation,k as f32/4.,i as f32*0.021+(k as f32*0.4).sin()*0.2)?;}}
 for i in (0..256).step_by(2){let s=format!("s{i}");a.set_visibility(&s,0.,true)?;a.set_visibility(&s,0.65,false)?;a.set_visibility(&s,0.9,true)?;a.set_color(&s,0.,[1.;4])?;a.set_color(&s,0.5,[0.6,0.8,0.9,1.])?;a.set_color(&s,1.,[1.;4])?;}
 for i in (0..256).step_by(4){let s=format!("s{i}");let a_id=format!("a{i}");a.set_attachment(&s,0.,Some(a_id.clone()))?;a.set_attachment(&s,0.4,Some(format!("alt{i}")))?;a.set_attachment(&s,0.8,None)?;a.set_attachment(&s,0.9,Some(a_id.clone()))?;a.set_deform(&a_id,0.,vec![[0.,0.];25])?;a.set_deform(&a_id,0.5,(0..25).map(|j|[j as f32*0.03,-0.5]).collect())?;a.set_deform(&a_id,1.,vec![[0.,0.];25])?;}
 a.set_draw_order(0.,r.slots.iter().map(|s|s.id.clone()).collect())?;a.set_draw_order(0.5,r.slots.iter().rev().map(|s|s.id.clone()).collect())?;
 r.animations.push(a);r.synchronize_version();let rig=r.validate()?;let mut draw=DrawList::new(&r,&rig,None);let mut pose=Pose::default();let animation=&r.animations[0];
 for i in 0..256{rig.evaluate_into(&r,Some(animation),i as f32/256.,true,&mut pose);draw.deform(&r,&pose);}
 let capacity=pose.deforms.iter().map(Vec::capacity).sum::<usize>();let n=2000;let start=Instant::now();TRACK.store(true,Ordering::Relaxed);
 for i in 0..n{rig.evaluate_into(&r,Some(animation),(i%1000)as f32/1000.,true,&mut pose);draw.deform(&r,&pose);black_box(&draw);}
 TRACK.store(false,Ordering::Relaxed);let secs=start.elapsed().as_secs_f64();let calls=CALLS.load(Ordering::Relaxed);let bytes=BYTES.load(Ordering::Relaxed);
 println!("256 bones · 1000 scalar keys · 256 slots · 64 alternate meshes · mixed weighted 6400+1600 vertices · 128 color/visibility + 64 attachment/deform tracks · 2000 samples");
 println!("Steady CPU time {:.2} µs/sample · {} heap allocation/reallocation calls · {} allocated bytes · deform capacity {}→{} vertices",secs*1e6/n as f64,calls,bytes,capacity,pose.deforms.iter().map(Vec::capacity).sum::<usize>());
 assert_eq!(pose.deforms.iter().map(Vec::capacity).sum::<usize>(),capacity);assert_eq!(calls,0,"steady playback must reuse warmed buffers");Ok(())
}
