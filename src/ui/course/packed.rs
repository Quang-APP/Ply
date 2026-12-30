//! Opt-in practice on artist-authored rigs. The pack is never read on startup.
//! A practice copy keeps the original textures, authored channels and notices.
use super::{practice::Exercise,build::Locate,q};
use super::super::editor::{Editor,Mode,Tree};
use ply::{document::{self,Project},model::{Animation,Interpolation,Property,Runtime,Track,Result}};
use std::path::PathBuf;

#[derive(Clone,Copy)]
struct Lab { file:&'static str, clip:&'static str, title:&'static str, source:&'static str }
fn lab(e:Exercise)->Option<Lab>{Some(match e{
 Exercise::RaptorTail=>Lab{file:"Raptor.ply",clip:"walk",title:"Raptor · tail timing study",source:"https://esotericsoftware.com/spine-examples-raptor"},
 Exercise::RaptorContact=>Lab{file:"Raptor.ply",clip:"walk",title:"Raptor · hand IK study",source:"https://esotericsoftware.com/spine-examples-raptor"},
 Exercise::SpineboyCurve=>Lab{file:"Spineboy.ply",clip:"run",title:"Spineboy · run curve study",source:"https://esotericsoftware.com/spine-examples-spineboy"},
 Exercise::AlienJump=>Lab{file:"Alien.ply",clip:"jump",title:"Alien · jump shape study",source:"https://esotericsoftware.com/spine-examples-alien"},
 Exercise::GoblinBlink=>Lab{file:"Goblin Girl.ply",clip:"walk",title:"Goblin Girl · blink study",source:"https://github.com/EsotericSoftware/spine-runtimes/tree/0cc0803ea7003a51a1939b87262c8bedb4986494/examples/goblins"},
 Exercise::SpinosaurusStagger=>Lab{file:"Spinosaurus.ply",clip:"animation",title:"Spinosaurus · stagger study",source:"https://github.com/EsotericSoftware/spine-runtimes/tree/0cc0803ea7003a51a1939b87262c8bedb4986494/examples/spinosaurus"},
 _=>return None,
})}
pub fn exercise(id:&str)->Option<Exercise>{Some(match id{
 "artist-tail"=>Exercise::RaptorTail,"artist-contact"=>Exercise::RaptorContact,
 "artist-run-curve"=>Exercise::SpineboyCurve,"artist-alien-jump"=>Exercise::AlienJump,
 "artist-blink"=>Exercise::GoblinBlink,"artist-stagger"=>Exercise::SpinosaurusStagger,
 _=>return None,
})}
pub fn reference(id:&str)->Option<&'static str>{Some(lab(exercise(id)?)?.source)}
pub fn steps(id:&str)->Option<u8>{exercise(id).map(|_|2)}
fn source_path(root:&std::path::Path,e:Exercise)->Option<PathBuf>{
 let path=root.join(lab(e)?.file);
 std::fs::symlink_metadata(&path).ok().filter(|m|m.is_file()&&m.len()<=128*1024*1024).map(|_|path)
}
fn library_dir()->Option<PathBuf>{
 #[cfg(test)]{
  if QA_MISSING.with(|v|v.get()){return None}
  return std::env::var_os("PLY_ARTIST_QA_PACK").map(PathBuf::from)
 }
 #[cfg(not(test))]{ply::artist_samples::directory()}
}
#[cfg(test)]thread_local!{static QA_MISSING:std::cell::Cell<bool>=const{std::cell::Cell::new(false)};}
#[cfg(test)]pub(super) fn qa_missing(value:bool){QA_MISSING.with(|v|v.set(value));}
pub fn available(e:Exercise)->bool{library_dir().as_deref().and_then(|root|source_path(root,e)).is_some()}
pub fn project_from(root:&std::path::Path,e:Exercise)->Result<Project>{
 let lab=lab(e).ok_or("Not an artist study.")?;
 let path=source_path(root,e).ok_or("Install the extracted artist pack in Artist samples first.")?;
 let(mut p,_)=document::load(&path)?;
 if p.notices.is_empty()||p.scene.imported_rig.is_none(){return Err("The artist file is not the required source rig.".into())}
 let i=p.scene.animations.iter().position(|a|a.name==lab.clip).ok_or("The artist file is missing the source clip.")?;
 p.scene.animations.swap(0,i);
 p.name=lab.title.into(); // Always opened as an unsaved copy by the course.
 p.validate()?;Ok(p)
}
pub fn project(e:Exercise)->Result<Project>{
 let root=library_dir().ok_or("Install the extracted artist pack in Artist samples first.")?;
 project_from(&root,e)
}
pub fn can_resume(e:Option<&Editor>,id:&str)->bool{
 let Some(e)=e else{return false};let Some(l)=exercise(id).and_then(lab)else{return false};
 e.project.name==l.title&&e.project.scene.imported_rig.is_some()&&!e.project.notices.is_empty()&&e.project.scene.animations.iter().any(|a|a.name==l.clip)
}
pub fn locate(e:&Editor,id:&str)->Option<Locate>{
 let name=match id{"artist-tail"=>"tail5","artist-run-curve"=>"torso","artist-alien-jump"=>"head","artist-stagger"=>"settings",
  "artist-blink"=>return Some(e.project.scene.slots.iter().find(|s|s.name=="eyes").map(|s|Locate::TrackSlot(s.id.clone())).unwrap_or(Locate::Tree(Tree::Slots))),
  "artist-contact"=>return Some(Locate::Tree(Tree::Ik)),_=>return None};
 let property=match id{"artist-tail"|"artist-run-curve"=>Some(Property::Rotation),"artist-alien-jump"=>Some(Property::ScaleX),_=>None};
 Some(e.project.scene.bones.iter().find(|b|b.name==name).map(|b|Locate::TrackBone(b.id.clone(),property)).unwrap_or(Locate::Timeline))
}
pub fn cue(id:&str,p:u8)->&'static str{match (id,p){
 ("artist-tail",0)=>q("Animate walk. Select tail5 / Rotation. Select the 0.40 s key; set Time (s) to 0.467.","Hoạt ảnh walk. Chọn tail5 / Góc xoay. Chọn key 0,40 giây; đặt Thời gian = 0,467."),
 ("artist-tail",_)=>q("Scrub to about 0.85 s. Compare how the tail follows the body; play through the loop seam.","Kéo đến khoảng 0,85 giây. Xem đuôi nối tiếp thân; phát qua điểm nối vòng lặp."),
 ("artist-contact",0)=>q("Setup / Constraints. Select spineboy-front-arm-ik. Set Mix to 0; inspect the hand on the horn.","Thiết lập / Ràng buộc. Chọn spineboy-front-arm-ik. Đặt Mix = 0; nhìn tay nắm sừng."),
 ("artist-contact",_)=>q("Restore Mix to 1. Observe the hand returning to its target.","Đặt lại Mix = 1. Quan sát tay trở lại mục tiêu."),
 ("artist-run-curve",0)=>q("Animate run. Select torso / Rotation at 0.10 s. Change its Interpolation to Linear.","Hoạt ảnh run. Chọn torso / Góc xoay tại 0,10 giây. Đổi Nội suy thành Tuyến tính."),
 ("artist-run-curve",_)=>q("Show graph. Scrub to about 0.18 s, then compare the Bézier reference.","Hiện đồ thị. Kéo tới khoảng 0,18 giây rồi so với tham khảo Bézier."),
 ("artist-alien-jump",0)=>q("Animate jump. Select head / Scale X at 0.433 s; set Value to 1.35.","Hoạt ảnh jump. Chọn head / Scale X tại 0,433 giây; đặt Giá trị = 1,35."),
 ("artist-alien-jump",_)=>q("Scrub to about 0.60 s. Compare the settling head with the original action.","Kéo đến khoảng 0,60 giây. So sánh đầu hồi thế với động tác gốc."),
 ("artist-blink",0)=>q("Animate walk. In the eyes slot, select its attachment key at 0.70 s; set Time to 0.667 s.","Hoạt ảnh walk. Trong slot eyes, chọn key ảnh gắn tại 0,70 giây; đặt Thời gian = 0,667."),
 ("artist-blink",_)=>q("Scrub to 0.90 s. The eye overlay is removed at 0.80 s; the walk remains intact.","Kéo tới 0,90 giây. Ảnh mắt bị bỏ tại 0,80; dáng bước vẫn nguyên."),
 ("artist-stagger",0)=>q("Animate animation. Select settings. On its bone Summary row drag the 2.10 s diamond to 2.167 s (both Scale keys).","Hoạt ảnh animation. Chọn settings. Kéo hình thoi Tổng hợp của xương từ 2,10 đến 2,167 giây (hai key tỷ lệ)."),
 ("artist-stagger",_)=>q("Scrub to 2.50 s and compare the menu button's return with its source timing.","Kéo tới 2,50 giây và so nút menu trở lại với nhịp gốc."),
 _=>"",
}}
pub fn result(id:&str,p:u8)->&'static str{
 if p!=0{return match id{
 "artist-contact"=>q("The imported two-link constraint restores contact without altering textures or animation.","Ràng buộc hai xương gốc khôi phục tiếp xúc, không sửa texture hay hoạt ảnh."),
 "artist-run-curve"=>q("The graph and movement between the keys differ; the two keyed poses stay the same.","Đường cong và chuyển động giữa key đổi; hai dáng đã key giữ nguyên."),
 _=>q("The changed channel is checked against the source key count and neighboring poses.","Kênh đã sửa được kiểm tra theo số key gốc và các dáng kề."),
 }}
 match id{
 "artist-tail"=>q("One tail rotation key arrives 67 ms later. Other tail5 keys, values and loop endpoints are preserved.","Một key xoay đuôi đến muộn 67 ms. Các key tail5 khác, giá trị và hai đầu vòng lặp giữ nguyên."),
 "artist-contact"=>q("The chain stops following its target. This is a Setup constraint comparison, not a keyed hand release.","Chuỗi xương ngừng theo mục tiêu. Đây là so ràng buộc trong Thiết lập, không phải animate nhả tay."),
 "artist-run-curve"=>q("Only one curve segment changes from Bézier to Linear.","Chỉ một đoạn đường cong đổi từ Bézier sang Tuyến tính."),
 "artist-alien-jump"=>q("The mid-action stretch is smaller; neighboring poses and original timing remain.","Độ giãn giữa động tác nhỏ hơn; các dáng kề và nhịp gốc giữ nguyên."),
 "artist-blink"=>q("The eye closes earlier, but reopens at the same authored key.","Mắt nhắm sớm hơn, nhưng mở lại ở key gốc."),
 "artist-stagger"=>q("Both scale channels remain aligned; the pause begins 67 ms later.","Hai kênh tỷ lệ vẫn đồng bộ; nhịp dừng bắt đầu muộn 67 ms."),
 _=>"",
 }}
pub fn rationale(id:&str)->&'static str{match id{
 "artist-tail"=>q("Follow-through travels down the tail at different times. A small delay can change weight without adding keys.","Chuyển động nối tiếp truyền dọc đuôi ở các nhịp khác nhau. Độ trễ nhỏ đổi cảm giác trọng lượng mà không thêm key."),
 "artist-contact"=>q("The rider's hand is controlled independently by a target and the elbow chain. This makes contact easier to maintain.","Tay người cưỡi có mục tiêu và chuỗi khuỷu riêng. Nhờ vậy giữ tiếp xúc dễ hơn."),
 "artist-run-curve"=>q("Pose timing establishes the run; its Bézier tangents change acceleration within each existing interval.","Nhịp dáng tạo bước chạy; tiếp tuyến Bézier đổi gia tốc trong từng đoạn có sẵn."),
 "artist-alien-jump"=>q("Stretch is directional. Smaller amplitude can maintain silhouette without changing the jump's duration.","Độ giãn có hướng. Biên độ nhỏ hơn giữ đường viền mà không đổi độ dài nhảy."),
 "artist-blink"=>q("Attachments are discrete. Hold a closed-eye overlay just long enough to be readable without interrupting the cycle.","Ảnh gắn đổi rời rạc. Giữ ảnh mắt nhắm vừa đủ thấy mà không ngắt chu kỳ."),
 "artist-stagger"=>q("A hold between keyed scales helps sell a button's squash and return. Keep X and Y synchronized.","Nhịp giữ giữa các key tỷ lệ làm nút co giãn và hồi rõ hơn. Giữ X và Y đồng bộ."),
 _=>"",
}}
fn track<'a>(s:&Runtime,a:&'a Animation,bone:&str,property:Property)->Option<&'a Track>{let b=&s.bones.iter().find(|b|b.name==bone)?.id;a.tracks.iter().find(|t|&t.bone==b&&t.property==property)}
fn close(a:f32,b:f32,d:f32)->bool{(a-b).abs()<=d}
fn matches_track(t:Option<&Track>,times:&[f32],values:&[f32])->bool{
 t.is_some_and(|t|t.keys.len()==times.len()&&t.keys.len()==values.len()&&t.keys.iter().zip(times.iter().zip(values)).all(|(k,(&tt,&v))|close(k.time,tt,0.012)&&close(k.value,v,0.002)))
}
fn matches_edit(s:&Runtime,a:&Animation,id:&str)->bool{
 let duration=match id{"artist-tail"=>1.2667,"artist-run-curve"|"artist-alien-jump"=>0.6667,"artist-blink"=>1.,"artist-stagger"=>3.6667,_=>return false};
 if !close(a.duration,duration,0.001){return false}
 match id{
 "artist-tail"=>matches_track(track(s,a,"tail5",Property::Rotation),&[0.,0.0667,0.1667,0.4667,0.7,1.0333,1.2667],&[0.05026548,0.09669124,0.03909538,-0.20507619,0.09669124,-0.20333086,0.05026548])&&a.looping,
 "artist-run-curve"=>{let t=track(s,a,"torso",Property::Rotation);matches_track(t,&[0.,0.1,0.2667,0.3333,0.4667,0.6,0.6667],&[-1.137431,-1.089435,-1.155757,-1.13778,-1.089609,-1.154186,-1.137431])&&t.is_some_and(|t|t.keys.iter().enumerate().all(|(i,k)|k.interpolation==if i==1||i==6{Interpolation::Linear}else{Interpolation::Bezier}))},
 "artist-alien-jump"=>matches_track(track(s,a,"head",Property::ScaleX),&[0.,0.0667,0.4333,0.5,0.6667],&[1.,0.891,1.35,1.09,1.])&&!a.looping,
 "artist-blink"=>s.slots.iter().find(|s|s.name=="eyes").and_then(|sl|a.attachment_tracks.iter().find(|t|t.slot==sl.id)).is_some_and(|t|t.keys.len()==2&&close(t.keys[0].time,0.6667,0.012)&&t.keys[0].value.as_deref()==Some("attachment:5")&&close(t.keys[1].time,0.8,0.001)&&t.keys[1].value.is_none())&&a.looping,
 "artist-stagger"=>[Property::ScaleX,Property::ScaleY].into_iter().all(|prop|{
  let t=track(s,a,"settings",prop);matches_track(t,&[1.8667,2.1667,2.3667,2.6],&[1.,1.23,1.23,1.])&&t.is_some_and(|t|t.keys[1].interpolation==Interpolation::Step)
 }),
 _=>false,
}}
fn compare_at(id:&str)->f32{match id{"artist-tail"=>0.85,"artist-run-curve"=>0.18,"artist-alien-jump"=>0.6,"artist-blink"=>0.90,"artist-stagger"=>2.50,_=>0.}}
#[derive(Default)]pub struct State{phase:u8}
impl State{
 pub fn phase(&self)->u8{self.phase}
 pub fn update(&mut self,e:&Editor,id:&str)->bool{
  if !can_resume(Some(e),id){self.phase=0;return false}
  if id=="artist-contact"{
   if e.mode!=Mode::Setup{return false}
   let Some(c)=e.project.scene.imported_rig.as_ref().and_then(|r|r.ik.iter().find(|c|c.id=="spineboy-front-arm-ik"))else{return false};
   if self.phase==0&&c.mix<=0.01{self.phase=1;}
   return self.phase==1&&c.mix>=0.99
  }
  let Some(l)=exercise(id).and_then(lab)else{return false};
  let Some(a)=e.current_animation().filter(|a|a.name==l.clip)else{self.phase=0;return false};
  if e.mode!=Mode::Animate||e.mix_open{return false}
  if !matches_edit(&e.project.scene,a,id){self.phase=0;return false}
  if self.phase==0{self.phase=1;return false}
  let graph_ok=id!="artist-run-curve"||e.graph&&e.key.and_then(|k|a.tracks.get(k.track)).is_some_and(|t|track(&e.project.scene,a,"torso",Property::Rotation).is_some_and(|expected|t.bone==expected.bone&&t.property==expected.property));
  !e.pose_dirty&&close(e.time,compare_at(id),0.055)&&graph_ok
 }
}

#[cfg(test)]mod tests{
 use super::*;
 #[test]fn source_copies_and_exact_edits_if_pack_supplied(){
  // The commercial CI build has no private art. Local opt-in QA uses this
  // path to verify the real pinned, separately distributed source projects.
  let Some(root)=std::env::var_os("PLY_ARTIST_QA_PACK").map(PathBuf::from)else{return};
  for (id,bone,property,i,time,value) in [
   ("artist-tail","tail5",Property::Rotation,3,Some(0.4667),None),
   ("artist-run-curve","torso",Property::Rotation,1,None,None),
   ("artist-alien-jump","head",Property::ScaleX,2,None,Some(1.35)),
   ("artist-stagger","settings",Property::ScaleX,1,Some(2.1667),None),
  ]{
   let ex=exercise(id).unwrap();let l=lab(ex).unwrap();let path=source_path(&root,ex).unwrap();let before=std::fs::read(&path).unwrap();
   let mut p=project_from(&root,ex).unwrap();assert_eq!(p.scene.animations[0].name,l.clip);assert!(!matches_edit(&p.scene,&p.scene.animations[0],id));
   let bone_id=p.scene.bones.iter().find(|b|b.name==bone).unwrap().id.clone();
   for t in &mut p.scene.animations[0].tracks{if t.bone==bone_id&&(t.property==property||id=="artist-stagger"&&t.property==Property::ScaleY){
    if let Some(time)=time{t.keys[i].time=time}if let Some(value)=value{t.keys[i].value=value}if id=="artist-run-curve"{t.keys[i].interpolation=Interpolation::Linear}
   }}
   p.validate().unwrap();assert!(matches_edit(&p.scene,&p.scene.animations[0],id),"{}",id);
   assert_eq!(before,std::fs::read(path).unwrap());let bytes=serde_json::to_vec(&p).unwrap();let persisted:Project=serde_json::from_slice(&bytes).unwrap();assert!(matches_edit(&persisted.scene,&persisted.scene.animations[0],id));assert_eq!(p.notices,persisted.notices);
  }
  let mut p=project_from(&root,Exercise::GoblinBlink).unwrap();assert!(!matches_edit(&p.scene,&p.scene.animations[0],"artist-blink"));
  let slot=p.scene.slots.iter().find(|s|s.name=="eyes").unwrap().id.clone();p.scene.animations[0].attachment_tracks.iter_mut().find(|t|t.slot==slot).unwrap().keys[0].time=0.6667;
  p.validate().unwrap();assert!(matches_edit(&p.scene,&p.scene.animations[0],"artist-blink"));
  let p=project_from(&root,Exercise::RaptorContact).unwrap();assert!(p.scene.imported_rig.as_ref().unwrap().ik.iter().any(|c|c.id=="spineboy-front-arm-ik"&&close(c.mix,1.,0.001)));
 }
 #[test]fn missing_pack_is_actionable(){let path=std::path::Path::new("/__ply_artist_pack_missing__");assert!(source_path(path,Exercise::RaptorTail).is_none());assert!(project_from(path,Exercise::RaptorTail).unwrap_err().contains("Install the extracted artist pack"));}
}
