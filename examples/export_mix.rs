#![allow(dead_code)]
// Uses the exact deterministic test fixture; all images are original plain colors.
include!("../tests/mixing.rs");
fn main(){
 let dest=std::path::PathBuf::from(std::env::args().nth(1).expect("new folder"));
 let mut p=Project::empty("Mix Parity",Canvas{width:16,height:16});p.scene=fixture();
 let r=&mut p.scene;
 // Weighted and unweighted mesh vertices exercise additive deformation.
 let rig=r.validate().unwrap();let rest=rig.evaluate(r,None,0.,false);
 let attachment_world=rest.world[1];let mesh=r.attachments[0].mesh.as_mut().unwrap();
 bind_vertex(&mut mesh.vertices[0],attachment_world,&rig,&rest,&[("root".into(),0.4),("hand".into(),0.6)]).unwrap();
 r.animations[0].set_deform("base",0.,vec![[0.,0.];4]).unwrap();
 r.animations[0].set_deform("base",2.,vec![[5.,-2.];4]).unwrap();
 r.animations[1].set_deform("base",0.,vec![[2.,3.];4]).unwrap();
 r.animations[2].set_deform("base",0.,vec![[4.,1.];4]).unwrap();
 r.animations[0].events.push(Event{time:0.5,name:"step".into(),value:"base".into()});
 r.animations[1].events.push(Event{time:1.,name:"action".into(),value:"overlay".into()});
 r.animations[2].events.push(Event{time:0.75,name:"aim".into(),value:"additive".into()});
 r.animations[0].set_draw_order(0.,vec!["hat".into(),"shirt".into()]).unwrap();
 let mut direction=MixLayer::clip("base-clip".into());
 direction.source=MixSource::Directional{points:vec![DirectionPoint{animation:"base-clip".into(),x:-1.,y:0.},DirectionPoint{animation:"overlay".into(),x:1.,y:0.},DirectionPoint{animation:"additive".into(),x:0.,y:1.}],x:0.,y:0.};
 r.mixes.push(MixPreset{id:"direction".into(),name:"Direction".into(),duration:2.,looping:true,layers:vec![direction]});
 let mut cross=MixLayer::clip("overlay".into());cross.start=0.5;cross.fade_in=1.;cross.fade_out=0.5;cross.end=Some(2.);
 r.mixes.push(MixPreset{id:"transition".into(),name:"Transition".into(),duration:3.,looping:false,layers:vec![MixLayer::clip("base-clip".into()),cross]});
 for (i,a) in r.attachments.iter().enumerate(){let img=image::RgbaImage::from_pixel(16,16,image::Rgba([40+i as u8*35,120,220,255]));p.textures.insert(a.texture.clone(),Texture::from_rgba(img).unwrap());}
 p.synchronize_version();let rig=p.validate().unwrap();let r=&p.scene;
 let mut samples=Vec::new();
 for m in &r.mixes{let plan=MixPlan::new(r,&rig,m).unwrap();let mut pose=Pose::default();let mut scratch=MixScratch::default();
  for time in [0.,0.15,0.5,0.85,1.0,1.4,1.8,m.duration].into_iter().filter(|t|*t<=m.duration){
   plan.evaluate_into(r,&rig,m,time,false,&mut pose,&mut scratch);
   let mut draw=DrawList::new(r,&rig,None);draw.deform(r,&pose);
   let bones:std::collections::BTreeMap<_,_>=r.bones.iter().zip(&pose.world).map(|(b,v)|(&b.id,[v.matrix2.x_axis.x,v.matrix2.x_axis.y,v.matrix2.y_axis.x,v.matrix2.y_axis.y,v.translation.x,v.translation.y])).collect();
   let slots:Vec<_>=r.slots.iter().enumerate().map(|(i,s)|{let a=draw.items.iter().find(|d|d.slot==i).map(|d|r.attachments[d.attachment].id.as_str()).unwrap_or("");serde_json::json!({"id":s.id,"color":pose.slots[i].color,"visible":pose.slots[i].visible,"attachment":a})}).collect();
   let order:Vec<_>=pose.draw_order.iter().map(|&i|&r.slots[i].id).collect();
   let (verts,_,_)=pose.vertices(&rig,&r.slots[0],&r.attachments[0]).unwrap();let vertices=verts.iter().map(|v|v.to_array()).collect::<Vec<_>>();
   samples.push(serde_json::json!({"mix":m.id,"time":time,"bones":bones,"slots":slots,"order":order,"vertices":vertices}));
  }
 }
 document::export_runtime(&dest,&p).unwrap();
 std::fs::write(dest.join("expected.json"),serde_json::to_vec_pretty(&samples).unwrap()).unwrap();
 document::save(&dest.with_extension("ply"),&p,None).unwrap();
 println!("{} Rust pose samples",samples.len());
}
