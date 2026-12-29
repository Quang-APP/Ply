use ply::model::*;
use std::{hint::black_box,time::Instant};
fn main()->Result<()>{
 let mut r=Runtime::empty(Canvas{width:1024,height:1024});
 for i in 0..256{
  r.bones.push(Bone{id:format!("b{i}"),name:format!("Bone {i}"),parent:if i==0{None}else{Some(format!("b{}",(i-1)/4))},rest:Transform::at(if i==0{512.}else{20.},if i==0{512.}else{0.},i as f32*0.021),length:20.});
  let sid=format!("s{i}");let aid=format!("a{i}");
  r.slots.push(Slot{id:sid.clone(),name:sid.clone(),bone:format!("b{i}"),attachment:Some(aid.clone()),visible:true,color:[1.;4]});
  r.attachments.push(Attachment{id:aid.clone(),name:aid,slot:sid,texture:"textures/fixture.png".into(),width:32,height:32,transform:Transform::at(-2.,-16.,0.),mesh:Some(grid_mesh(32,32,4,4)?)});
 }
 let mut a=Animation{id:"anim".into(),name:"Benchmark".into(),duration:1.,looping:true,tracks:vec![],events:vec![]};
 for i in 0..200{for k in 0..5{a.set_key(&format!("b{i}"),Property::Rotation,k as f32/4.,i as f32*0.021+(k as f32*0.4).sin()*0.2)?;}}
 r.animations.push(a);let rig=r.validate()?;let mut draw=DrawList::new(&r,&rig,None);let mut pose=Pose::default();
 for i in 0..100{rig.evaluate_into(&r,Some(&r.animations[0]),i as f32/100.,true,&mut pose);draw.deform(&r,&pose);}
 let n=2000;let t=Instant::now();for i in 0..n{rig.evaluate_into(&r,Some(&r.animations[0]),(i%1000)as f32/1000.,true,&mut pose);draw.deform(&r,&pose);black_box(&draw);}
 let elapsed=t.elapsed().as_secs_f64();let vertices:usize=draw.items.iter().map(|x|x.positions.len()).sum();
 println!("256 bones · 1000 scalar keys · 256 slots · {vertices} mesh vertices · {n} sampled frames");
 println!("Elapsed {:.3}s · {:.2}µs/frame · {:.0} eval+deform frames/s (CPU only, no rendering)",elapsed,elapsed*1e6/n as f64,n as f64/elapsed);
 Ok(())
}
