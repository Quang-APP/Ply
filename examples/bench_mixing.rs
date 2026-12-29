use ply::{mixing::*,model::*};
use std::time::Instant;
fn main(){
 let mut r=Runtime::empty(Canvas::default());
 for i in 0..256{r.bones.push(Bone{id:format!("b{i}"),name:format!("B{i}"),parent:None,rest:Transform::default(),length:5.});}
 for i in 0..4{let mut a=Animation::new(format!("a{i}"),format!("A{i}"),2.);
  for (j,b) in r.bones.iter().enumerate(){let mut tr=Track{bone:b.id.clone(),property:Property::Rotation,keys:vec![]};for k in 0..4{tr.keys.push(Key::new(k as f32*0.5,((i+j+k) as f32*0.23).sin()));}a.tracks.push(tr);}
  r.animations.push(a);
 }
 let points=vec![DirectionPoint{animation:"a0".into(),x:-1.,y:0.},DirectionPoint{animation:"a1".into(),x:1.,y:0.},DirectionPoint{animation:"a2".into(),x:0.,y:-1.},DirectionPoint{animation:"a3".into(),x:0.,y:1.}];
 let mut layer=MixLayer::clip("a0".into());layer.source=MixSource::Directional{points,x:0.3,y:0.6};
 let mut add=MixLayer::clip("a1".into());add.mode=MixMode::Additive;add.weight=0.4;
 r.mixes.push(MixPreset{id:"mix".into(),name:"Mix".into(),duration:2.,looping:true,layers:vec![layer,add]});r.synchronize_version();
 let rig=r.validate().unwrap();let mix=&r.mixes[0];let plan=MixPlan::new(&r,&rig,mix).unwrap();
 let mut pose=Pose::default();let mut scratch=MixScratch::default();
 for i in 0..100{plan.evaluate_into(&r,&rig,mix,i as f32*0.02,true,&mut pose,&mut scratch);}
 let n=10000;let started=Instant::now();for i in 0..n{plan.evaluate_into(&r,&rig,mix,i as f32*0.002,true,&mut pose,&mut scratch);std::hint::black_box(&pose);}
 println!("256 bones, 4096 scalar keys, 4-source directional + additive: {:.3} us/evaluation ({} samples)",started.elapsed().as_secs_f64()*1e6/n as f64,n);
}
