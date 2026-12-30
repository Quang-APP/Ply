//! Guided construction projects. Art is a licensed source pose, baked into
//! separate rigid art layers only on explicit import. Every bone, binding and
//! animation key is authored by the learner in the real editor.
use super::{practice::{Exercise,PRIVATE_ART},plan::Text};
use super::super::editor::{Editor,Mode,Tree};
use ply::{document::{self,Project,Texture,RasterCache},model::*};
use glam::Vec2;
use std::collections::HashMap;

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Kit{Humanoid,Owl}
impl Kit{
 pub fn available(self)->bool{self==Self::Humanoid||PRIVATE_ART}
 pub fn id(self)->&'static str{match self{Self::Humanoid=>"build-klea",Self::Owl=>"build-owl"}}
 pub fn name(self)->&'static str{match self{Self::Humanoid=>"Klea · build your rig",Self::Owl=>"Owl · build your rig"}}
 pub fn title(self)->Text{match self{Self::Humanoid=>Text("Build a humanoid","Tạo rig người"),Self::Owl=>Text("Rig a perched owl","Tạo rig cú đậu cành")}}
 pub fn credit(self)->&'static str{match self{Self::Humanoid=>"Klea · Skadii · CC BY 4.0",Self::Owl=>"Owl · Esoteric Software · noncommercial"}}
 pub fn blank(self)->Project{Project::empty(self.name(),match self{Self::Humanoid=>Canvas{width:858,height:2192},Self::Owl=>Canvas{width:1750,height:1600}})}
 pub fn source(self)->Exercise{match self{Self::Humanoid=>Exercise::Klea,Self::Owl=>Exercise::Owl}}
 pub fn start(self)->Exercise{match self{Self::Humanoid=>Exercise::BuildKlea,Self::Owl=>Exercise::BuildOwl}}
 pub fn joints(self)->&'static [Joint]{match self{Self::Humanoid=>HUMANOID,Self::Owl=>OWL}}
 pub fn motion_bone(self)->&'static str{match self{Self::Humanoid=>"forearm_l",Self::Owl=>"head"}}
}
#[derive(Clone,Copy,Debug)]
pub struct Joint{pub name:&'static str,parent:Option<&'static str>,start:[f32;2],end:[f32;2]}
const fn j(name:&'static str,parent:Option<&'static str>,start:[f32;2],end:[f32;2])->Joint{Joint{name,parent,start,end}}
const HUMANOID:&[Joint]=&[
 j("hips",None,[426.,1297.],[426.,1090.]), j("chest",Some("hips"),[426.,1089.],[426.,918.]), j("head",Some("chest"),[426.,869.],[426.,495.]),
 j("upperarm_l",Some("chest"),[510.,1058.],[617.,1265.]),j("forearm_l",Some("upperarm_l"),[632.,1254.],[742.,1469.]),j("hand_l",Some("forearm_l"),[742.,1469.],[775.,1609.]),
 j("upperarm_r",Some("chest"),[333.,1046.],[226.,1254.]),j("forearm_r",Some("upperarm_r"),[220.,1258.],[110.,1473.]),j("hand_r",Some("forearm_r"),[110.,1473.],[77.,1613.]),
 j("thigh_l",Some("hips"),[528.,1393.],[545.,1720.]),j("shin_l",Some("thigh_l"),[545.,1721.],[534.,2059.]),j("foot_l",Some("shin_l"),[535.,2061.],[582.,2154.]),
 j("thigh_r",Some("hips"),[330.,1393.],[313.,1720.]),j("shin_r",Some("thigh_r"),[313.,1721.],[324.,2059.]),j("foot_r",Some("shin_r"),[323.,2061.],[276.,2154.]),
];
const OWL:&[Joint]=&[
 j("body",None,[738.,933.],[744.,706.]),j("head",Some("body"),[744.,655.],[744.,380.]),
 j("wing_r",Some("body"),[620.,705.],[520.,870.]),j("wing_l",Some("body"),[860.,705.],[970.,870.]),
 j("tail",Some("body"),[737.,954.],[735.,1109.]),
];
fn art_target(kit:Kit,scene:&Runtime,slot:&Slot)->Option<&'static str>{
 match kit{
  Kit::Humanoid=>scene.bone(&slot.bone).and_then(|b|HUMANOID.iter().find(|j|j.name==b.name).map(|j|j.name)),
  Kit::Owl=>match slot.name.as_str(){
   "body"=>Some("body"),"R_wing"=>Some("wing_r"),"L_wing"=>Some("wing_l"),
   name if name.starts_with("feather-")=>Some("tail"),
   name if name.starts_with("head-")||name.starts_with("R_eye")||name.starts_with("L_eye")||name.starts_with("beak")=>Some("head"),
   _=>None,
  }
 }
}
fn layer_name(target:Option<&str>,index:usize)->String{format!("{} art {}",target.unwrap_or("Backdrop"),index+1)}
// Exact emitted layer identities for each licensed kit. The rendering test below
// also checks these manifests so changes to source artwork cannot silently weaken a gate.
fn expected_layers(kit:Kit)->&'static [&'static str]{match kit{
 Kit::Owl=>&["tail art 1","body art 1","Backdrop art 1","wing_r art 1","wing_l art 1","Backdrop art 2","head art 1","Backdrop art 3"],
 Kit::Humanoid=>&["upperarm_r art 1","forearm_r art 1","hand_r art 1","upperarm_l art 1","foot_r art 1","shin_r art 1","thigh_r art 1","foot_l art 1","shin_l art 1","thigh_l art 1","hips art 1","chest art 1","forearm_l art 1","head art 1","chest art 2","hand_l art 1","hand_r art 2","head art 2"],
}}
fn intact_layers(p:&Project,kit:Kit)->bool{
 let names=expected_layers(kit);
 p.scene.slots.len()==names.len()&&p.scene.attachments.len()==names.len()&&names.iter().all(|name|{
  p.scene.slots.iter().filter(|s|s.name==*name).count()==1&&p.scene.slots.iter().find(|s|s.name==*name).is_some_and(|s|s.visible&&s.color[3]>0.&&s.attachment.as_ref().and_then(|aid|p.scene.attachment(aid)).is_some_and(|a|a.slot==s.id&&a.name==*name&&p.textures.contains_key(&a.texture)))
 })
}
fn target_from_layer(kit:Kit,name:&str)->Option<Option<&'static str>>{
 let (prefix,num)=name.rsplit_once(" art ")?;num.parse::<usize>().ok()?;
 if prefix=="Backdrop"{Some(None)}else{kit.joints().iter().find(|j|j.name==prefix).map(|j|Some(j.name))}
}

/// Supplied artwork import is a real, undoable layer import. Render only
/// adjacent draw-order groups, preserving source occlusion and alpha. No source
/// rig/keys/constraints survive. Crop transparent margins to bound texture use.
pub fn imported(kit:Kit)->Result<Project>{
 if !kit.available(){return Err("This artist kit is not included in this build.".into())}
 let source=kit.source().project()?;let rig=source.validate()?;
 let pose=rig.evaluate(&source.scene,None,0.,false);
 let skin=ply::mixing::active_skin(&source.scene);
 let mut draw=DrawList::new(&source.scene,&rig,skin);draw.deform(&source.scene,&pose);
 let cache=RasterCache::new(&source)?;
 let mut groups:Vec<(Option<&str>,Vec<PreparedDraw>)>=Vec::new();
 for item in draw.items.into_iter().filter(|d|d.visible&&d.color[3]>0.){
  let target=art_target(kit,&source.scene,&source.scene.slots[item.slot]);
  if groups.last().is_none_or(|g|g.0!=target){groups.push((target,Vec::new()));}
  groups.last_mut().unwrap().1.push(item);
 }
 let mut project=kit.blank();project.notices=source.notices.clone();
 let root=project.scene.bones[0].id.clone();let mut counts:HashMap<Option<&str>,usize>=HashMap::new();
 for (target,items) in groups{
  let mut only=DrawList::default();only.items=items;
  let img=document::render_draw(&source,&only,&cache)?;
  let(mut x0,mut y0,mut x1,mut y1)=(img.width(),img.height(),0,0);
  for(x,y,pixel)in img.enumerate_pixels(){if pixel.0[3]>0{x0=x0.min(x);y0=y0.min(y);x1=x1.max(x+1);y1=y1.max(y+1);}}
  if x0>=x1||y0>=y1{continue}
  let tex=Texture::from_rgba(image::imageops::crop_imm(&img,x0,y0,x1-x0,y1-y0).to_image())?;
  let count=counts.entry(target).or_default();let name=layer_name(target,*count);*count+=1;
  project.add_image(name,&root,tex,Transform::at(x0 as f32,y0 as f32,0.),true)?;
 }
 if kit.joints().iter().any(|j|!counts.contains_key(&Some(j.name))){return Err("Practice art has a missing required layer.".into())}
 project.validate()?;if !intact_layers(&project,kit){return Err("The artwork does not match the kit manifest.".into())}Ok(project)
}

#[derive(Clone,Debug,PartialEq,Eq)]
pub enum Locate{Bone(Id),Slot(Id),TrackBone(Id,Option<Property>),TrackSlot(Id),Tree(Tree),Canvas,Timeline,Header}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Phase{Import,Skeleton,Bind,Animate,Save,Export,Done}
impl Phase{pub fn title(self)->Text{match self{
 Self::Import=>Text("Artwork","Hình ảnh"),Self::Skeleton=>Text("Skeleton","Bộ xương"),Self::Bind=>Text("Bind artwork","Gắn hình"),Self::Animate=>Text("Animation","Hoạt ảnh"),Self::Save=>Text("Save","Lưu"),Self::Export=>Text("Export","Xuất"),Self::Done=>Text("Complete","Hoàn thành")
}}}
pub struct Step{pub phase:Phase,pub action:String,pub result:String,pub locate:Option<Locate>,pub guide:Option<(Vec2,Vec2)>,pub progress:(usize,usize),pub import:bool}
fn s(en:&str,vi:&str)->String{if super::super::i18n::vi(){vi.into()}else{en.into()}}
fn bilingual(en:String,vi:String)->String{if super::super::i18n::vi(){vi}else{en}}
fn step(phase:Phase,action:String,result:String,locate:Option<Locate>,progress:(usize,usize))->Step{Step{phase,action,result,locate,guide:None,progress,import:false}}
fn root(e:&Editor)->Option<&Bone>{e.project.scene.bones.iter().find(|b|b.parent.is_none())}
fn joint_ok(e:&Editor,b:&Bone,j:&Joint,parent:&str)->bool{
 let Some(&i)=e.rig.by_id.get(&b.id)else{return false};let Some(m)=e.rig.bind_world.get(i)else{return false};
 let start=Vec2::from_array(j.start);let end=Vec2::from_array(j.end);
 let tol=(start.distance(end)*0.12).clamp(13.,33.);
 b.parent.as_deref()==Some(parent)&&m.translation.distance(start)<=tol&&m.transform_point2(Vec2::new(b.length,0.)).distance(end)<=tol
}
fn find_named<'a>(e:&'a Editor,name:&str)->Option<&'a Bone>{e.project.scene.bones.iter().find(|b|b.name==name)}
fn geometry_progress(e:&Editor,kit:Kit)->usize{let Some(root)=root(e)else{return 0};kit.joints().iter().take_while(|j|{
 let parent=j.parent.and_then(|name|find_named(e,name)).unwrap_or(root);
 find_named(e,j.name).is_some_and(|b|joint_ok(e,b,j,&parent.id))
}).count()}
fn complete_at(a:&Animation,bone:&str,time:f32)->Option<f32>{a.track(bone,Property::Rotation)?.keys.iter().find(|k|(k.time-time).abs()<0.025).map(|k|k.value)}

pub struct BuildSession{pub kit:Kit,doc:u64,export_baseline:u64,preview_time:Option<f32>,previewed:bool,preview_revision:u64,pub done:bool}
impl BuildSession{
 pub fn new(e:&Editor,kit:Kit)->Self{let(doc,preview_revision,export_baseline)=e.course_stamp();Self{kit,doc,export_baseline,preview_time:None,previewed:false,preview_revision,done:false}}
 pub fn same_doc(&self,e:&Editor)->bool{e.course_stamp().0==self.doc}
 pub fn rebind_doc(&mut self,e:&Editor){self.doc=e.course_stamp().0}
 pub fn can_continue(e:&Editor,kit:Kit)->bool{e.project.name==kit.name()&&e.project.scene.canvas==kit.blank().scene.canvas}
 pub fn update(&mut self,e:&Editor)->Step{
  let (_,revision,export)=e.course_stamp();if self.preview_revision!=revision{self.preview_revision=revision;self.previewed=false;self.preview_time=None;}let out=self.evaluate(e);
  if !matches!(out.phase,Phase::Export|Phase::Done){self.export_baseline=export;}
  self.done=out.phase==Phase::Done;out
 }
 pub fn evaluate(&mut self,e:&Editor)->Step{
  let kit=self.kit;let joints=kit.joints();let scene=&e.project.scene;let n=joints.len();
  let present=intact_layers(&e.project,kit);
  if !present{
   let mut st=step(Phase::Import,s("Import the prepared layered artwork below.","Nhập bộ hình đã tách lớp bên dưới."),s("Separate slots arrive under Root. No bones or animation are supplied.","Các slot nằm dưới Root. Chưa có xương hay hoạt ảnh."),None,(0,1));
   st.import=scene.slots.is_empty()&&scene.bones.len()==1;if !st.import{st.action=s("A required artwork layer is missing, hidden or renamed. Ctrl+Z to restore it, or ⋯ / Restart with blank rig.","Một lớp hình bị thiếu, ẩn hoặc đổi tên. Ctrl+Z để khôi phục, hoặc ⋯ / Bắt đầu lại rig trống.");st.result=s("All supplied layers must be present and visible before binding.","Phải có đủ các lớp hình và hiển thị trước khi gắn xương.");}return st
  }
  let Some(root)=root(e)else{return step(Phase::Skeleton,s("Restart the empty rig.","Khởi động lại rig trống."),s("The project needs one root bone.","Dự án cần xương Root."),None,(0,n))};
  let good=geometry_progress(e,kit);
  if good<n{
   let j=&joints[good];let parent=j.parent.and_then(|p|find_named(e,p)).unwrap_or(root);
   if e.mode!=Mode::Setup{return step(Phase::Skeleton,s("Click Setup in the top bar.","Bấm Thiết lập ở thanh trên."),s("Bone creation changes the rest rig, not a keyframe.","Tạo xương sửa rig gốc, không tạo key."),Some(Locate::Header),(good,n))}
   if let Some(b)=find_named(e,j.name){
    let mut st=step(Phase::Skeleton,bilingual(format!("{} is misplaced. Undo the last joint or correct it with G/R and Parent.",j.name),format!("{} sai vị trí. Hoàn tác hoặc chỉnh bằng G/R và xương cha.",j.name)),s("The joint must match both markers and the named parent.","Khớp hai điểm và đúng xương cha."),Some(Locate::Bone(b.id.clone())),(good,n));
    st.guide=Some((Vec2::from_array(j.start),Vec2::from_array(j.end)));return st
   }
   if let Some(b)=scene.bones.iter().find(|b|joint_ok(e,b,j,&parent.id)){
    return step(Phase::Skeleton,bilingual(format!("Properties / first name field: type {}.",j.name),format!("Thuộc tính / ô tên đầu tiên: nhập {}.",j.name)),s("The bone has a readable name for binding and animation.","Xương có tên dễ nhận diện để gắn hình và animate."),Some(Locate::Bone(b.id.clone())),(good,n))
   }
   let mut st=step(Phase::Skeleton,bilingual(format!("Select {}. Press B, drag from 1 to 2 for {}.",parent.name,j.name),format!("Chọn {}. Nhấn B, kéo từ 1 đến 2 để tạo {}.",parent.name,j.name)),s("The joint must start at 1, end at 2, and inherit its parent. Wrong joint? Ctrl+Z.","Xương bắt đầu ở 1, kết thúc ở 2 và kế thừa cha. Sai? Ctrl+Z."),Some(Locate::Bone(parent.id.clone())),(good,n));
   st.guide=Some((Vec2::from_array(j.start),Vec2::from_array(j.end)));return st
  }
  let binds=scene.slots.iter().filter_map(|s|target_from_layer(kit,&s.name).map(|target|(s,target.and_then(|name|find_named(e,name)).unwrap_or(root)))).collect::<Vec<_>>();
  let bound=binds.iter().filter(|(s,b)|s.bone==b.id).count();
  if let Some((slot,bone))=binds.iter().find(|(s,b)|s.bone!=b.id){
   if e.mode!=Mode::Setup{return step(Phase::Bind,s("Click Setup before binding layers.","Bấm Thiết lập trước khi gắn hình."),s("Binding preserves the layer's position.","Gắn xương giữ nguyên vị trí hình."),Some(Locate::Header),(bound,binds.len()))}
   return step(Phase::Bind,bilingual(format!("Select slot {}. Properties / Bind to bone / {}.",slot.name,bone.name),format!("Chọn slot {}. Thuộc tính / Gắn vào xương / {}.",slot.name,bone.name)),s("The art stays aligned and moves with the chosen bone.","Hình giữ đúng vị trí và đi theo xương đã chọn."),Some(Locate::Slot(slot.id.clone())),(bound,binds.len()))
  }
  let bone=find_named(e,kit.motion_bone()).unwrap();
  let clip=e.current_animation().filter(|a|a.name=="First motion"&&(a.duration-2.).abs()<0.03);
  if e.mode!=Mode::Animate||clip.is_none(){return step(Phase::Animate,s("Click Animate. Create First motion, duration 2 s. If a clip already exists, use + by the clip list.","Bấm Hoạt ảnh. Tạo First motion, dài 2 giây. Nếu đã có clip, dùng + cạnh danh sách clip."),s("An empty two-second animation is selected.","Clip trống dài hai giây được chọn."),Some(Locate::Header),(0,6))}
  let a=clip.unwrap();
  let base=complete_at(a,&bone.id,0.);
  if base.is_none_or(|v|(v-bone.rest.rotation).abs()>0.02){return step(Phase::Animate,bilingual(format!("Select {}. Timeline time field: 0.00 s. Press K.",bone.name),format!("Chọn {}. Ô thời gian: 0,00 s. Nhấn K.",bone.name)),s("A rotation key records the original pose at frame 0.","Key xoay lưu dáng ban đầu ở khung 0."),Some(Locate::Bone(bone.id.clone())),(1,6))}
  let base=base.unwrap();
  if complete_at(a,&bone.id,1.).is_none_or(|v|!(0.15..=0.65).contains(&(v-base).abs())){
   return step(Phase::Animate,bilingual(format!("Select {}. Time: 1.00 s. Press R and rotate about 20°. Or double-click the rotation value (°) in Properties and type {:.1}.",bone.name,base.to_degrees()+20.),format!("Chọn {}. Thời gian: 1,00 s. Nhấn R xoay khoảng 20°. Hoặc bấm đúp ô góc xoay (°) ở Thuộc tính và nhập {:.1}.",bone.name,base.to_degrees()+20.)),s("A second key creates a different pose; attached artwork follows.","Key thứ hai tạo dáng khác; hình gắn đi theo."),Some(Locate::Bone(bone.id.clone())),(2,6))
  }
  if complete_at(a,&bone.id,2.).is_none_or(|v|(v-base).abs()>0.02){
   return step(Phase::Animate,bilingual(format!("Time: 2.00 s. Properties / Rotation: {:.1}°. Press K if needed.",base.to_degrees()),format!("Thời gian: 2,00 s. Thuộc tính / Góc xoay: {:.1}°. Nhấn K nếu cần.",base.to_degrees())),s("First and last rotation match, so the loop returns cleanly.","Góc đầu và cuối khớp nhau, tạo vòng lặp mượt."),Some(Locate::Bone(bone.id.clone())),(3,6))
  }
  if !a.looping{return step(Phase::Animate,s("Turn on Loop in the timeline toolbar.","Bật Lặp ở thanh dòng thời gian."),s("The clip repeats instead of stopping.","Clip lặp thay vì dừng."),Some(Locate::Timeline),(4,6))}
  let eased=a.track(&bone.id,Property::Rotation).is_some_and(|t|t.keys.first().is_some_and(|k|k.interpolation==Interpolation::Bezier));
  if !eased{return step(Phase::Animate,bilingual(format!("Dope sheet: expand {}. Scroll to Rotation; click the key at 0 s. Properties / Interpolation / Bézier.",bone.name),format!("Bảng keyframe: mở {}. Cuộn tới Góc xoay; bấm key lúc 0 s. Thuộc tính / Nội suy / Bézier.",bone.name)),s("The first segment eases rather than moving at constant speed.","Đoạn đầu tăng giảm tốc thay vì đều."),Some(Locate::Timeline),(4,6))}
  if !e.pose_dirty&&e.playing{
   if let Some(t)=self.preview_time{if (e.time-t).abs()>0.15{self.previewed=true}}else{self.preview_time=Some(e.time);}
  }
  if !self.previewed||e.playing{return step(Phase::Animate,s("Press Space to preview the loop. Watch the joint, then press Space again.","Nhấn Space xem vòng lặp. Nhìn khớp, rồi nhấn Space lần nữa."),s("The animation plays and stops; check that the art remains attached.","Hoạt ảnh phát và dừng; kiểm tra hình vẫn gắn với xương."),Some(Locate::Timeline),(5,6))}
  if !e.course_saved(){return step(Phase::Save,s("Press Ctrl+S and choose your own .ply filename.","Nhấn Ctrl+S và lưu tệp .ply của bạn."),s("If the file picker is unavailable: File / File path… / Save As.","Nếu hộp chọn tệp không mở: Tệp / Đường dẫn tệp… / Lưu thành."),Some(Locate::Header),(0,1))}
  if e.course_stamp().2==self.export_baseline{return step(Phase::Export,s("File menu / Export runtime. Choose a destination folder.","Menu Tệp / Xuất runtime. Chọn thư mục đích."),s("No file picker? File / File path… / Export runtime.","Không mở hộp chọn? Tệp / Đường dẫn tệp… / Xuất runtime."),Some(Locate::Header),(0,1))}
  step(Phase::Done,s("Your rig, animation and runtime export are complete.","Rig, hoạt ảnh và gói runtime đã hoàn thành."),s("Keep this .ply file. Open the next guided project or practice a specific skill.","Giữ tệp .ply này. Mở dự án tiếp theo hoặc luyện một kỹ năng."),None,(1,1))
 }
}

#[cfg(test)]mod tests{use super::*;
 #[test]fn real_artist_kits_start_unrigged_and_preserve_art(){
  for kit in [Kit::Humanoid,Kit::Owl].into_iter().filter(|k|k.available()){
   let blank=kit.blank();assert_eq!(blank.scene.bones.len(),1);assert!(blank.scene.slots.is_empty()&&blank.scene.animations.is_empty());
   let p=imported(kit).unwrap();assert_eq!(p.scene.bones.len(),1);assert!(p.scene.animations.is_empty()&&p.scene.constraints.is_empty());
   assert!(intact_layers(&p,kit));let mut missing=p.clone();missing.scene.slots.pop();assert!(!intact_layers(&missing,kit));let mut renamed=p.clone();renamed.scene.slots[0].name.push_str(" lost");assert!(!intact_layers(&renamed,kit));let mut hidden=p.clone();hidden.scene.slots[0].visible=false;assert!(!intact_layers(&hidden,kit));assert!(!p.notices.is_empty(),"source notice must survive");assert!(p.scene.slots.iter().all(|s|s.bone==p.scene.bones[0].id));
   for j in kit.joints(){assert!(p.scene.slots.iter().any(|s|target_from_layer(kit,&s.name)==Some(Some(j.name))));}
   let src=kit.source().project().unwrap();let rig=src.validate().unwrap();let pose=rig.evaluate(&src.scene,None,0.,false);let a=document::render(&src,&rig,&pose,ply::mixing::active_skin(&src.scene),&RasterCache::new(&src).unwrap()).unwrap();
   let rig=p.validate().unwrap();let pose=rig.evaluate(&p.scene,None,0.,false);let b=document::render(&p,&rig,&pose,None,&RasterCache::new(&p).unwrap()).unwrap();
   let diff=a.as_raw().iter().zip(b.as_raw()).map(|(x,y)|x.abs_diff(*y)as u64).sum::<u64>()as f64/a.as_raw().len()as f64;
   assert!(diff<1.5,"art bake recomposition {kit:?} diff {diff}");println!("{kit:?}: {} art layers, original/recomposed channel MAE {diff:.3}",p.scene.slots.len());println!("LAYERS {kit:?}: {:?}",p.scene.slots.iter().map(|s|&s.name).collect::<Vec<_>>());
  }
 }
}
