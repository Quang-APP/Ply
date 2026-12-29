use ply::{document::{self,Project,Texture},model::*};
use image::{Rgba,RgbaImage};
use std::path::PathBuf;
fn main()->Result<()>{
 let dest=PathBuf::from(std::env::args().nth(1).ok_or("Pass new output directory")?);
 let mut p=Project::empty("Slot track fixture",Canvas{width:64,height:64});
 let root=p.scene.bones[0].id.clone();
 let tex=|c|Texture::from_rgba(RgbaImage::from_pixel(24,24,Rgba(c)));
 let (a,red)=p.add_image("Red".into(),&root,tex([255,0,0,255])?,Transform::at(8.,8.,0.),true)?;
 let (b,_)=p.add_image("Green".into(),&root,tex([0,255,0,255])?,Transform::at(16.,16.,0.),true)?;
 let blue=p.add_alternate(&a,"Blue".into(),tex([0,0,255,255])?)?;
 let clip=p.add_animation("Animated",3.)?;
 let tr=p.scene.animation_mut(&clip).unwrap();
 tr.set_visibility(&a,0.,true)?;tr.set_visibility(&a,2.5,false)?;
 tr.set_color(&a,0.,[1.;4])?;tr.set_color(&a,2.,[0.5;4])?;
 tr.color_tracks[0].keys[0].interpolation=Interpolation::Bezier;
 tr.set_attachment(&a,0.,Some(red))?;tr.set_attachment(&a,1.,Some(blue))?;tr.set_attachment(&a,2.25,None)?;
 tr.set_draw_order(0.,vec![a.clone(),b.clone()])?;tr.set_draw_order(1.5,vec![b.clone(),a.clone()])?;
 p.synchronize_version();let rig=p.validate()?;
 document::export_runtime(&dest,&p)?;
 let mut frames=vec![];let tr=p.scene.animation(&clip).unwrap();let mut draw=DrawList::new(&p.scene,&rig,None);
 for &time in &[0.,0.25,0.5,0.999,1.,1.25,1.499,1.5,1.75,2.,2.25,2.5,3.]{
  let pose=rig.evaluate(&p.scene,Some(tr),time,false);draw.deform(&p.scene,&pose);
  let order=pose.draw_order.iter().map(|i|p.scene.slots[*i].id.clone()).collect::<Vec<_>>();
  let slots=p.scene.slots.iter().enumerate().map(|(i,s)|{let q=pose.slots[i];serde_json::json!({"slot":s.id,"visible":q.visible,"color":q.color,"attachment_override":q.attachment.map(|a|a.map(|n|p.scene.attachments[n].id.clone()))})}).collect::<Vec<_>>();
  let items=draw.items.iter().map(|d|serde_json::json!({"slot":p.scene.slots[d.slot].id,"attachment":p.scene.attachments[d.attachment].id,"visible":d.visible,"color":d.color})).collect::<Vec<_>>();
  frames.push(serde_json::json!({"time":time,"order":order,"slots":slots,"draw":items}));
 }
 std::fs::write(dest.join("expected-slots.json"),serde_json::to_vec_pretty(&frames).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;
 Ok(())
}
