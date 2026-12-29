use ply::{document::{self,Project,Texture,RasterCache},model::*};
use image::{Rgba,RgbaImage};
fn tex(c:[u8;4])->Texture{Texture::from_rgba(RgbaImage::from_pixel(12,12,Rgba(c))).unwrap()}
fn rig_fixture()->(Project,Id,Id,Id,Id,Id){
 let mut p=Project::empty("Advanced",Canvas{width:32,height:32});let root=p.scene.bones[0].id.clone();
 let (a,red)=p.add_image("Red".into(),&root,tex([255,0,0,255]),Transform::at(4.,4.,0.),true).unwrap();
 let (b,_)=p.add_image("Green".into(),&root,tex([0,255,0,255]),Transform::at(8.,8.,0.),true).unwrap();
 let blue=p.add_alternate(&a,"Blue".into(),tex([0,0,255,255])).unwrap();
 let clip=p.add_animation("Animated",3.).unwrap();
 let tr=p.scene.animation_mut(&clip).unwrap();
 tr.set_visibility(&a,0.,true).unwrap();tr.set_visibility(&a,2.5,false).unwrap();
 tr.set_color(&a,0.,[1.,1.,1.,1.]).unwrap();tr.set_color(&a,2.,[0.5,0.5,0.5,0.5]).unwrap();
 tr.set_attachment(&a,0.,Some(red.clone())).unwrap();tr.set_attachment(&a,1.,Some(blue.clone())).unwrap();tr.set_attachment(&a,2.25,None).unwrap();
 tr.set_draw_order(0.,vec![a.clone(),b.clone()]).unwrap();tr.set_draw_order(1.5,vec![b.clone(),a.clone()]).unwrap();
 p.synchronize_version();p.validate().unwrap();(p,a,b,clip,red,blue)
}
#[test]fn slot_states_draw_order_and_render(){
 let (p,a,b,clip,red,blue)=rig_fixture();let rig=p.validate().unwrap();let tr=p.scene.animation(&clip).unwrap();let mut pose=Pose::default();let mut draw=DrawList::new(&p.scene,&rig,None);let cache=RasterCache::new(&p).unwrap();let si=rig.slot_by_id[&a];
 rig.evaluate_into(&p.scene,Some(tr),0.,false,&mut pose);draw.deform(&p.scene,&pose);
 assert_eq!(draw.items[0].attachment,rig.attachment_by_id[&red]);assert_eq!(pose.draw_order,[si,rig.slot_by_id[&b]]);
 let im=document::render_draw(&p,&draw,&cache).unwrap();assert_eq!(im.get_pixel(10,10).0,[0,255,0,255]);
 rig.evaluate_into(&p.scene,Some(tr),1.75,false,&mut pose);assert!(draw.deform(&p.scene,&pose));
 assert_eq!(pose.slots[si].color,[0.5625;4]);assert_eq!(draw.items[1].attachment,rig.attachment_by_id[&blue]);
 let im=document::render_draw(&p,&draw,&cache).unwrap();let px=im.get_pixel(10,10).0;assert!(px[2]>0&&px[1]>0);
 rig.evaluate_into(&p.scene,Some(tr),2.25,false,&mut pose);assert!(draw.deform(&p.scene,&pose));assert_eq!(draw.items.len(),1);
 rig.evaluate_into(&p.scene,Some(tr),2.75,false,&mut pose);assert!(!pose.slots[si].visible);
 rig.evaluate_into(&p.scene,Some(tr),3.0,true,&mut pose);assert!(draw.deform(&p.scene,&pose));assert_eq!(draw.items[0].attachment,rig.attachment_by_id[&red]);
 rig.evaluate_into(&p.scene,None,1.75,false,&mut pose);draw.deform(&p.scene,&pose);assert_eq!(pose.slots[si].color,[1.;4]);assert_eq!(draw.items[0].attachment,rig.attachment_by_id[&red]);
}
#[test]fn v2_round_trip_and_reject_invalid_data(){
 let (p,a,b,clip,_,_)=rig_fixture();assert_eq!(p.version,2);assert_eq!(p.scene.version,2);
 let json=serde_json::to_vec(&p).unwrap();let q:Project=serde_json::from_slice(&json).unwrap();assert_eq!(p,q);q.validate().unwrap();
 let mut bad=p.clone();bad.scene.version=1;bad.version=1;assert!(bad.validate().is_err());
 let mut bad=p.clone();bad.scene.animation_mut(&clip).unwrap().draw_order_keys[0].value=vec![a.clone(),a.clone()];assert!(bad.validate().is_err());
 let mut bad=p.clone();let cross=bad.scene.slot(&b).unwrap().attachment.clone();bad.scene.animation_mut(&clip).unwrap().attachment_tracks[0].keys[0].value=cross;assert!(bad.validate().is_err());
 let mut bad=p.clone();bad.scene.animation_mut(&clip).unwrap().color_tracks[0].keys[0].value[0]=1.2;assert!(bad.validate().is_err());
 let mut modified=p.clone();modified.delete_slot(&b).unwrap();modified.validate().unwrap();
 let root=modified.scene.bones[0].id.clone();modified.add_image("New".into(),&root,tex([255;4]),Transform::default(),true).unwrap();modified.validate().unwrap();
 let v1=ply::sample::courier().unwrap();assert_eq!(v1.version,1);let js=serde_json::to_string(&v1).unwrap();assert!(!js.contains("visibility_tracks"));assert!(!js.contains("draw_order_keys"));
}
#[test]fn weighted_and_unweighted_deform_matches_reference(){
 use glam::Vec2;
 let mut p=Project::empty("Deform",Canvas{width:64,height:64});let root=p.scene.bones[0].id.clone();
 p.scene.bones[0].rest=Transform{x:5.,y:6.,rotation:0.2,scale_x:1.5,scale_y:0.8};
 let joint=p.add_bone("Second".into(),Some(root.clone()),Vec2::new(13.,12.),Vec2::new(23.,12.)).unwrap();
 let (sid,aid)=p.add_image("Mesh".into(),&root,tex([255;4]),Transform{x:2.,y:1.,rotation:0.35,scale_x:0.7,scale_y:1.3},true).unwrap();
 let mut mesh=grid_mesh(12,12,1,1).unwrap();let rig=p.validate().unwrap();let rest=rig.evaluate(&p.scene,None,0.,false);let slot=p.scene.slot(&sid).unwrap();let a=p.scene.attachment(&aid).unwrap();let bind=rest.slot_transform(&rig,slot,a).unwrap();
 bind_vertex(&mut mesh.vertices[0],bind,&rig,&rest,&[(root.clone(),0.4),(joint.clone(),0.6)]).unwrap();
 p.scene.attachments[0].mesh=Some(mesh);let clip=p.add_animation("Deform",2.).unwrap();let rotation=p.scene.bone(&joint).unwrap().rest.rotation;let tr=p.scene.animation_mut(&clip).unwrap();
 tr.set_key(&joint,Property::Rotation,0.,rotation).unwrap();
 tr.set_key(&joint,Property::Rotation,2.,1.2).unwrap();
 tr.set_deform(&aid,0.,vec![[0.,0.];4]).unwrap();tr.set_deform(&aid,2.,vec![[3.,-2.],[0.,0.],[2.,1.],[-1.,5.]]).unwrap();
 p.synchronize_version();let rig=p.validate().unwrap();let a=p.scene.animation(&clip).unwrap();let pose=rig.evaluate(&p.scene,Some(a),1.,false);let mut draw=DrawList::new(&p.scene,&rig,None);draw.deform(&p.scene,&pose);
 let item=&draw.items[0];let attachment=p.scene.attachment(&aid).unwrap();let m=attachment.mesh.as_ref().unwrap();let slot=p.scene.slot(&sid).unwrap();let bw=rig.bind_world[rig.by_id[&root]]*attachment.transform.affine();
 let expected=m.vertices[0].weights.iter().map(|w|{let i=rig.by_id[&w.bone];let local=Vec2::new(w.x,w.y)+rig.bind_world[i].matrix2.inverse()*bw.matrix2*Vec2::new(1.5,-1.);pose.world[i].transform_point2(local)*w.weight}).sum::<Vec2>();
 assert!(item.positions[0].distance(expected)<1e-4);
 let expected=pose.slot_transform(&rig,slot,attachment).unwrap().transform_point2(Vec2::new(m.vertices[2].x+1.,m.vertices[2].y+0.5));assert!(item.positions[2].distance(expected)<1e-4);
 let reference=pose.vertices(&rig,slot,attachment).unwrap();for(i,p)in reference.0.iter().enumerate(){assert!(p.distance(item.positions[i])<1e-4)}
 let basis=item.deform_basis(&p.scene,&pose,0).unwrap();let d=Vec2::new(2.,-1.);assert!((basis.inverse()*(basis*d)).distance(d)<1e-4);
 let mut broken=p.clone();broken.scene.animation_mut(&clip).unwrap().deform_tracks[0].keys[0].value=std::sync::Arc::new(vec![[0.,0.]]);assert!(broken.validate().is_err());
 let mut changed=p.clone();changed.scene.attachments[0].mesh=None;assert!(changed.validate().is_err());
 let mut restored=p.clone();restored.delete_slot(&sid).unwrap();assert!(!restored.scene.advanced());assert_eq!(restored.version,1);
}
#[test]fn batch_retime_is_atomic_and_preserves_relative_timing(){
 let (mut p,_,_,clip,_,_)=rig_fixture();let root=p.scene.bones[0].id.clone();
 let tr=p.scene.animation_mut(&clip).unwrap();tr.set_key(&root,Property::X,0.3,1.).unwrap();tr.set_key(&root,Property::X,0.8,2.).unwrap();tr.set_key(&root,Property::X,1.6,3.).unwrap();
 tr.tracks[0].keys[0].interpolation=Interpolation::Bezier;
 let selection=[TimelineKey{track:TimelineTrack::Bone(0),key:0},TimelineKey{track:TimelineTrack::Bone(0),key:1},TimelineKey{track:TimelineTrack::Advanced(AdvancedTrackRef{property:AdvancedProperty::Attachment,track:0}),key:1}];
 let before=tr.clone();assert!(tr.move_keys(&selection,0.8).is_err());assert_eq!(*tr,before);
 let moved=tr.move_keys(&selection,0.2).unwrap();assert_eq!(moved.len(),3);assert!((tr.timeline_key_time(moved[0]).unwrap()-0.5).abs()<1e-5);assert!((tr.timeline_key_time(moved[1]).unwrap()-1.).abs()<1e-5);assert!((tr.timeline_key_time(moved[2]).unwrap()-1.2).abs()<1e-5);assert_eq!(tr.tracks[0].keys[0].interpolation,Interpolation::Bezier);
 let before=tr.clone();assert!(tr.move_keys(&moved,-2.).is_err());assert_eq!(*tr,before);
 tr.remove_keys(&moved).unwrap();assert_eq!(tr.tracks[0].keys.len(),1);assert_eq!(tr.attachment_tracks[0].keys.len(),2);
 p.validate().unwrap();
}
