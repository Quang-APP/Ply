//! Actual Learn dock interactions in the eframe editor, including worker-open,
//! reference preservation, optional missing-pack navigation and committed edits.
use super::*;
use super::artist_ui_tests::{frame,find_text,Capture};

fn ui_frame(ctx:&Context,e:&mut Editor,f:&mut eframe::Frame,size:Vec2,capture:&mut Capture,events:Vec<egui::Event>,path:Option<&std::path::Path>){
 capture.output(ctx,frame(ctx,e,f,size,events),size,path)
}
fn click(ctx:&Context,e:&mut Editor,f:&mut eframe::Frame,size:Vec2,cap:&mut Capture,text:&str){
 let mut point=None;
 for _ in 0..5{let o=frame(ctx,e,f,size,vec![]);point=find_text(&o,text).or(point);cap.output(ctx,o,size,None);}
 let p=point.unwrap_or_else(||panic!("missing clickable label: {text}"));
 assert!(Rect::from_min_size(Pos2::ZERO,size).contains(p),"hidden control {text} {p:?}");
 for pressed in [true,false]{ui_frame(ctx,e,f,size,cap,vec![egui::Event::PointerMoved(p),egui::Event::PointerButton{pos:p,button:egui::PointerButton::Primary,pressed,modifiers:egui::Modifiers::NONE}],None);}
}
fn settle(ctx:&Context,e:&mut Editor,f:&mut eframe::Frame,size:Vec2,cap:&mut Capture){
 let until=Instant::now()+Duration::from_secs(8);
 loop{ui_frame(ctx,e,f,size,cap,vec![],None);if !e.busy(){break}assert!(Instant::now()<until,"course worker hung");std::thread::sleep(Duration::from_millis(10));}
}
fn assert_fit_no_crop(e:&Editor){
 assert!(e.camera.auto_fit);
 let c=e.project.scene.canvas;let center=vec2(c.width as f32,c.height as f32)*0.5;
 let half=e.camera.last_size*0.5;
 for d in &e.draw.items{if !d.visible||d.color[3]<=0.{continue}for p in &d.positions{
  let screen=(vec2(p.x,p.y)-center)*e.camera.zoom+e.camera.pan;
  assert!(screen.x.abs()<=half.x+0.5&&screen.y.abs()<=half.y+0.5,"artist geometry cropped: {screen:?} viewport {half:?}");
 }}
}
fn capture_final(ctx:&Context,e:&mut Editor,f:&mut eframe::Frame,size:Vec2,cap:&mut Capture,label:&str){
 let out=std::env::var_os("PLY_ARTIST_UI_QA_DIR").map(PathBuf::from);
 if let Some(d)=&out{std::fs::create_dir_all(d).unwrap();}
 for i in 0..120{
  let o=frame(ctx,e,f,size,vec![]);let last=i>=4&&e.preview_status().is_none()||i==119;
  let path=out.as_ref().filter(|_|last).map(|d|d.join(format!("course-{label}.png")));
  cap.output(ctx,o,size,path.as_deref());if last{break}std::thread::sleep(Duration::from_millis(10));
 }
}
#[test]fn artist_course_missing_pack_and_real_live_checks(){
 let has_pack=std::env::var_os("PLY_ARTIST_QA_PACK").is_some();
 for (size,dark,vi,lesson,label) in [(vec2(1360.,850.),true,false,"artist-tail","en-tail"),(vec2(1000.,640.),false,true,"artist-run-curve","vi-run-compact")]{
  let ctx=Context::default();let cc=eframe::CreationContext::_new_kittest(ctx.clone());let mut e=Editor::new(&cc,None,dark,vi);let mut f=eframe::Frame::_new_kittest();let mut cap=Capture::default();
  e.learn=Some(course::Course::qa_lesson(lesson));e.learn_open=true;course::Course::qa_missing_pack(true);
  capture_final(&ctx,&mut e,&mut f,size,&mut cap,&format!("missing-{label}"));
  click(&ctx,&mut e,&mut f,size,&mut cap,if vi{"Cài gói mẫu"}else{"Install samples"});
  assert!(matches!(e.dialog,Some(Dialog::Artists)));assert!(e.learn_open);
  assert_eq!(e.learn.as_ref().unwrap().qa_progress(),(None,false,0));e.dialog=None;
  // Missing pack allows skipping, and never grades the lab as complete.
  click(&ctx,&mut e,&mut f,size,&mut cap,if vi{"Để sau"}else{"Skip for now"});
  assert_eq!(e.learn.as_ref().unwrap().qa_progress().2,0);
  course::Course::qa_missing_pack(false);
  if !has_pack{continue}
  e.learn=Some(course::Course::qa_lesson(lesson));
  click(&ctx,&mut e,&mut f,size,&mut cap,if vi{"Mở bài luyện gốc"}else{"Open artist practice"});
  settle(&ctx,&mut e,&mut f,size,&mut cap);
  assert!(e.path.is_none()&&e.project.scene.imported_rig.is_some());
  assert!(!e.project.notices.is_empty());let source=e.project.clone();
  assert_eq!(e.learn.as_ref().unwrap().qa_progress(),(Some(0),false,0));
  click(&ctx,&mut e,&mut f,size,&mut cap,if vi{"Hoạt ảnh"}else{"Animate"});
  assert_eq!(e.mode,Mode::Animate);
  click(&ctx,&mut e,&mut f,size,&mut cap,if vi{"Tìm kênh đích"}else{"Find target track"});
  assert!(e.only_selected&&e.selected_bone().and_then(|id|e.project.scene.bone(&id)).is_some_and(|b|b.name==if vi{"torso"}else{"tail5"}));
  let target=e.selected_bone().unwrap();let idx=e.current_animation().unwrap().tracks.iter().position(|t|t.bone==target&&t.property==Property::Rotation).unwrap();
  e.timeline_select(TimelineKey{track:TimelineTrack::Bone(idx),key:if vi{1}else{3}},Selection::Bone(target),false);
  capture_final(&ctx,&mut e,&mut f,size,&mut cap,label);assert_fit_no_crop(&e);
  // Scrub and unrelated committed edits cannot grade an unchanged source.
  e.set_time(if vi{0.18}else{0.85});settle(&ctx,&mut e,&mut f,size,&mut cap);
  assert_eq!(e.learn.as_ref().unwrap().qa_progress(),(Some(0),false,0));
  let root=e.project.scene.bones[0].id.clone();let aid=e.anim.clone().unwrap();
  assert!(e.edit(false,|p|{p.scene.animation_mut(&aid).unwrap().set_key(&root,Property::X,0.25,111.)?;Ok(())}));
  settle(&ctx,&mut e,&mut f,size,&mut cap);assert_eq!(e.learn.as_ref().unwrap().qa_progress(),(Some(0),false,0));e.undo();
  // Commit the exact edit through the real Editor, then use the live
  // timeline/graph and playhead (not a separate demo or baked animation).
  let bone=e.project.scene.bones.iter().find(|b|b.name==if vi{"torso"}else{"tail5"}).unwrap().id.clone();
  assert!(e.edit(false,|p|{let a=p.scene.animation_mut(&aid).unwrap();let i=a.tracks.iter().position(|t|t.bone==bone&&t.property==Property::Rotation).unwrap();
   if vi{a.tracks[i].keys[1].interpolation=Interpolation::Linear;}else{a.move_key(i,3,0.4667)?;}Ok(())}));
  e.set_time(if vi{0.1}else{0.4667});settle(&ctx,&mut e,&mut f,size,&mut cap);
  assert_eq!(e.learn.as_ref().unwrap().qa_progress(),(Some(1),false,0));
  let edited=e.project.clone();
  // Saved practice is an independent .ply, with notices; installed original
  // remains the reference. The source comparison must not alter edited keys.
  let tmp=std::env::temp_dir().join(format!("ply-course-{label}-{}.ply",std::process::id()));
  document::save(&tmp,&edited,None).unwrap();assert_eq!(document::load(&tmp).unwrap().0,edited);std::fs::remove_file(&tmp).unwrap();
  e.perform_pending(&ctx,Pending::CourseReference(if vi{course::Exercise::SpineboyCurve}else{course::Exercise::RaptorTail}));
  settle(&ctx,&mut e,&mut f,size,&mut cap);assert_eq!(e.project,source);
  click(&ctx,&mut e,&mut f,size,&mut cap,if vi{"Trở lại bài luyện"}else{"Return to practice"});settle(&ctx,&mut e,&mut f,size,&mut cap);
  assert_eq!(e.project,edited);
  if vi{e.graph=true;let wrong=e.current_animation().unwrap().tracks.iter().position(|t|t.bone!=bone).unwrap();let other=e.current_animation().unwrap().tracks[wrong].bone.clone();e.timeline_select(TimelineKey{track:TimelineTrack::Bone(wrong),key:0},Selection::Bone(other),false);e.set_time(0.18);settle(&ctx,&mut e,&mut f,size,&mut cap);assert!(!e.learn.as_ref().unwrap().qa_progress().1,"wrong graph track must not pass");let i=e.current_animation().unwrap().tracks.iter().position(|t|t.bone==bone&&t.property==Property::Rotation).unwrap();e.timeline_select(TimelineKey{track:TimelineTrack::Bone(i),key:1},Selection::Bone(bone.clone()),false);}
  e.graph=vi;e.set_time(if vi{0.18}else{0.85});
  for _ in 0..4{settle(&ctx,&mut e,&mut f,size,&mut cap);}
  assert_eq!(e.learn.as_ref().unwrap().qa_progress(),(Some(1),true,0));
  capture_final(&ctx,&mut e,&mut f,size,&mut cap,&format!("checked-{label}"));assert_fit_no_crop(&e);
  click(&ctx,&mut e,&mut f,size,&mut cap,if vi{"Bài tiếp theo"}else{"Next lesson"});
  assert_eq!(e.learn.as_ref().unwrap().qa_progress().2,1);
 }
}
