use ply::{constraints::*,document::{self,Project,Texture},model::*};use glam::Vec2;use image::{Rgba,RgbaImage};use std::path::PathBuf;
fn main()->Result<()>{
 let dest=PathBuf::from(std::env::args().nth(1).ok_or("Pass new .ply filename")?);
 let mut p=Project::empty("Weighted path · curve anchor study",Canvas{width:320,height:220});let root=p.scene.bones[0].id.clone();
 let a=p.add_bone("Anchor A".into(),Some(root.clone()),Vec2::new(30.,60.),Vec2::new(40.,60.))?;
 let b=p.add_bone("Anchor B".into(),Some(root.clone()),Vec2::new(30.,60.),Vec2::new(40.,60.))?;
 let mut followers=vec![];for i in 0..5{let k=p.add_bone(format!("Sample {}",i+1),Some(root.clone()),Vec2::new(0.,0.),Vec2::new(8.,0.))?;
 let tex=Texture::from_rgba(RgbaImage::from_fn(20,10,|x,y|{let inside=(x as i32-10).abs()*2+(y as i32-5).abs()*4<23;Rgba([65+20*i as u8,190,180,if inside{255}else{0}])}))?;
 p.add_image(format!("Marker {}",i+1),&k,tex,Transform::at(-10.,-5.,0.),true)?;followers.push(PathFollower{bone:k,position:i as f32/4.,rotation_offset:0.});}
 let rig=p.validate()?;let pose=rig.evaluate(&p.scene,None,0.,false);
 let mut points=vec![];for (x,y,weight) in [(0.,0.,0.),(80.,-25.,0.25),(160.,25.,0.75),(250.,0.,1.)]{let pt=PathPoint::at(a.clone(),x,y);points.push(pt.with_weight(&rig,&pose,&b,weight)?);}
 p.scene.path_constraints.push(PathConstraint{id:"weighted-path".into(),name:"Weighted cubic controls".into(),closed:false,points,followers,driver:None,position:0.,translate_mix:1.,rotate_mix:1.});
 let clip=p.add_animation("Anchor travel",2.)?;let anim=p.scene.animation_mut(&clip).unwrap();anim.set_key(&b,Property::Y,0.,60.)?;anim.set_key(&b,Property::Y,1.,140.)?;anim.set_key(&b,Property::Y,2.,60.)?;
 p.synchronize_version();p.validate()?;document::save(&dest,&p,None)?;Ok(())
}
