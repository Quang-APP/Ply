use ply::{model::*,constraints::*,clipping::ClipWindow,mixing::*,document::{self,Project,Texture,RasterCache}};
use glam::Vec2;use image::{RgbaImage,Rgba};
fn pxy(x:f32,y:f32)->PathPoint{PathPoint::at("root".into(),x,y)}
fn bone(id:&str,x:f32,y:f32)->Bone{Bone{id:id.into(),name:id.into(),parent:if id=="root"{None}else{Some("root".into())},rest:Transform::at(x,y,0.),length:10.}}
#[test]fn mixed_driver_path_clip_skin_order_and_restore(){
 let mut r=Runtime::empty(Canvas{width:64,height:64});r.bones=vec![bone("root",0.,0.),bone("driver",0.,0.),bone("carrier",0.,0.),bone("mask",0.,0.)];
 let mut p=Project::empty("Combined v3",r.canvas);p.scene=r;
 let (slot,aid)=p.add_image("Carrier".into(),"carrier",Texture::from_rgba(RgbaImage::from_pixel(12,12,Rgba([255,0,0,255]))).unwrap(),Transform::default(),true).unwrap();
 let alternate=p.add_alternate(&slot,"Green".into(),Texture::from_rgba(RgbaImage::from_pixel(12,12,Rgba([0,255,0,255]))).unwrap()).unwrap();
 let(other,_)=p.add_image("Other".into(),"root",Texture::from_rgba(RgbaImage::from_pixel(4,4,Rgba([0,0,255,255]))).unwrap(),Transform::at(55.,55.,0.),true).unwrap();
 let skin=p.add_skin("Green");p.scene.skins[0].slots.insert(slot.clone(),alternate.clone());
 p.scene.skin_sets.push(SkinSet{id:"set".into(),name:"Set".into(),skins:vec![skin]});p.scene.default_skin_set=Some("set".into());
 p.scene.path_constraints.push(PathConstraint{id:"path".into(),name:"Travel".into(),closed:false,points:vec![pxy(10.,20.),pxy(20.,20.),pxy(40.,20.),pxy(50.,20.)],followers:vec![PathFollower{bone:"carrier".into(),position:0.,rotation_offset:0.}],driver:Some("driver".into()),position:0.,translate_mix:1.,rotate_mix:1.});
 p.scene.clipping.push(ClipWindow{id:"mask".into(),name:"Window".into(),bone:"mask".into(),polygon:vec![[32.,20.],[40.,20.],[40.,32.],[32.,32.]],start_slot:slot.clone(),end_slot:other.clone()});
 let base=p.add_animation("Base",1.).unwrap();let add=p.add_animation("Add",1.).unwrap();
 p.scene.animation_mut(&base).unwrap().set_key("driver",Property::X,0.,0.25).unwrap();
 p.scene.animation_mut(&add).unwrap().set_key("driver",Property::X,0.,0.5).unwrap();
 p.scene.animation_mut(&base).unwrap().draw_order_keys=vec![Timed{time:0.,value:vec![slot.clone(),other.clone()]},Timed{time:0.75,value:vec![other.clone(),slot.clone()]}];
 let mut overlay=MixLayer::clip(add);overlay.mode=MixMode::Additive;overlay.weight=0.5;overlay.mask=Some(vec!["driver".into()]);
 p.scene.mixes.push(MixPreset{id:"mix".into(),name:"Mix".into(),duration:1.,looping:false,layers:vec![MixLayer::clip(base),overlay]});
 p.synchronize_version();assert_eq!(p.scene.version,3);let rig=p.validate().unwrap();
 let export=std::env::var_os("PLY_CROSS_FIXTURE_OUT").map(std::path::PathBuf::from);if let Some(dir)=&export{document::export_runtime(dir,&p).unwrap();}
 let m=&p.scene.mixes[0];let plan=MixPlan::new(&p.scene,&rig,m).unwrap();let mut scratch=MixScratch::default();let mut pose=Pose::default();let mut draw=DrawList::new(&p.scene,&rig,None);let cache=RasterCache::new(&p).unwrap();
 plan.evaluate_into(&p.scene,&rig,m,0.25,false,&mut pose,&mut scratch);assert!((pose.local[1].x-0.5).abs()<1e-6);assert!(pose.world[2].translation.distance(Vec2::new(30.,20.))<0.01);assert_eq!(pose.skipped_constraints,0);
 draw.deform(&p.scene,&pose);assert_eq!(p.scene.attachments[draw.items[0].attachment].id,alternate);assert!(draw.items[0].clipped.active);
 let image=document::render_draw(&p,&draw,&cache).unwrap();if let Some(dir)=&export{image.save(dir.join("expected-0.png")).unwrap();}assert_eq!(image.get_pixel(31,21).0,[0,0,0,0]);assert_eq!(image.get_pixel(33,21).0,[0,255,0,255]);assert_eq!(image.get_pixel(55,55).0,[0,0,0,0]);
 // Layered draw order reverses window range; no clipping or stale alternate geometry.
 plan.evaluate_into(&p.scene,&rig,m,0.9,false,&mut pose,&mut scratch);draw.deform(&p.scene,&pose);
 assert_eq!(p.scene.attachments[draw.items[1].attachment].id,alternate);assert!(!draw.items[1].clipped.active);let image=document::render_draw(&p,&draw,&cache).unwrap();if let Some(dir)=&export{image.save(dir.join("expected-1.png")).unwrap();}assert_eq!(image.get_pixel(31,21).0,[0,255,0,255]);assert_eq!(image.get_pixel(55,55).0,[0,0,255,255]);
 assert_ne!(aid,alternate);assert_eq!(serde_json::from_slice::<Project>(&serde_json::to_vec(&p).unwrap()).unwrap(),p);
 // Switch back to ordinary clip: solve once after base clip, no prior additive residue.
 rig.evaluate_into(&p.scene,p.scene.animations.first(),0.25,false,&mut pose);close_vec(pose.world[2].translation,Vec2::new(20.,20.));assert_eq!(pose.skipped_constraints,0);
}
fn close_vec(a:Vec2,b:Vec2){assert!(a.distance(b)<0.02,"{a:?} != {b:?}")}
