use ply::{document::{self,Project,Texture},model::*};
use image::{Rgba,RgbaImage};use glam::Vec2;use std::path::PathBuf;
fn main()->Result<()>{
 let dest=PathBuf::from(std::env::args().nth(1).ok_or("Pass new output directory")?);
 let mut p=Project::empty("Mesh deform fixture",Canvas{width:96,height:96});let root=p.scene.bones[0].id.clone();
 p.scene.bones[0].rest=Transform{x:20.,y:20.,rotation:0.2,scale_x:1.5,scale_y:0.8};
 let joint=p.add_bone("Second".into(),Some(root.clone()),Vec2::new(33.,29.),Vec2::new(43.,29.))?;
 let tex=Texture::from_rgba(RgbaImage::from_pixel(20,20,Rgba([140,200,255,255])))?;
 let(sid,aid)=p.add_image("Mesh".into(),&root,tex,Transform{x:2.,y:1.,rotation:0.35,scale_x:0.7,scale_y:1.3},true)?;
 let mut mesh=grid_mesh(20,20,2,2)?;let rig=p.validate()?;let pose=rig.evaluate(&p.scene,None,0.,false);let s=p.scene.slot(&sid).unwrap();let a=p.scene.attachment(&aid).unwrap();let bind=pose.slot_transform(&rig,s,a).unwrap();
 for i in [0,1,4,5,8]{bind_vertex(&mut mesh.vertices[i],bind,&rig,&pose,&[(root.clone(),0.4),(joint.clone(),0.6)])?}
 p.scene.attachments[0].mesh=Some(mesh);let clip=p.add_animation("Deform",2.)?;let rotation=p.scene.bone(&joint).unwrap().rest.rotation;let a=p.scene.animation_mut(&clip).unwrap();
 a.set_key(&joint,Property::Rotation,0.,rotation)?;a.set_key(&joint,Property::Rotation,2.,1.2)?;
 a.set_deform(&aid,0.,vec![[0.,0.];9])?;
 a.set_deform(&aid,1.,vec![[3.,-2.],[1.,2.],[0.,0.],[-2.,1.],[1.,4.],[2.,0.],[2.,1.],[-1.,5.],[4.,-1.]])?;
 a.set_deform(&aid,2.,vec![[0.,0.];9])?;
 a.deform_tracks[0].keys[0].interpolation=Interpolation::Bezier;
 a.deform_tracks[0].keys[1].interpolation=Interpolation::Step;
 p.synchronize_version();let rig=p.validate()?;document::export_runtime(&dest,&p)?;
 let mut frames=vec![];let a=p.scene.animation(&clip).unwrap();let mut draw=DrawList::new(&p.scene,&rig,None);
 for &time in &[0.,0.125,0.25,0.5,0.75,0.999,1.,1.25,1.5,1.999,2.]{
  let pose=rig.evaluate(&p.scene,Some(a),time,false);draw.deform(&p.scene,&pose);
  let items=draw.items.iter().map(|d|serde_json::json!({"slot":p.scene.slots[d.slot].id,"attachment":p.scene.attachments[d.attachment].id,"positions":d.positions.iter().map(|v|v.to_array()).collect::<Vec<_>>() })).collect::<Vec<_>>();
  frames.push(serde_json::json!({"time":time,"draw":items}));
 }
 std::fs::write(dest.join("expected-deform.json"),serde_json::to_vec_pretty(&frames).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;
 Ok(())
}
