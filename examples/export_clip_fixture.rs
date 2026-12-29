use ply::{document::{self,Project,Texture},model::*,clipping::ClipWindow};use image::{Rgba,RgbaImage};use std::path::PathBuf;use glam::Vec2;
fn main()->Result<()>{
 let dest=PathBuf::from(std::env::args().nth(1).ok_or("Pass new output folder")?);
 let mut p=Project::empty("Original clipping fixture",Canvas{width:64,height:64});let root=p.scene.bones[0].id.clone();
 let mask=p.add_bone("Mask".into(),Some(root.clone()),Vec2::ZERO,Vec2::X)?;
 let tex=Texture::from_rgba(RgbaImage::from_fn(48,48,|x,y|Rgba([(x*5)as u8,(y*5)as u8,200,255])))?;
 let (slot,aid)=p.add_image("Clipped".into(),&root,tex,Transform::at(8.,8.,0.),true)?;
 p.scene.attachments.iter_mut().find(|a|a.id==aid).unwrap().mesh=Some(grid_mesh(48,48,3,3)?);
 let (outside,_)=p.add_image("Unaffected".into(),&root,Texture::from_rgba(RgbaImage::from_pixel(4,4,Rgba([0,255,0,255])))?,Transform::at(52.,52.,0.),true)?;
 p.scene.clipping.push(ClipWindow{id:"mask".into(),name:"Window".into(),bone:mask.clone(),polygon:vec![[12.,12.],[40.,12.],[40.,24.],[24.,24.],[24.,40.],[12.,40.]],start_slot:slot.clone(),end_slot:outside.clone()});
 let a=p.add_animation("Window travel",2.)?;let anim=p.scene.animation_mut(&a).unwrap();anim.set_key(&mask,Property::X,0.,0.)?;anim.set_key(&mask,Property::X,1.,8.)?;anim.set_key(&mask,Property::X,2.,8.)?;
 anim.draw_order_keys=vec![Timed{time:0.,value:vec![slot.clone(),outside.clone()]},Timed{time:1.5,value:vec![outside,slot]}];
 p.synchronize_version();let rig=p.validate()?;document::export_runtime(&dest,&p)?;
 let cache=document::RasterCache::new(&p)?;let a=p.scene.animations.first().unwrap();
 for (i,time) in [0.,0.5,1.,1.5,2.].into_iter().enumerate(){let pose=rig.evaluate(&p.scene,Some(a),time,false);document::render(&p,&rig,&pose,None,&cache)?.save(dest.join(format!("expected-{i}.png"))).map_err(|e|e.to_string())?;}
 Ok(())
}
