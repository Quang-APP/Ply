use ply::{document::{self,Project,Texture},mixing::*,model::*};
fn bone(id:&str,parent:Option<&str>,rest:Transform)->Bone{Bone{id:id.into(),name:id.into(),parent:parent.map(str::to_owned),rest,length:1.}}
fn set(a:&mut Animation,bone:&str,p:Property,v:f32){a.tracks.push(Track{bone:bone.into(),property:p,keys:vec![Key::new(0.,v)]});}
fn close(a:f32,b:f32){assert!((a-b).abs()<0.0002,"{a} != {b}");}
fn fixture()->Runtime{
 let mut r=Runtime::empty(Canvas{width:16,height:16});
 r.bones=vec![bone("root",None,Transform::default()),bone("arm",Some("root"),Transform::at(2.,0.,0.)),bone("hand",Some("arm"),Transform::at(3.,0.,0.)),bone("leg",Some("root"),Transform::at(4.,0.,0.))];
 r.slots=vec![Slot{id:"shirt".into(),name:"Shirt".into(),bone:"arm".into(),attachment:Some("base".into()),visible:true,color:[1.;4]},Slot{id:"hat".into(),name:"Hat".into(),bone:"root".into(),attachment:Some("hat0".into()),visible:true,color:[1.;4]}];
 for (id,slot) in [("base","shirt"),("red","shirt"),("green","shirt"),("hat0","hat"),("hat1","hat")]{
  r.attachments.push(Attachment{id:id.into(),name:id.into(),slot:slot.into(),texture:format!("textures/{id}.png"),width:16,height:16,transform:Transform::default(),mesh:None});
 }
 r.attachments[0].mesh=Some(grid_mesh(16,16,1,1).unwrap());
 let mut base=Animation::new("base-clip".into(),"Base".into(),2.);
 set(&mut base,"arm",Property::X,10.);set(&mut base,"hand",Property::Y,8.);set(&mut base,"leg",Property::X,20.);
 base.set_color("shirt",0.,[0.4,0.5,0.6,1.]).unwrap();
 let mut over=Animation::new("overlay".into(),"Overlay".into(),4.);
 set(&mut over,"arm",Property::X,18.);set(&mut over,"leg",Property::X,30.);set(&mut over,"hand",Property::Rotation,6.);
 over.set_visibility("shirt",0.,false).unwrap();over.set_attachment("hat",0.,Some("hat1".into())).unwrap();
 over.set_color("shirt",0.,[0.8,0.3,0.4,0.5]).unwrap();
 let mut add=Animation::new("additive".into(),"Additive".into(),1.);
 set(&mut add,"arm",Property::X,6.);set(&mut add,"hand",Property::Y,2.);set(&mut add,"leg",Property::X,40.);
 add.set_visibility("shirt",0.,true).unwrap();add.set_attachment("shirt",0.,Some("red".into())).unwrap();
 add.set_color("shirt",0.,[0.8,1.,0.9,1.]).unwrap();
 r.animations=vec![base,over,add];
 let mut overlay=MixLayer::clip("overlay".into());overlay.mask=Some(vec!["arm".into()]);overlay.weight=0.5;
 let mut additive=MixLayer::clip("additive".into());additive.mode=MixMode::Additive;additive.mask=Some(vec!["arm".into()]);additive.weight=0.25;
 r.mixes=vec![MixPreset{id:"mix".into(),name:"Mix".into(),duration:2.,looping:true,layers:vec![MixLayer::clip("base-clip".into()),overlay,additive]}];
 r.skins=vec![Skin{id:"hat-skin".into(),name:"Hat".into(),slots:[("hat".into(),"hat1".into())].into()},Skin{id:"shirt-r".into(),name:"Red".into(),slots:[("shirt".into(),"red".into())].into()},Skin{id:"shirt-g".into(),name:"Green".into(),slots:[("shirt".into(),"green".into())].into()}];
 r.skin_sets=vec![SkinSet{id:"style".into(),name:"Style".into(),skins:vec!["shirt-r".into(),"shirt-g".into()]}];r.default_skin=Some("hat-skin".into());r.default_skin_set=Some("style".into());r.synchronize_version();r
}
#[test]
fn authored_masks_additive_and_discrete(){
 let r=fixture();let rig=r.validate().unwrap();let m=&r.mixes[0];let plan=MixPlan::new(&r,&rig,m).unwrap();let mut p=Pose::default();let mut scratch=MixScratch::default();
 for t in [0.,0.3,1.,1.8,2.]{
  plan.evaluate_into(&r,&rig,m,t,false,&mut p,&mut scratch);
  close(p.local[1].x,15.);close(p.local[2].y,8.5);close(p.local[2].rotation,3.);close(p.local[3].x,20.);
  assert!(!p.slots[0].visible);assert_eq!(p.slots[0].attachment,None);assert_eq!(p.slots[1].attachment,None);
  close(p.slots[0].color[0],0.55);close(p.slots[0].color[1],0.4);close(p.slots[0].color[2],0.475);close(p.slots[0].color[3],0.75);
 }
}
#[test]
fn phase_crossfade_directional_and_masks(){
 let mut r=fixture();let mut a=Animation::new("left".into(),"Left".into(),2.);let mut b=Animation::new("right".into(),"Right".into(),4.);
 a.tracks.push(Track{bone:"arm".into(),property:Property::X,keys:vec![Key::new(0.,0.),Key::new(2.,20.)]});
 b.tracks.push(Track{bone:"arm".into(),property:Property::X,keys:vec![Key::new(0.,20.),Key::new(4.,40.)]});
 r.animations.extend([a,b]);let mut layer=MixLayer::clip("left".into());
 layer.source=MixSource::Directional{points:vec![DirectionPoint{animation:"left".into(),x:-1.,y:0.},DirectionPoint{animation:"right".into(),x:1.,y:0.}],x:0.,y:0.};
 let mut m=MixPreset{id:"direction".into(),name:"Direction".into(),duration:2.,looping:true,layers:vec![layer.clone()]};
 r.mixes.push(m.clone());let rig=r.validate().unwrap();let plan=MixPlan::new(&r,&rig,&m).unwrap();let mut p=Pose::default();let mut scratch=MixScratch::default();
 plan.evaluate_into(&r,&rig,&m,1.,false,&mut p,&mut scratch);close(p.local[1].x,20.);
 if let MixSource::Directional{x,..}=&mut m.layers[0].source{*x=1.;}plan.evaluate_into(&r,&rig,&m,1.,false,&mut p,&mut scratch);close(p.local[1].x,30.);
 let mut cross=MixLayer::clip("right".into());cross.fade_in=1.;cross.start=0.5;cross.end=Some(1.5);
 m.layers=vec![MixLayer::clip("left".into()),cross];let plan=MixPlan::new(&r,&rig,&m).unwrap();
 plan.evaluate_into(&r,&rig,&m,0.5,false,&mut p,&mut scratch);close(p.local[1].x,5.);
 plan.evaluate_into(&r,&rig,&m,1.,false,&mut p,&mut scratch);close(p.local[1].x,17.5);
 plan.evaluate_into(&r,&rig,&m,1.6,false,&mut p,&mut scratch);close(p.local[1].x,16.);
 m.layers[1].mask=Some(vec![]);let plan=MixPlan::new(&r,&rig,&m).unwrap();plan.evaluate_into(&r,&rig,&m,1.,false,&mut p,&mut scratch);close(p.local[1].x,10.);
}
#[test]
fn skin_set_order_roundtrip_and_version(){
 let mut r=fixture();assert_eq!(r.version,3);let rig=r.validate().unwrap();
 assert_eq!(active_skin(&r),Some("style"));
 let mut draw=DrawList::new(&r,&rig,None);let p=rig.evaluate(&r,None,0.,false);draw.deform(&r,&p);
 assert_eq!(draw.items.iter().map(|d|r.attachments[d.attachment].id.as_str()).collect::<Vec<_>>(),vec!["green","hat1"]);
 assert_eq!(r.attachment_for(&r.slots[0],Some("shirt-r")).unwrap().id,"red");
 assert_eq!(r.attachment_for(&r.slots[1],Some("shirt-r")).unwrap().id,"hat0");
 let json=serde_json::to_vec(&r).unwrap();assert_eq!(r,serde_json::from_slice::<Runtime>(&json).unwrap());
 r.mixes.clear();r.skin_sets.clear();r.default_skin_set=None;r.synchronize_version();assert_eq!(r.version,2);assert!(r.validate().is_ok());
}
#[test]
fn invalid_reference_timing_and_schema_rejected(){
 let mut r=fixture();r.version=2;assert!(r.validate().is_err());r.version=3;
 r.mixes[0].layers[0].mask=Some(vec!["bad".into()]);assert!(r.validate().is_err());
 r.mixes[0].layers[0].mask=None;r.mixes[0].layers[0].fade_in=3.;assert!(r.validate().is_err());
 r.mixes[0].layers[0].fade_in=0.;r.skin_sets[0].skins.push("shirt-r".into());assert!(r.validate().is_err());
}
#[test]
fn project_file_and_runtime_export(){
 let mut p=Project::empty("Composition",Canvas{width:16,height:16});p.scene=fixture();for a in &p.scene.attachments{
  let img=image::RgbaImage::from_pixel(16,16,image::Rgba([170,200,250,255]));
  p.textures.insert(a.texture.clone(),Texture::from_rgba(img).unwrap());
 }p.synchronize_version();p.validate().unwrap();
 let dir=std::env::temp_dir().join(format!("ply-mixing-{}",std::process::id()));let _=std::fs::remove_dir_all(&dir);std::fs::create_dir(&dir).unwrap();
 let f=dir.join("mix.ply");document::save(&f,&p,None).unwrap();let (loaded,_)=document::load(&f).unwrap();assert_eq!(p,loaded);
 let runtime=document::export_runtime(&dir.join("runtime"),&p).unwrap();let json=std::fs::read(runtime).unwrap();let r:Runtime=serde_json::from_slice(&json).unwrap();assert_eq!(r,p.scene);
 std::fs::remove_dir_all(dir).unwrap();
}
#[test]
fn mixed_markers_and_frame_sequence(){
 let mut r=fixture();r.animations[0].events.push(Event{time:0.5,name:"step".into(),value:"L".into()});r.animations[1].events.push(Event{time:1.,name:"wave".into(),value:"".into()});r.animations[2].events.push(Event{time:0.75,name:"aim".into(),value:"".into()});
 let rig=r.validate().unwrap();let m=&r.mixes[0];let plan=MixPlan::new(&r,&rig,m).unwrap();
 assert_eq!(plan.last_event(&r,m,0.,0.7,false).map(|(i,e)|(i,e.name.as_str())),Some((1,"wave")));
 assert_eq!(plan.last_event(&r,m,0.7,1.9,false).map(|(i,e)|(i,e.name.as_str())),Some((2,"aim")));
 assert_eq!(plan.last_event(&r,m,1.9,0.6,true).map(|(i,e)|(i,e.name.as_str())),Some((1,"wave")));
 let mut p=Project::empty("Composition",Canvas{width:16,height:16});p.scene=r;
 for (i,a) in p.scene.attachments.iter().enumerate(){p.textures.insert(a.texture.clone(),Texture::from_rgba(image::RgbaImage::from_pixel(16,16,image::Rgba([30+i as u8*30,140,200,255]))).unwrap());}
 p.synchronize_version();
 let dir=std::env::temp_dir().join(format!("ply-mixing-sequence-{}",std::process::id()));let _=std::fs::remove_dir_all(&dir);
 assert_eq!(document::export_sequence(&dir,&p,"mix",6,None).unwrap(),12);
 let manifest:serde_json::Value=serde_json::from_slice(&std::fs::read(dir.join("sequence.json")).unwrap()).unwrap();assert_eq!(manifest["animation"],"Mix");assert!(dir.join("frame-0011.png").is_file());std::fs::remove_dir_all(dir).unwrap();
}
