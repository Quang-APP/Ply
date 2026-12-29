use ply::{constraints::LiveIk,document::{self,Project,Texture},model::*};use image::{Rgba,RgbaImage};use std::path::PathBuf;use glam::Vec2;
fn main()->Result<()>{
 let project=PathBuf::from(std::env::args().nth(1).ok_or("Pass new project path")?);let dest=PathBuf::from(std::env::args().nth(2).ok_or("Pass export dir")?);
 let mut p=Project::empty("Live IK · linkage and indicator",Canvas{width:320,height:240});let root=p.scene.bones[0].id.clone();
 let upper=p.add_bone("Upper linkage".into(),Some(root.clone()),Vec2::new(55.,65.),Vec2::new(115.,65.))?;
 let lower=p.add_bone("Lower linkage".into(),Some(upper.clone()),Vec2::new(115.,65.),Vec2::new(165.,65.))?;
 let target=p.add_bone("Linkage target".into(),Some(root.clone()),Vec2::new(155.,95.),Vec2::new(159.,95.))?;
 let single=p.add_bone("Indicator".into(),Some(root.clone()),Vec2::new(80.,180.),Vec2::new(120.,180.))?;
 let single_target=p.add_bone("Indicator target".into(),Some(root.clone()),Vec2::new(140.,165.),Vec2::new(144.,165.))?;
 let make=|w,h,c|Texture::from_rgba(RgbaImage::from_pixel(w,h,Rgba(c)));
 p.add_image("Upper linkage".into(),&upper,make(60,12,[56,156,204,255])?,Transform::at(0.,-6.,0.),true)?;
 p.add_image("Lower linkage".into(),&lower,make(50,12,[255,179,80,255])?,Transform::at(0.,-6.,0.),true)?;
 p.add_image("Indicator".into(),&single,make(40,8,[110,211,139,255])?,Transform::at(0.,-4.,0.),true)?;
 p.scene.live_ik=vec![LiveIk{id:"linkage".into(),name:"Linkage".into(),upper:upper.clone(),lower:Some(lower.clone()),target:target.clone(),mix:1.,bend:1,stretch:true,max_stretch:1.5},LiveIk{id:"indicator".into(),name:"Indicator".into(),upper:single.clone(),lower:None,target:single_target.clone(),mix:1.,bend:1,stretch:true,max_stretch:2.}];
 let id=p.add_animation("Travel",2.)?;let a=p.scene.animation_mut(&id).unwrap();
 for (t,x,y) in [(0.,155.,95.),(1.,205.,65.),(2.,125.,110.)]{a.set_key(&target,Property::X,t,x)?;a.set_key(&target,Property::Y,t,y)?;}
 for (t,x,y) in [(0.,140.,165.),(1.,160.,180.),(2.,110.,150.)]{a.set_key(&single_target,Property::X,t,x)?;a.set_key(&single_target,Property::Y,t,y)?;}
 p.synchronize_version();p.validate()?;document::save(&project,&p,None)?;
 document::export_runtime(&dest,&p)?;
 let rig=p.validate()?;let a=p.scene.animations.first().unwrap();let mut draw=DrawList::new(&p.scene,&rig,None);let mut frames=vec![];
 for i in 0..=12{let time=i as f32/6.;let pose=rig.evaluate(&p.scene,Some(a),time,false);draw.deform(&p.scene,&pose);assert_eq!(pose.skipped_constraints,0);
 let bones:std::collections::BTreeMap<_,_>=p.scene.bones.iter().zip(&pose.world).map(|(b,m)|(&b.id,m.to_cols_array())).collect();
 let attachments:std::collections::BTreeMap<_,_>=draw.items.iter().map(|d|(&p.scene.attachments[d.attachment].id,d.positions.iter().map(|v|v.to_array()).collect::<Vec<_>>())).collect();
 frames.push(serde_json::json!({"animation":a.id,"time":time,"bones":bones,"attachments":attachments}));}
 std::fs::write(dest.join("expected-poses.json"),serde_json::to_vec_pretty(&frames).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;
 std::fs::write(dest.join("control-ids.json"),serde_json::to_vec_pretty(&serde_json::json!({"target":target,"upper":upper,"lower":lower,"single":single,"single_target":single_target})).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;
 Ok(())
}
