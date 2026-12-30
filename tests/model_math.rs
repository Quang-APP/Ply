use ply::{document::{self,Project},model::*};
use glam::{Affine2,Vec2};
const PI:f32=std::f32::consts::PI;

fn bone(id:&str,parent:Option<&str>,rest:Transform,len:f32)->Bone{Bone{id:id.into(),name:id.into(),parent:parent.map(str::to_owned),rest,length:len}}
#[test]
fn fk_parent_order_and_reparent_preserve_pose(){
 let mut p=Project::empty("test",Canvas::default());let root=p.scene.bones[0].id.clone();
 p.scene.bones[0].rest=Transform{x:20.,y:30.,rotation:PI/2.,scale_x:2.,scale_y:2.};
 let b=p.add_bone("B".into(),Some(root.clone()),Vec2::new(20.,50.),Vec2::new(20.,90.)).unwrap();
 let c=p.add_bone("C".into(),Some(b.clone()),Vec2::new(20.,90.),Vec2::new(40.,90.)).unwrap();
 let rig=p.validate().unwrap();let pose=rig.evaluate(&p.scene,None,0.,false);let before=pose.world[rig.by_id[&c]];
 p.reparent(&c,Some(root.clone())).unwrap();let rig=p.validate().unwrap();let after=rig.evaluate(&p.scene,None,0.,false).world[rig.by_id[&c]];
 for (a,b)in before.to_cols_array().into_iter().zip(after.to_cols_array()){assert!((a-b).abs()<1e-4);}
 assert!(p.reparent(&root,Some(c)).is_err());
}
#[test]
fn live_two_bone_ik_and_invalid_animated_chain(){
 let mut r=Runtime::empty(Canvas::default());r.bones=vec![bone("upper",None,Transform::default(),100.),bone("lower",Some("upper"),Transform::at(100.,0.,0.),80.),bone("target",None,Transform::at(130.,80.,0.),0.)];
 r.constraints.push(Ik{id:"ik".into(),name:"IK".into(),upper:"upper".into(),lower:"lower".into(),target:"target".into(),mix:1.,bend:1});
 let rig=r.validate().unwrap();let pose=rig.evaluate(&r,None,0.,false);let end=pose.world[1].transform_point2(Vec2::new(80.,0.));assert!(end.distance(Vec2::new(130.,80.))<0.01);assert_eq!(pose.skipped_ik,0);
 r.constraints[0].bend=-1;let pose=rig.evaluate(&r,None,0.,false);assert!(pose.world[1].transform_point2(Vec2::new(80.,0.)).distance(Vec2::new(130.,80.))<0.01);assert!(pose.local[1].rotation<0.);
 r.bones[0].rest.scale_y=2.;let p=rig.evaluate(&r,None,0.,false);assert_eq!(p.skipped_ik,1);
}
#[test]
fn bind_weights_preserve_rest_and_deform(){
 let mut r=Runtime::empty(Canvas::default());r.bones=vec![bone("a",None,Transform::at(10.,10.,0.),20.),bone("b",Some("a"),Transform::at(20.,0.,0.),20.)];
 let rig=r.validate().unwrap();let rest=rig.evaluate(&r,None,0.,false);
 let mut v=Vertex{x:25.,y:12.,u:0.5,v:0.5,weights:vec![]};
 bind_vertex(&mut v,Affine2::IDENTITY,&rig,&rest,&[("a".into(),2.),("b".into(),3.)]).unwrap();
 assert!((v.weights.iter().map(|w|w.weight).sum::<f32>()-1.).abs()<0.0001);
 let world=|pose:&Pose|->Vec2{v.weights.iter().map(|w|pose.world[rig.by_id[&w.bone]].transform_point2(Vec2::new(w.x,w.y))*w.weight).sum()};
 assert!(world(&rest).distance(Vec2::new(25.,12.))<0.001);
 r.bones[1].rest.rotation=PI/2.;let moved=rig.evaluate(&r,None,0.,false);assert!(world(&moved).distance(world(&rest))>1.);
}
#[test]
fn scalar_keys_ease_loop_and_events(){
 let mut a=Animation{id:"a".into(),name:"Animation".into(),duration:2.,looping:true,tracks:vec![],visibility_tracks:vec![],color_tracks:vec![],attachment_tracks:vec![],draw_order_keys:vec![],deform_tracks:vec![],events:vec![Event{time:0.,name:"start".into(),value:"".into()},Event{time:1.9,name:"end".into(),value:"".into()}]};
 a.set_key("b",Property::Rotation,0.5,0.).unwrap();a.set_key("b",Property::Rotation,1.5,PI*4.).unwrap();
 let t=&mut a.tracks[0];assert_eq!(t.sample(0.),Some(0.));assert_eq!(t.sample(2.),Some(4.*PI));assert!((t.sample(1.).unwrap()-PI*2.).abs()<0.0001);assert_eq!(t.sample(f32::NAN),Some(0.));
 t.keys[0].interpolation=Interpolation::Step;assert_eq!(t.sample(1.),Some(0.));assert_eq!(t.sample(1.5),Some(PI*4.));
 t.keys[0].interpolation=Interpolation::Bezier;t.keys[0].curve=[0.5,0.,0.5,1.];assert!((t.sample(1.).unwrap()-2.*PI).abs()<0.001);
 assert_eq!(crossed_events(&a,1.8,0.1,true).iter().map(|e|e.name.as_str()).collect::<Vec<_>>(),vec!["end","start"]);
 let idx=a.move_key(0,0,0.3).unwrap();assert_eq!(idx,0);assert_eq!(a.tracks[0].keys[0].time,0.3);
}
#[test]
fn draw_cache_matches_reference_and_runtime_rejects_bad_inputs(){
 let p=ply::sample::courier().unwrap();let rig=p.validate().unwrap();let pose=rig.evaluate(&p.scene,p.scene.animations.get(1),0.8,false);
 let mut draw=DrawList::new(&p.scene,&rig,None);draw.deform(&p.scene,&pose);
 for d in &draw.items {let s=&p.scene.slots[d.slot];let a=&p.scene.attachments[d.attachment];let (pos,uv,tri)=pose.vertices(&rig,s,a).unwrap();assert_eq!(uv,d.uv);assert_eq!(tri,d.indices);for (a,b)in pos.iter().zip(&d.positions){assert!(a.distance(*b)<1e-4);}}
 let mut bad=p.scene.clone();bad.attachments[0].texture="../escape.png".into();assert!(bad.validate().is_err());
 let mut bad=p.scene.clone();bad.bones[0].parent=Some(bad.bones[1].id.clone());assert!(bad.validate().is_err());
 let mut bad=p.scene.clone();let a=bad.attachments.iter_mut().find(|a|a.mesh.is_some()).unwrap();a.mesh.as_mut().unwrap().triangles[0]=999999;assert!(bad.validate().is_err());
 let cache=document::RasterCache::new(&p).unwrap();let img=document::render(&p,&rig,&pose,None,&cache).unwrap();assert!(img.pixels().any(|x|x[3]>0));
}

#[test]
fn authoring_midclip_key_preserves_rest_and_existing_keys() {
 let mut a=Animation::new("a".into(),"Practice".into(),2.);
 a.author_key("bone",Property::X,1.,8.,2.).unwrap();
 let t=a.track("bone",Property::X).unwrap();assert_eq!(t.keys.len(),2);assert_eq!(t.sample(0.),Some(2.));assert_eq!(t.sample(0.5),Some(5.));
 a.author_key("bone",Property::X,2.,2.,2.).unwrap();
 let before=a.clone();assert!(a.move_key(0,2,1.).is_err());assert_eq!(a,before,"collision must not delete either key");
 // Original importer sampling semantics remain unchanged.
 let mut imported=Animation::new("i".into(),"Source".into(),2.);imported.set_key("bone",Property::X,1.,8.).unwrap();assert_eq!(imported.track("bone",Property::X).unwrap().sample(0.),Some(8.));
}
