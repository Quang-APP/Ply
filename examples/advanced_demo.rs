use ply::{document::{self,Texture},model::*,sample};
use std::path::PathBuf;
fn main()->Result<()>{
 let path=PathBuf::from(std::env::args().nth(1).ok_or("Pass a new .ply file path")?);
 let mut p=sample::courier()?;p.name="Clockwork Courier – Advanced".into();
 let helmet=p.scene.slots.iter().find(|s|s.name=="Helmet").unwrap().id.clone();
 let satchel=p.scene.slots.iter().find(|s|s.name=="Satchel").unwrap().id.clone();
 let scarf=p.scene.slots.iter().find(|s|s.name.contains("Scarf")).unwrap().id.clone();
 let helmet_att=p.scene.slot(&helmet).unwrap().attachment.clone().unwrap();
 let scarf_att=p.scene.slot(&scarf).unwrap().attachment.clone().unwrap();
 let a=p.scene.attachment(&helmet_att).unwrap();let mut img=p.textures[&a.texture].decode()?;
 // Original example artwork recoloured into a second actual attachment.
 for px in img.pixels_mut(){let [r,g,b,a]=px.0;if g>r&&g>b&&a>0{px.0=[(r as f32*1.2).min(255.)as u8,(g as f32*0.75)as u8,(b as f32*1.15).min(255.)as u8,a]}}
 let alternate=p.add_alternate(&helmet,"Violet visor".into(),Texture::from_rgba(img)?)?;
 let original_order=p.scene.slots.iter().map(|s|s.id.clone()).collect::<Vec<_>>();
 let mut front=original_order.clone();let i=front.iter().position(|id|id==&satchel).unwrap();let s=front.remove(i);front.push(s);
 let mesh=p.scene.attachment(&scarf_att).unwrap().mesh.as_ref().unwrap();
 let offsets=mesh.vertices.iter().map(|v|[v.u*6.,v.u*v.u*14.]).collect::<Vec<_>>();let zero=vec![[0.,0.];offsets.len()];
 let clip=p.scene.animations.iter().find(|a|a.name=="Wave").unwrap().id.clone();let a=p.scene.animation_mut(&clip).unwrap();
 a.set_visibility(&satchel,0.,true)?;a.set_visibility(&satchel,1.8,false)?;a.set_visibility(&satchel,2.3,true)?;
 a.set_color(&scarf,0.,[1.;4])?;a.set_color(&scarf,1.,[0.65,0.92,1.,1.])?;a.set_color(&scarf,2.4,[1.;4])?;
 a.set_attachment(&helmet,0.,Some(helmet_att.clone()))?;a.set_attachment(&helmet,0.8,Some(alternate))?;a.set_attachment(&helmet,2.1,Some(helmet_att))?;
 a.set_draw_order(0.,original_order.clone())?;a.set_draw_order(1.,front)?;a.set_draw_order(1.7,original_order)?;
 a.set_deform(&scarf_att,0.,zero.clone())?;a.set_deform(&scarf_att,1.2,offsets)?;a.set_deform(&scarf_att,2.4,zero)?;
 a.deform_tracks[0].keys[0].interpolation=Interpolation::Bezier;
 p.synchronize_version();document::save(&path,&p,None)?;Ok(())
}
