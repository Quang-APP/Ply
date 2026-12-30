use glam::Vec2;
use ply::{document::{self,Project},fidelity::{self,ImportedIk,ImportedRig,Inherit},model::*};

fn bone(id:&str,parent:Option<&str>,rest:Transform,length:f32)->Bone{
 Bone{id:id.into(),name:id.into(),parent:parent.map(str::to_owned),rest,length}
}
fn rig()->Runtime{
 let mut r=Runtime::empty(Canvas::default());
 r.bones=vec![
  bone("root",None,Transform::at(10.,20.,0.4),0.),
  bone("upper",Some("root"),Transform::default(),5.),
  bone("lower",Some("upper"),Transform::at(4.,3.,0.),6.),
  bone("target",Some("root"),Transform::at(4.,6.,0.),0.),
  bone("marker",Some("root"),Transform::at(0.,5.,0.2),0.),
 ];
 let mut imported=ImportedRig::default();
 imported.inherit.insert("marker".into(),Inherit::OnlyTranslation);
 imported.ik.push(ImportedIk{id:"arm".into(),upper:"upper".into(),lower:"lower".into(),target:"target".into(),bend:1,softness:0.,stretch:false,mix:1.});
 r.imported_rig=Some(imported);r.synchronize_version();r
}
#[test]fn authored_offset_pivot_and_inheritance_are_preserved(){
 let r=rig();let map=r.validate().unwrap();let p=map.evaluate(&r,None,0.,false);
 let target=p.world[map.by_id["target"]].translation;
 let end=p.world[map.by_id["lower"]].transform_point2(Vec2::new(6.,0.));
 assert!(target.distance(end)<0.0001,"{target:?} {end:?}");
 assert_eq!(p.skipped_ik,0);
 let marker=p.world[map.by_id["marker"]];
 let expected=Vec2::from_angle(0.2);
 assert!(marker.matrix2.x_axis.distance(expected)<0.0001);
 let root=p.world[map.by_id["root"]];
 assert!(marker.translation.distance(root.transform_point2(Vec2::new(0.,5.)))<0.0001);
 // At the transition the soft-distance function is continuous, unlike a hard clamp.
 assert_eq!(fidelity::soft_distance(8.,10.,2.),8.);
 assert!((fidelity::soft_distance(10.,10.,2.)-9.5).abs()<0.0001);
}
#[test]fn imported_late_keys_and_overshooting_curves_keep_authored_semantics(){
 let mut r=rig();
 r.slots.push(Slot{id:"slot".into(),name:"slot".into(),bone:"marker".into(),attachment:None,visible:true,color:[1.;4]});
 let mut a=Animation::new("clip".into(),"clip".into(),2.);
 a.tracks.push(Track{bone:"target".into(),property:Property::X,keys:vec![Key{time:1.,value:6.,interpolation:Interpolation::Bezier,curve:[0.25,1.5,0.75,1.5]},Key::new(2.,7.)]});
 a.set_visibility("slot",1.,false).unwrap();a.set_color("slot",1.,[0.25;4]).unwrap();
 r.animations.push(a);r.synchronize_version();
 let map=r.validate().unwrap();let before=map.evaluate(&r,Some(&r.animations[0]),0.5,false);
 assert_eq!(before.local[map.by_id["target"]].x,4.);
 assert!(before.slots[0].visible);assert_eq!(before.slots[0].color,[1.;4]);
 let at=map.evaluate(&r,Some(&r.animations[0]),1.5,false);
 assert!(!at.slots[0].visible);assert_eq!(at.slots[0].color,[0.25;4]);
 assert!(at.local[map.by_id["target"]].x>7.0);
 assert_eq!(r.animations[0].tracks[0].keys.len(),2); // no baked keys
 let mut legacy=r.clone();legacy.imported_rig=None;legacy.synchronize_version();assert!(legacy.validate().is_err()); // overshoot not legacy policy
 legacy.animations[0].tracks[0].keys[0].curve=[0.25,0.1,0.25,1.];let map=legacy.validate().unwrap();
 let before=map.evaluate(&legacy,Some(&legacy.animations[0]),0.5,false);assert_eq!(before.local[map.by_id["target"]].x,6.);
}
#[test]fn reject_version_and_unknown_constraint_references(){
 let mut r=rig();assert_eq!(r.version,IMPORTED_VERSION);r.version=COMPOSITION_VERSION;assert!(r.validate().is_err());
 r.synchronize_version();r.imported_rig.as_mut().unwrap().ik[0].target="unknown".into();assert!(r.validate().is_err());
}
#[test]fn experimental_project_migrates_and_v4_export_retains_notices(){
 let mut p=Project::empty("Study",Canvas::default());p.scene=rig();p.synchronize_version();
 p.notices.insert("LICENSE.txt".into(),"Public domain fixture.".into());
 let dir=std::env::temp_dir().join(format!("ply-v4-{}-{}",std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
 std::fs::create_dir_all(&dir).unwrap();let file=dir.join("source.ply");
 let mut serialized=serde_json::to_value(&p).unwrap();serialized["version"]=2.into();serialized["scene"]["version"]=2.into();
 std::fs::write(&file,serde_json::to_vec(&serialized).unwrap()).unwrap();
 let (loaded,stamp)=document::load(&file).unwrap();assert_eq!(p,loaded);
 document::save(&file,&loaded,Some(stamp)).unwrap();
 let (saved,_)=document::load(&file).unwrap();assert_eq!(saved,p);
 let export=dir.join("runtime");let path=document::export_runtime(&export,&saved).unwrap();
 let output:Runtime=serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
 assert_eq!(output,p.scene);assert!(output.validate().is_ok());assert!(export.join("licenses/LICENSE.txt").is_file());
 let _=std::fs::remove_dir_all(dir);
}

#[test]fn inherited_rotation_drag_maps_world_direction_to_authored_angle(){
 let parent=Transform{x:4.,y:5.,rotation:0.8,scale_x:3.,scale_y:0.5}.affine();
 for inherit in [Inherit::Normal,Inherit::OnlyTranslation,Inherit::NoScale,Inherit::NoRotationOrReflection]{
  let t0=0.2;let t1=1.1;
  let a=fidelity::compose(parent,Transform::at(0.,0.,t0),inherit).matrix2.x_axis;
  let b=fidelity::compose(parent,Transform::at(0.,0.,t1),inherit).matrix2.x_axis;
  let basis=fidelity::rotation_basis(parent,inherit).inverse();
  let a=basis*a;let b=basis*b;let drag=(a.perp_dot(b)).atan2(a.dot(b));
  assert!((drag-(t1-t0)).abs()<0.0001,"{inherit:?} {drag}");
 }
}

#[test]fn unsupported_imported_chain_skips_instead_of_false_contact(){
 let mut r=rig();r.bones[1].rest.scale_y=1.2;
 let map=r.validate().unwrap();let p=map.evaluate(&r,None,0.,false);assert_eq!(p.skipped_ik,1);
 r.bones[1].rest.scale_y=1.;r.imported_rig.as_mut().unwrap().inherit.insert("upper".into(),Inherit::NoScale);
 let map=r.validate().unwrap();let p=map.evaluate(&r,None,0.,false);assert_eq!(p.skipped_ik,1);
}
