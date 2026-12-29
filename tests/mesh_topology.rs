use ply::{mesh_edit::*,document::{Project,Texture},model::*};
use glam::Vec2;use image::{Rgba,RgbaImage};
fn square()->Vec<Vec2>{vec![Vec2::new(0.,0.),Vec2::new(12.,0.),Vec2::new(12.,12.),Vec2::new(0.,12.)]}
#[test]fn outlines_and_alpha_hull_are_valid_and_bounded(){
 let concave=[Vec2::new(0.,0.),Vec2::new(12.,0.),Vec2::new(12.,4.),Vec2::new(4.,4.),Vec2::new(4.,12.),Vec2::new(0.,12.)];
 let mesh=from_outline(12,12,&concave).unwrap();validate_topology(&mesh).unwrap();assert_eq!(mesh.triangles.len(),(concave.len()-2)*3);
 let mut bow=square();bow.swap(1,2);assert!(from_outline(12,12,&bow).is_err());
 let mut img=RgbaImage::new(20,20);for y in 4..16{for x in 2..17{if x+y<25{img.put_pixel(x,y,Rgba([100,200,200,if x==2{1}else{255}]))}}}
 let outline=alpha_outline(&img).unwrap();assert!(outline.iter().all(|p|p.x>=2.&&p.x<=17.&&p.y>=4.&&p.y<=16.));
 let mesh=auto_mesh(&img,7,7).unwrap();validate_topology(&mesh).unwrap();assert!(mesh.vertices.len()>outline.len());
 // Every nonzero alpha pixel corner lies inside or on convex hull.
 for (x,y,p) in img.enumerate_pixels(){if p.0[3]==0{continue}for q in [Vec2::new(x as f32,y as f32),Vec2::new((x+1)as f32,(y+1)as f32)]{
  assert!(outline.iter().zip(outline.iter().cycle().skip(1)).take(outline.len()).all(|(a,b)|(*b-*a).perp_dot(q-*a)>=-0.001));
 }}
 assert!(alpha_outline(&RgbaImage::new(4,4)).is_err());
}
#[test]fn insertion_preserves_weighted_positions_and_remaps_deform(){
 let mut project=Project::empty("Mesh",Canvas{width:64,height:64});let root=project.scene.bones[0].id.clone();let child=project.add_bone("Child".into(),Some(root.clone()),Vec2::new(6.,4.),Vec2::new(12.,4.)).unwrap();
 let (slot,att)=project.add_image("Sprite".into(),&root,Texture::from_rgba(RgbaImage::from_pixel(12,12,Rgba([255;4]))).unwrap(),Transform::at(2.,3.,0.2),true).unwrap();
 let mut mesh=from_outline(12,12,&square()).unwrap();let rig=project.validate().unwrap();let pose=rig.evaluate(&project.scene,None,0.,false);
 let m=pose.slot_transform(&rig,project.scene.slot(&slot).unwrap(),project.scene.attachment(&att).unwrap()).unwrap();
 bind_vertex(&mut mesh.vertices[0],m,&rig,&pose,&[(root.clone(),0.4),(child.clone(),0.6)]).unwrap();project.replace_mesh(&att,Some(mesh),false).unwrap();
 let clip=project.add_animation("Morph",2.).unwrap();let a=project.scene.animation_mut(&clip).unwrap();a.set_deform(&att,0.,vec![[0.,0.];4]).unwrap();a.set_deform(&att,2.,vec![[1.,2.],[2.,3.],[3.,4.],[4.,5.]]).unwrap();a.set_key(&child,Property::Rotation,0.,0.).unwrap();a.set_key(&child,Property::Rotation,2.,0.7).unwrap();project.synchronize_version();
 let before=project.clone();let rig=before.validate().unwrap();let pose=rig.evaluate(&before.scene,before.scene.animation(&clip),0.,false);let attachment=before.scene.attachment(&att).unwrap();let old_mesh=attachment.mesh.as_ref().unwrap();let tri=&old_mesh.triangles[..3];let positions=pose.vertices(&rig,before.scene.slot(&slot).unwrap(),attachment).unwrap().0;let bary=[0.25,0.35,0.4];let expected=positions[tri[0]as usize]*bary[0]+positions[tri[1]as usize]*bary[1]+positions[tri[2]as usize]*bary[2];
 let i=project.insert_mesh_vertex(&att,0,bary).unwrap();assert_eq!(i,4);let rig=project.validate().unwrap();let pose=rig.evaluate(&project.scene,project.scene.animation(&clip),0.,false);let current=project.scene.attachment(&att).unwrap();let positions=pose.vertices(&rig,project.scene.slot(&slot).unwrap(),current).unwrap().0;assert!(positions[i].distance(expected)<1e-4);
 let offsets=&project.scene.animation(&clip).unwrap().deform_tracks[0].keys[1].value;assert_eq!(offsets.len(),5);let old=&before.scene.animation(&clip).unwrap().deform_tracks[0].keys[1].value;
 assert_eq!(&offsets[..4],&old[..]);let expected=tri.iter().zip(bary).map(|(i,w)|Vec2::from_array(old[*i as usize])*w).sum::<Vec2>();assert!(Vec2::from_array(offsets[i]).distance(expected)<1e-5);
 project.remove_mesh_vertex(&att,i).unwrap();assert_eq!(project.scene.animation(&clip).unwrap().deform_tracks[0].keys[1].value.as_ref(),old.as_ref());validate_topology(project.scene.attachment(&att).unwrap().mesh.as_ref().unwrap()).unwrap();
 let saved=project.clone();assert!(project.replace_mesh(&att,None,false).is_err());assert_eq!(project,saved);project.replace_mesh(&att,None,true).unwrap();project.validate().unwrap();assert_eq!(project.version,1);
}
#[test]fn failed_topology_edits_are_transactional(){
 let mut p=Project::empty("Mesh",Canvas{width:32,height:32});let root=p.scene.bones[0].id.clone();let (_,a)=p.add_image("Sprite".into(),&root,Texture::from_rgba(RgbaImage::from_pixel(12,12,Rgba([255;4]))).unwrap(),Transform::default(),true).unwrap();
 p.replace_mesh(&a,Some(from_outline(12,12,&square()).unwrap()),false).unwrap();let before=p.clone();assert!(p.insert_mesh_vertex(&a,0,[0.,0.5,0.5]).is_err());assert_eq!(p,before);assert!(p.remove_mesh_vertex(&a,999).is_err());assert_eq!(p,before);
}
#[test]fn weight_brush_normalizes_without_moving_rest_art(){
 let mut project=Project::empty("Weights",Canvas{width:64,height:64});let root=project.scene.bones[0].id.clone();
 let child=project.add_bone("Child".into(),Some(root.clone()),Vec2::new(6.,4.),Vec2::new(12.,4.)).unwrap();
 let rig=project.validate().unwrap();let pose=rig.evaluate(&project.scene,None,0.,false);let att=glam::Affine2::from_translation(Vec2::new(3.,5.));
 let mut v=Vertex{x:4.,y:6.,u:0.3,v:0.5,weights:vec![]};let expected=att.transform_point2(Vec2::new(v.x,v.y));
 paint_weight(&mut v,&root,&child,0.5,false,att,&rig,&pose).unwrap();
 assert_eq!(v.weights.len(),2);assert!((v.weights.iter().map(|w|w.weight).sum::<f32>()-1.).abs()<1e-5);
 let pos=v.weights.iter().map(|w|pose.world[rig.by_id[&w.bone]].transform_point2(Vec2::new(w.x,w.y))*w.weight).sum::<Vec2>();assert!(pos.distance(expected)<1e-5);
 paint_weight(&mut v,&root,&child,1.,true,att,&rig,&pose).unwrap();assert!(v.weights.iter().all(|w|w.bone!=child));
 let pos=v.weights.iter().map(|w|pose.world[rig.by_id[&w.bone]].transform_point2(Vec2::new(w.x,w.y))*w.weight).sum::<Vec2>();assert!(pos.distance(expected)<1e-5);
}
#[test]fn invalid_vertex_move_cannot_fold_faces(){
 let m=grid_mesh(12,12,2,2).unwrap();let incident=incident_triangles(&m,4);
 assert!(validate_move_with_incident(&m,4,Vec2::new(6.5,5.9),&incident).is_ok());
 assert!(validate_move_with_incident(&m,4,Vec2::new(0.,0.),&incident).is_err());
}
#[test]fn actual_sample_autofit_quality_avoids_skinny_fans(){
 let p=ply::sample::courier().unwrap();for name in ["Helmet","Torso"]{
  let a=p.scene.attachments.iter().find(|a|a.name==name).unwrap();let img=p.textures[&a.texture].decode().unwrap();
  let report=auto_mesh_report(&img,5,4).unwrap();let q=mesh_quality(&report.mesh);
  assert!(!report.grid_fallback,"{name}: unexpected fallback {q:?}");assert!(q.median_min_angle>=12.&&q.skinny_faces*4<=q.faces&&q.min_angle>=0.35,"{name}: {q:?}");
  validate_topology(&report.mesh).unwrap();
  for(x,y,px)in img.enumerate_pixels(){if px.0[3]==0{continue}let p=Vec2::new(x as f32+0.5,y as f32+0.5);
   assert!(report.mesh.triangles.chunks_exact(3).any(|t|{let q=t.iter().map(|i|{let v=&report.mesh.vertices[*i as usize];Vec2::new(v.x,v.y)}).collect::<Vec<_>>();let u=(q[1]-q[0]).perp_dot(p-q[0]);let v=(q[2]-q[1]).perp_dot(p-q[1]);let w=(q[0]-q[2]).perp_dot(p-q[2]);u>=-0.001&&v>=-0.001&&w>=-0.001||u<=0.001&&v<=0.001&&w<=0.001}),"{name}: alpha pixel outside mesh {x},{y}");
  }
 }
}
#[test]fn alpha_picking_respects_transparent_pixels(){
 let mut img=RgbaImage::new(4,4);img.put_pixel(1,1,Rgba([255,255,255,1]));let mask=AlphaMask::from_image(&img);
 assert!(mask.covered_uv(Vec2::new(0.375,0.375)));assert!(!mask.covered_uv(Vec2::new(0.875,0.875)));assert!(!mask.covered_uv(Vec2::new(-0.1,0.5)));
}
