//! Actual Editor UI hit testing; optional software screenshots from its epaint
//! primitives are local QA only, never substitutes for the X11 release gate.
use super::*;
use egui::{ColorImage,FullOutput,TextureId};
use std::{collections::HashMap,fs,path::Path};
pub(super) fn frame(ctx:&Context,e:&mut Editor,f:&mut eframe::Frame,size:Vec2,events:Vec<egui::Event>)->FullOutput{
 ctx.run_ui(egui::RawInput{screen_rect:Some(Rect::from_min_size(Pos2::ZERO,size)),events,..Default::default()},|ui|eframe::App::ui(e,ui,f))
}
pub(super) fn find_text(out:&FullOutput,name:&str)->Option<Pos2>{
 fn find(s:&egui::Shape,name:&str)->Option<Pos2>{match s{
  egui::Shape::Text(t)if t.galley.text()==name=>Some(t.visual_bounding_rect().center()),
  egui::Shape::Vec(items)=>items.iter().find_map(|s|find(s,name)),_=>None
 }}
 out.shapes.iter().rev().find_map(|v|find(&v.shape,name))
}
#[derive(Default)]pub(super) struct Capture{textures:HashMap<TextureId,ColorImage>}
impl Capture{
 pub(super) fn output(&mut self,ctx:&Context,mut out:FullOutput,size:Vec2,dest:Option<&Path>){
  for (id,deltas)in &out.textures_delta.set{for delta in deltas{
   let egui::ImageData::Color(image)=&delta.image;
   if let Some([x,y])=delta.pos{
    if let Some(tex)=self.textures.get_mut(id){for j in 0..image.height(){for i in 0..image.width(){if x+i<tex.width()&&y+j<tex.height(){tex[(x+i,y+j)]=image[(i,j)]}}}}
   }else{self.textures.insert(*id,(**image).clone());}
  }}
  let primitives=ctx.tessellate(std::mem::take(&mut out.shapes),out.pixels_per_point);
  assert!(!primitives.is_empty());
  let mut target=dest.map(|_|image::RgbImage::from_pixel(size.x as u32,size.y as u32,image::Rgb([0,0,0])));
  for item in primitives{if let egui::epaint::Primitive::Mesh(m)=item.primitive{
   assert!(m.vertices.iter().all(|v|v.pos.x.is_finite()&&v.pos.y.is_finite()));
   let Some(buf)=&mut target else{continue};let Some(tex)=self.textures.get(&m.texture_id)else{continue};
   let clip=item.clip_rect.intersect(Rect::from_min_size(Pos2::ZERO,size));
   for triangle in m.indices.chunks_exact(3){
    let a=m.vertices[triangle[0]as usize];let b=m.vertices[triangle[1]as usize];let c=m.vertices[triangle[2]as usize];
    let ab=b.pos-a.pos;let ac=c.pos-a.pos;let area=ab.x*ac.y-ab.y*ac.x;if area.abs()<1.0e-6{continue}
    let x0=a.pos.x.min(b.pos.x).min(c.pos.x).floor().max(clip.min.x).max(0.)as u32;
    let y0=a.pos.y.min(b.pos.y).min(c.pos.y).floor().max(clip.min.y).max(0.)as u32;
    let x1=a.pos.x.max(b.pos.x).max(c.pos.x).ceil().min(clip.max.x).min(size.x).max(0.)as u32;
    let y1=a.pos.y.max(b.pos.y).max(c.pos.y).ceil().min(clip.max.y).min(size.y).max(0.)as u32;
    let colors=[a.color.to_array(),b.color.to_array(),c.color.to_array()];
    for y in y0..y1{for x in x0..x1{
     let d=pos2(x as f32+0.5,y as f32+0.5)-a.pos;
     let u=(d.x*ac.y-d.y*ac.x)/area;let v=(ab.x*d.y-ab.y*d.x)/area;let w=1.-u-v;
     if u<0.||v<0.||w<0.{continue}
     let uv=pos2(a.uv.x*w+b.uv.x*u+c.uv.x*v,a.uv.y*w+b.uv.y*u+c.uv.y*v);
     let tx=(uv.x*tex.width()as f32).floor().clamp(0.,(tex.width()-1)as f32)as usize;
     let ty=(uv.y*tex.height()as f32).floor().clamp(0.,(tex.height()-1)as f32)as usize;
     let pixel=tex[(tx,ty)].to_array();
     let ch: [f32;4]=std::array::from_fn(|k|((colors[0][k]as f32*w+colors[1][k]as f32*u+colors[2][k]as f32*v)/255.)*pixel[k]as f32);
     let dst=buf.get_pixel_mut(x,y);for k in 0..3{dst.0[k]=(ch[k]+dst.0[k]as f32*(1.-ch[3]/255.)).round().clamp(0.,255.)as u8;}
    }}
   }
  }}
  if let (Some(buf),Some(path))=(target,dest){buf.save(path).unwrap();}
  for id in &out.textures_delta.free{self.textures.remove(id);}out.textures_delta.clear();
 }
}
fn neutral_project()->Project{
 let mut p=Project::empty("Neutral artist QA",Canvas{width:320,height:240});let root=p.scene.bones[0].id.clone();
 p.scene.imported_rig=Some(ply::fidelity::ImportedRig::default());
 let tex=Texture::from_rgba(image::RgbaImage::from_fn(80,80,|x,y|if (x as i32-40).pow(2)+(y as i32-40).pow(2)<1600{image::Rgba([55,180,180,255])}else{image::Rgba([0,0,0,0])})).unwrap();
 p.add_image("Circle".into(),&root,tex,Transform::at(120.,80.,0.),true).unwrap();
 let clip=p.add_animation("Arc",1.).unwrap();let a=p.scene.animation_mut(&clip).unwrap();a.set_key(&root,Property::Y,0.,0.).unwrap();a.set_key(&root,Property::Y,0.5,30.).unwrap();a.set_key(&root,Property::Y,1.,0.).unwrap();
 p.notices.insert("LICENSE.txt".into(),"Asset-free original test fixture.".into());p.synchronize_version();p
}
#[test]fn artist_gallery_opens_editable_copy_and_renders_authored_pose(){
 let base=std::env::temp_dir().join(format!("ply-art-ui-{}-{}",std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
 let pack=base.join("pack");let installed=base.join("installed");fs::create_dir_all(&pack).unwrap();
 let sample=neutral_project();document::save(&pack.join("Neutral Study.ply"),&sample,None).unwrap();
 let external=std::env::var_os("PLY_ARTIST_UI_QA_PACK").map(PathBuf::from);let pack=external.as_deref().unwrap_or(&pack);
 let report=ply::artist_samples::install_pack(pack,&installed).unwrap();assert!(report.installed>0);assert!(report.failures.is_empty(),"{:?}",report.failures);
 let samples=ply::artist_samples::list(&installed).unwrap();let choice=samples.iter().find(|s|s.title.contains("Raptor")).unwrap_or(&samples[0]).clone();
  let outdir=std::env::var_os("PLY_ARTIST_UI_QA_DIR").map(PathBuf::from);if let Some(out)=&outdir{fs::create_dir_all(out).unwrap();}
 for (size,dark,vi,label) in [(vec2(1360.,850.),true,false,"en-dark"),(vec2(820.,560.),false,true,"vi-compact-light")]{
  let choice=if vi{samples.last().unwrap_or(&choice).clone()}else{choice.clone()};let original=fs::read(&choice.path).unwrap();
  let ctx=Context::default();let cc=eframe::CreationContext::_new_kittest(ctx.clone());let mut e=Editor::new(&cc,None,dark,vi);let mut f=eframe::Frame::_new_kittest();let mut capture=Capture::default();
  e.artist_samples=samples.clone();e.dialog=Some(Dialog::Artists);
  let mut point=None;
  for i in 0..30{let o=frame(&ctx,&mut e,&mut f,size,vec![]);point=find_text(&o,&choice.title).or(point);let dest=outdir.as_ref().filter(|_|i==29).map(|p|p.join(format!("gallery-{label}.png")));capture.output(&ctx,o,size,dest.as_deref());std::thread::sleep(Duration::from_millis(5));}
  let point=point.expect("visible artist sample row");assert!(Rect::from_min_size(Pos2::ZERO,size).contains(point));assert!(matches!(e.dialog,Some(Dialog::Artists)));
  for pressed in [true,false]{
   let out=frame(&ctx,&mut e,&mut f,size,vec![egui::Event::PointerMoved(point),egui::Event::PointerButton{pos:point,button:egui::PointerButton::Primary,pressed,modifiers:egui::Modifiers::NONE}]);capture.output(&ctx,out,size,None);
  }
  let until=Instant::now()+Duration::from_secs(8);while e.busy()&&Instant::now()<until{capture.output(&ctx,frame(&ctx,&mut e,&mut f,size,vec![]),size,None);std::thread::sleep(Duration::from_millis(10));}
  assert!(!e.busy());assert_eq!(e.mode,Mode::Animate);assert!(e.path.is_none());assert_eq!(e.project.scene.version,IMPORTED_VERSION);assert!(e.project.scene.imported_rig.is_some());assert_eq!(e.project.name,document::load(&choice.path).unwrap().0.name,"clicked selected sample");
  let before=e.project.clone();e.set_time((0.4f32).min(e.duration()));e.show_bones=false;e.show_grid=false;
  for i in 0..160{let o=frame(&ctx,&mut e,&mut f,size,vec![]);let last=e.preview_status().is_none()&&i>3||i==159;let dest=outdir.as_ref().filter(|_|last).map(|p|p.join(format!("sample-{label}.png")));capture.output(&ctx,o,size,dest.as_deref());if last{break}std::thread::sleep(Duration::from_millis(10));}
  assert_eq!(e.pose.skipped_ik,0);assert!(!e.draw.items.is_empty());
  // Keep a stable camera through every 60fps phase, without clipping a
  // moving attachment. The neutral CI test covers the same contract
  // when the separately delivered artist projects are unavailable.
  let camera=e.camera;let canvas=e.project.scene.canvas;let center=GVec::new(canvas.width as f32*0.5,canvas.height as f32*0.5);let duration=e.duration();
  for i in 0..=(duration*60.).ceil() as usize{e.set_time((i as f32/60.).min(duration));e.ensure_pose();assert_eq!(camera.pan,e.camera.pan);assert_eq!(camera.zoom,e.camera.zoom);assert_eq!(e.pose.skipped_ik,0);
   for d in e.draw.items.iter().filter(|d|d.visible&&d.color[3]>0.){for &p in &d.positions{let offset=camera.pan+vec2(p.x-center.x,p.y-center.y)*camera.zoom;assert!(offset.x.abs()<=camera.last_size.x*0.5+0.1&&offset.y.abs()<=camera.last_size.y*0.5+0.1,"artist viewport cropped: {offset:?} / {:?}",camera.last_size);}}
  }
  assert_eq!(e.project,before,"scrub must not bake keys");
  let id=e.project.scene.animations[0].id.clone();let root=e.project.scene.bones[0].id.clone();
  assert!(e.edit(false,|p|{let a=p.scene.animation_mut(&id).unwrap();a.set_key(&root,Property::X,0.25,123.)?;Ok(())}));
  assert!(e.dirty());e.undo();assert_eq!(e.project,before);e.redo();assert_ne!(e.project,before);
  let save=base.join(format!("edited-{label}.ply"));document::save(&save,&e.project,None).unwrap();assert_eq!(document::load(&save).unwrap().0,e.project);
  assert_eq!(fs::read(&choice.path).unwrap(),original,"sample library must not be overwritten");
  e.dialog=Some(Dialog::Artists);e.say("Artist import failed. ".repeat(200),true);
  let mut found=None;for _ in 0..4{let o=frame(&ctx,&mut e,&mut f,size,vec![]);found=find_text(&o,tr("Install artist pack…")).or(found);capture.output(&ctx,o,size,None);}
  if let Some(point)=found{assert!(Rect::from_min_size(Pos2::ZERO,size).contains(point),"compact failure dialog CTA");}

 }
 assert_eq!(ply::artist_samples::list(&installed).unwrap(),samples,"reopen library from disk");
 let _=fs::remove_dir_all(base);
}
