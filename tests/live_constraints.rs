use ply::{model::*,constraints::*};
use glam::Vec2;
fn bone(id:&str,parent:Option<&str>,x:f32,y:f32)->Bone{Bone{id:id.into(),name:id.into(),parent:parent.map(str::to_owned),rest:Transform::at(x,y,0.),length:10.}}
fn close(a:Vec2,b:Vec2){assert!(a.distance(b)<0.002,"{:?} != {:?}",a,b);}
fn point(bone:&str,x:f32,y:f32)->PathPoint{PathPoint::at(bone.into(),x,y)}
fn follower(bone:&str,position:f32)->PathFollower{PathFollower{bone:bone.into(),position,rotation_offset:0.}}
fn line_scene()->Runtime{
 let mut r=Runtime::empty(Canvas::default());
 r.bones=vec![bone("root",None,0.,0.),bone("anchor",Some("root"),10.,20.),bone("driver",Some("root"),0.,0.),bone("carrier",Some("root"),0.,0.),bone("carrier2",Some("root"),0.,0.)];
 r.path_constraints.push(PathConstraint{id:"path".into(),name:"Belt".into(),closed:false,points:vec![point("anchor",0.,0.),point("anchor",30.,0.),point("anchor",60.,0.),point("anchor",90.,0.)],followers:vec![follower("carrier",0.25),follower("carrier2",0.75)],driver:Some("driver".into()),position:0.,translate_mix:1.,rotate_mix:1.});
 r.synchronize_version();r
}
#[test]fn path_linear_open_driven_and_dynamic(){
 let mut r=line_scene();let rig=r.validate().unwrap();let p=rig.evaluate(&r,None,0.,false);
 close(p.world[3].translation,Vec2::new(32.5,20.));close(p.world[4].translation,Vec2::new(77.5,20.));
 let mut a=Animation::new("travel".into(),"Travel".into(),1.);a.tracks.push(Track{bone:"driver".into(),property:Property::X,keys:vec![Key::new(0.,0.),Key::new(1.,0.5)]});r.animations.push(a);
 let rig=r.validate().unwrap();let mut p=Pose::default();rig.evaluate_into(&r,r.animations.first(),1.,false,&mut p);
 close(p.world[3].translation,Vec2::new(77.5,20.));close(p.world[4].translation,Vec2::new(100.,20.));assert_eq!(p.skipped_constraints,0);
 r.bones[1].rest.rotation=std::f32::consts::FRAC_PI_2;let rig=r.validate().unwrap();rig.evaluate_into(&r,None,0.,false,&mut p);
 close(p.world[3].translation,Vec2::new(10.,42.5));assert!((p.world[3].matrix2.x_axis.angle_to(Vec2::Y)).abs()<0.002);
}
#[test]fn closed_path_wrap_and_tangent(){
 let mut r=line_scene();let c=&mut r.path_constraints[0];c.points=vec![point("anchor",0.,0.),point("anchor",30.,0.),point("anchor",60.,0.),point("anchor",90.,0.),point("anchor",60.,0.),point("anchor",30.,0.),point("anchor",0.,0.)];c.closed=true;c.followers[0].position=1.25;
 let rig=r.validate().unwrap();let p=rig.evaluate(&r,None,0.,false);close(p.world[3].translation,Vec2::new(55.,20.));close(p.world[4].translation,Vec2::new(55.,20.));assert!(p.world[3].matrix2.x_axis.x>0.999&&p.world[4].matrix2.x_axis.x< -0.999);
}
#[test]fn transform_world_target_offset_and_mix(){
 let mut r=Runtime::empty(Canvas::default());r.bones=vec![bone("root",None,50.,80.),bone("driver",Some("root"),30.,40.),bone("output",None,0.,0.)];
 r.bones[1].rest.rotation=std::f32::consts::FRAC_PI_2;r.bones[1].rest.scale_x=2.;r.bones[1].rest.scale_y=3.;
 r.transform_constraints.push(TransformConstraint{id:"link".into(),name:"Link".into(),bone:"output".into(),target:"driver".into(),translate_mix:0.5,rotate_mix:0.5,scale_mix:1.,offset:Transform::at(10.,5.,0.)});
 r.synchronize_version();let rig=r.validate().unwrap();let p=rig.evaluate(&r,None,0.,false);
 close(p.world[2].translation,Vec2::new(32.5,70.));assert!((p.local[2].rotation-std::f32::consts::FRAC_PI_4).abs()<1e-5);assert!((p.local[2].scale_x-2.).abs()<1e-5&& (p.local[2].scale_y-3.).abs()<1e-5);
 let json=serde_json::to_string(&r).unwrap();let restored:Runtime=serde_json::from_str(&json).unwrap();assert_eq!(r,restored);assert_eq!(restored.version,CONSTRAINT_VERSION);
}
#[test]fn malformed_dependencies_and_legacy_schema_rejected(){
 let mut r=line_scene();r.version=2;assert!(r.validate().is_err());r.synchronize_version();
 r.path_constraints[0].points[0].bone="carrier".into();assert!(r.validate().is_err());
 r.path_constraints[0].points[0].bone="anchor".into();r.path_constraints[0].followers[1].bone="carrier".into();assert!(r.validate().is_err());
 let mut r=line_scene();r.path_constraints[0].closed=true;assert!(r.validate().is_err());
 r.path_constraints.clear();r.synchronize_version();assert_eq!(r.version,1);assert!(!serde_json::to_string(&r).unwrap().contains("path_constraints"));
}
#[test] fn clipping_concave_window_reversed_order_and_texture_uv(){
 use ply::{document::{self,Project,Texture,RasterCache},clipping::ClipWindow};use image::{Rgba,RgbaImage};
 let mut p=Project::empty("Clip",Canvas{width:64,height:64});let root=p.scene.bones[0].id.clone();
 let m=p.add_bone("Window".into(),Some(root.clone()),Vec2::ZERO,Vec2::X).unwrap();
 // A gradient makes UV interpolation across new edges independently testable.
 let tex=Texture::from_rgba(RgbaImage::from_fn(48,48,|x,y|Rgba([(x*5)as u8,(y*5)as u8,200,255]))).unwrap();
 let (slot,_)=p.add_image("Clipped".into(),&root,tex,Transform::at(8.,8.,0.),true).unwrap();
 let (outside,_)=p.add_image("Unaffected".into(),&root,Texture::from_rgba(RgbaImage::from_pixel(4,4,Rgba([0,255,0,255]))).unwrap(),Transform::at(52.,52.,0.),true).unwrap();
 p.scene.clipping.push(ClipWindow{id:"mask".into(),name:"Window".into(),bone:m.clone(),polygon:vec![[12.,12.],[40.,12.],[40.,24.],[24.,24.],[24.,40.],[12.,40.]],start_slot:slot.clone(),end_slot:slot.clone()});
 p.synchronize_version();let rig=p.validate().unwrap();let pose=rig.evaluate(&p.scene,None,0.,false);let cache=RasterCache::new(&p).unwrap();let im=document::render(&p,&rig,&pose,None,&cache).unwrap();
 assert_eq!(im.get_pixel(16,16).0,[40,40,200,255]);assert_eq!(im.get_pixel(32,16).0,[120,40,200,255]);assert_eq!(im.get_pixel(16,32).0,[40,120,200,255]);assert_eq!(im.get_pixel(32,32).0,[0,0,0,0]);assert_eq!(im.get_pixel(8,8).0,[0,0,0,0]);assert_eq!(im.get_pixel(53,53).0,[0,255,0,255]);
 let mut draw=DrawList::new(&p.scene,&rig,None);draw.deform(&p.scene,&pose);assert_eq!(draw.items[0].positions.len(),4);assert!(draw.items[0].clipped.active);
 // The polygon follows its anchor (translation), leaving quad UV unchanged.
 p.scene.bones[1].rest.x=8.;let rig=p.validate().unwrap();let pose=rig.evaluate(&p.scene,None,0.,false);let im=document::render(&p,&rig,&pose,None,&cache).unwrap();assert_eq!(im.get_pixel(16,16).0,[0,0,0,0]);assert_eq!(im.get_pixel(24,16).0,[80,40,200,255]);
 p.scene.clipping[0].start_slot=outside;p.scene.clipping[0].end_slot=slot;let rig=p.validate().unwrap();let pose=rig.evaluate(&p.scene,None,0.,false);let im=document::render(&p,&rig,&pose,None,&cache).unwrap();assert_eq!(im.get_pixel(32,32).0,[120,120,200,255]);
 p.scene.clipping[0].polygon=vec![[0.,0.],[10.,10.],[0.,10.],[10.,0.]];assert!(p.validate().is_err());
}
#[test]fn live_single_and_two_bone_ik_stretch_and_moving_target(){
 let mut r=Runtime::empty(Canvas::default());
 r.bones=vec![bone("base",None,0.,0.),bone("upper",Some("base"),0.,0.),bone("lower",Some("upper"),10.,0.),bone("target",Some("base"),0.,30.)];
 r.live_ik.push(LiveIk{id:"ik".into(),name:"Stretch".into(),upper:"upper".into(),lower:None,target:"target".into(),mix:1.,bend:1,stretch:true,max_stretch:2.});
 r.synchronize_version();let rig=r.validate().unwrap();let pose=rig.evaluate(&r,None,0.,false);
 close(pose.world[1].transform_point2(Vec2::new(10.,0.)),Vec2::new(0.,20.));assert_eq!(pose.local[1].scale_y,1.);
 r.live_ik[0].lower=Some("lower".into());let rig=r.validate().unwrap();let mut p=rig.evaluate(&r,None,0.,false);
 // Near fully extended analytic IK stays subpixel short of the true target.
 assert!(p.world[2].transform_point2(Vec2::new(10.,0.)).distance(Vec2::new(0.,30.))<0.01);
 assert!((p.local[1].scale_x-1.5).abs()<1e-5&& (p.local[1].scale_y-1.5).abs()<1e-5);
 r.live_ik[0].stretch=false;rig.evaluate_into(&r,None,0.,false,&mut p);assert!(p.world[2].transform_point2(Vec2::new(10.,0.)).distance(Vec2::new(0.,20.))<0.01);
 r.live_ik[0].target="lower".into();assert!(r.validate().is_err());
}
#[test]fn weighted_path_control_bind_move_and_animated_interpolation(){
 let mut r=line_scene();
 r.bones.insert(2,bone("secondary",Some("root"),10.,20.));
 let rig=r.validate().unwrap();let pose=rig.evaluate(&r,None,0.,false);
 // Bind each control to a normalized 50/50 split without changing initial path.
 for p in &mut r.path_constraints[0].points{let old=p.world(&rig,&pose).unwrap();*p=p.with_weight(&rig,&pose,"secondary",0.5).unwrap();assert!((p.world(&rig,&pose).unwrap()-old).length()<1e-6);assert_eq!(p.weights.len(),2);}
 let rig=r.validate().unwrap();let mut p=rig.evaluate(&r,None,0.,false);close(p.world[4].translation,Vec2::new(32.5,20.));
 r.bones[2].rest.y=60.;let rig=r.validate().unwrap();rig.evaluate_into(&r,None,0.,false,&mut p);
 // Half of the secondary anchor's 40px motion translates the whole curve 20px.
 close(p.world[4].translation,Vec2::new(32.5,40.));
 // Direct control movement translates both bone-local influence positions.
 let q=r.path_constraints[0].points[0].clone();let old=q.world(&rig,&p).unwrap();let moved=q.moved(&rig,&p,Vec2::new(3.,7.)).unwrap();close(moved.world(&rig,&p).unwrap(),old+Vec2::new(3.,7.));
 let single=q.with_weight(&rig,&p,"secondary",0.).unwrap();assert!(single.weights.is_empty());close(single.world(&rig,&p).unwrap(),old);
 r.path_constraints[0].points[0].weights[0].bone="carrier".into();assert!(r.validate().is_err());
}
