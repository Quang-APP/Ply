use ply::{document::{self,FileStamp,Project,RefreshReport,Texture},model::*,mixing::{self,MixPlan,MixScratch,MixPreset,MixLayer},mesh_edit};
use super::{canvas,course,icons,i18n::{self,tr},inspector,theme::*,timeline,widgets::*};
use egui::{Align,Layout,Rect,Ui,Vec2,Pos2,Context,Color32,vec2,pos2};
use std::{collections::{HashMap,HashSet,VecDeque},path::{Path,PathBuf},sync::{Arc,mpsc},time::{Instant,Duration}};
use glam::Vec2 as GVec;
#[path="files.rs"]pub(super) mod files;
#[path="home.rs"]mod home;
use files::open_source;

#[derive(Clone,Copy,PartialEq,Eq,Debug)]pub enum Mode{Setup,Animate}
#[derive(Clone,Copy,PartialEq,Eq,Debug)]pub enum Tool{Select,Bone,Move,Rotate,Attachment,Mesh,Pan}
#[derive(Clone,Copy,PartialEq,Eq,Debug)]pub enum MeshOp{Move,Insert,Remove,Outline,Weights}
#[derive(Clone,PartialEq,Eq,Debug)]pub enum Selection{None,Bone(Id),Slot(Id),Attachment(Id),Skin(Id),Ik(Id),Event(usize)}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum Tree{Bones,Slots,Skins,Ik,Assets}
#[derive(Clone)]struct Snapshot{project:Project,revision:u64,deep_bytes:usize}
const HISTORY_BYTES:usize=128*1024*1024;
const PREVIEW_PIXELS:u64=32*1024*1024;
struct PreviewJob{ name:String, bytes:Arc<Vec<u8>>, size:[u32;2], rx:mpsc::Receiver<Result<(image::RgbaImage,mesh_edit::AlphaMask)>> }
// Conservative deep allocation estimate; shared image and deform buffers are
// accounted separately by Arc identity so repeated small edits stay cheap.
fn deep_history_bytes(p:&Project)->usize{
 let r=&p.scene;let mut n=4096usize+p.name.len();
 n+=(r.bones.len()+r.slots.len()+r.attachments.len()+r.skins.len()+r.animations.len()+r.constraints.len()+r.live_ik.len()+r.transform_constraints.len()+r.path_constraints.len()+r.clipping.len()+r.mixes.len()+r.skin_sets.len())*512;
 n+=r.bones.iter().map(|b|b.name.len()+b.id.len()+b.parent.as_ref().map_or(0,String::len)).sum::<usize>();
 n+=r.slots.iter().map(|v|v.name.len()+v.id.len()+v.bone.len()+v.attachment.as_ref().map_or(0,String::len)).sum::<usize>();
 for a in &r.attachments{n+=a.name.len()+a.id.len()+a.slot.len()+a.texture.len();if let Some(m)=&a.mesh{n+=m.vertices.len()*64+m.triangles.len()*4;for v in &m.vertices{n+=v.weights.iter().map(|w|64+w.bone.len()).sum::<usize>();}}}
 for a in &r.animations{n+=a.name.len()+a.id.len();for t in &a.tracks{n+=96+t.bone.len()+t.keys.len()*40;}for t in &a.visibility_tracks{n+=96+t.slot.len()+t.keys.len()*16;}for t in &a.color_tracks{n+=96+t.slot.len()+t.keys.len()*64;}for t in &a.attachment_tracks{n+=96+t.slot.len()+t.keys.iter().map(|k|48+k.value.as_ref().map_or(0,String::len)).sum::<usize>();}for k in &a.draw_order_keys{n+=64+k.value.iter().map(|id|32+id.len()).sum::<usize>();}for t in &a.deform_tracks{n+=96+t.attachment.len()+t.keys.len()*64;}n+=a.events.iter().map(|e|64+e.name.len()+e.value.len()).sum::<usize>();}
 for skin in &r.skins{n+=skin.slots.iter().map(|(k,v)|128+k.len()+v.len()).sum::<usize>();}
 for path in &r.path_constraints{n+=path.points.iter().map(|v|96+v.bone.len()+v.weights.iter().map(|w|64+w.bone.len()).sum::<usize>()).sum::<usize>()+path.followers.iter().map(|v|64+v.bone.len()).sum::<usize>();}
 n+=r.clipping.iter().map(|v|v.polygon.len()*8).sum::<usize>();
 for m in &r.mixes{for layer in &m.layers{n+=256+layer.mask.as_ref().map_or(0,|ids|ids.iter().map(|id|32+id.len()).sum::<usize>());if let mixing::MixSource::Directional{points,..}=&layer.source{n+=points.iter().map(|p|48+p.animation.len()).sum::<usize>();}}}
 if let Some(r)=&p.scene.imported_rig{n+=r.inherit.len()*128+r.ik.len()*512;}
 n+=p.links.iter().map(|l|512+l.assets.iter().map(|a|128+a.asset_id.len()+a.attachment.len()).sum::<usize>()).sum::<usize>();
 n+=p.textures.keys().map(|k|128+k.len()).sum::<usize>()+p.notices.iter().map(|(k,v)|128+k.len()+v.len()).sum::<usize>();n
}
fn preview_dimensions(width:u32,height:u32,scale:f64,max:u32)->[u32;2]{
 let scale=scale.min(max as f64/width.max(height)as f64).min(1.);
 [(width as f64*scale).floor().max(1.)as u32,(height as f64*scale).floor().max(1.)as u32]
}
#[derive(Clone,Copy,Debug)]pub struct KeySelect{pub track:usize,pub key:usize}
#[derive(Clone,Copy,Debug)]pub enum EditTarget{Bone,Attachment}
#[derive(Clone,Debug)]pub enum CanvasDrag{
 ConstraintPoint{id:Id,index:usize,clip:bool,start:GVec,original:GVec,inverse:glam::Affine2,path_original:Option<ply::constraints::PathPoint>},
 Pan{start:Pos2,pan:Vec2},Draw{start:GVec,end:GVec,parent:Option<Id>},
 Transform{kind:EditTarget,id:Id,tool:Tool,start:GVec,original:Transform,parent:glam::Affine2,pivot:GVec,turned:f32,last:GVec},
 Bone{id:Id,part:canvas::Part,start:GVec},
 Vertex{attachment:Id,index:usize,start:GVec,original:Vertex,bind:glam::Affine2,incident:Arc<Vec<[usize;3]>>},
 WeightBrush{attachment:Id,last:GVec},
 Deform{index:usize,start:GVec,origin:GVec,basis:glam::Mat2,key:AdvancedKeyRef},
}
#[derive(Clone,Debug)]pub enum TimelineDrag{Batch{keys:Vec<TimelineKey>,start_x:f32,anchor:f32,min:f32,max:f32,applied:f32},/// Chosen keys pulled apart from one end: `hold` stays, `grip` follows the pointer.
Stretch{keys:Vec<TimelineKey>,hold:f32,grip:f32},Curve{track:usize,key:usize,handle:usize}}
#[derive(Clone,Debug)]pub enum Pending{New,Demo,ArtistSample(PathBuf),CourseExercise(course::Exercise),CourseReference(course::Exercise),ResumePractice,ResumeThen(Box<Pending>),Open,OpenAt(PathBuf),Quit}
#[derive(Clone,Debug)]pub enum Dialog{Confirm(Pending),Animation,Ik,LiveConstraint(u8),Event,FilePath,Help,Settings,Artists,MeshReplace,InGame(ply::godot::Sent),Film}
/// How an animation is saved as pictures. Kept while the editor is open.
#[derive(Clone,Copy,PartialEq)]pub(super) struct Film{pub kind:u8,pub all:bool,pub height:u32,pub fps:u32,pub ground:u8}
enum Reply{
 Open(Result<(Project,Option<PathBuf>,Option<FileStamp>)>),ArtistOpen(Result<Project>),ArtistPack(Result<ply::artist_samples::InstallReport>),ArtistPackCancelled,CourseOpen(Result<Project>,bool),CourseArt(Result<Project>),
 Save(Result<(PathBuf,FileStamp,u64)>),Images(Result<Vec<(String,Texture)>>),Godot(Result<(ply::godot::Home,ply::godot::Sent)>),Import(Result<(String,Texture,Option<Id>,bool)>),
 Export(u8,Result<String>),Refresh(Result<(Project,RefreshReport,usize)>),MeshAuto(Result<(Id,Mesh,bool)>),Cancelled,
}
struct Worker{rx:mpsc::Receiver<Reply>,label:&'static str}
struct ParkedPractice{
 project:Project,path:Option<PathBuf>,stamp:Option<FileStamp>,revision:u64,saved_revision:u64,next_revision:u64,
 undo:VecDeque<Snapshot>,redo:Vec<Snapshot>,camera:Camera,mode:Mode,skin:Option<Id>,animation:Option<Id>,
 selection:Selection,time:f32,tool:Tool,tree:Tree,zoom:f32,offset:f32,mix_open:bool,mix_id:Option<Id>,export_epoch:u64,key:Option<KeySelect>,advanced_key:Option<AdvancedKeyRef>,selected_keys:Vec<TimelineKey>,mesh_camera:Option<Camera>,mesh_op:MeshOp,graph:bool,sheet:super::timeline::TimelineView,only_selected:bool,onion:bool,timeline_collapsed:bool,export_kinds:[u64;3],refresh_epoch:u64,outline_epoch:u64,
}
#[derive(Clone,Copy)]pub struct Camera{pub pan:Vec2,pub zoom:f32,pub fit:bool,pub auto_fit:bool,pub last_size:Vec2}
impl Default for Camera{fn default()->Self{Self{pan:Vec2::ZERO,zoom:1.,fit:true,auto_fit:true,last_size:Vec2::ZERO}}}
pub struct Editor {
 pub project:Project,pub rig:RigMap,pub pose:Pose,pub draw:DrawList,pub selection:Selection,pub tool:Tool,pub mode:Mode,
 pub camera:Camera,pub canvas_drag:Option<CanvasDrag>,pub timeline_drag:Option<TimelineDrag>,pub selected_vertex:Option<usize>,pub key:Option<KeySelect>,pub advanced_key:Option<AdvancedKeyRef>,pub selected_keys:Vec<TimelineKey>,pub(super) clip:Option<ply::clips::Keys>,pub(super) film:Film,pub(super) fitting:Vec<Id>,pub(super) fit_kind:Option<(ply::templates::Template,bool)>,pub(super) fit_off:bool,
 pub anim:Option<Id>,pub skin:Option<Id>,pub mix_open:bool,pub mix_id:Option<Id>,mix_plan:Option<MixPlan>,mix_scratch:MixScratch,pub time:f32,pub playing:bool,/// How fast the editor plays; only for looking.
 pub rate:f32,pub snap:bool,pub fps:u32,pub graph:bool,pub only_selected:bool,pub onion:bool,pub show_bones:bool,pub show_grid:bool,
 pub(super) timeline_view:super::timeline::TimelineView,pub timeline_h:f32,pub timeline_collapsed:bool,pub inspector_split:f32,pub inspector_width:f32,pub tree:Tree,pub collapsed:HashSet<Id>,pub timeline_zoom:f32,pub timeline_offset:f32,pub status:String,pub bad:bool,pub dark:bool,pub vi:bool,
 artist_samples:Vec<ply::artist_samples::Sample>,pub frame_time:Instant,pub pose_dirty:bool,pub dialog:Option<Dialog>,pub draft_name:String,pub draft_value:String,pub draft_duration:f32,pub draft_upper:Option<Id>,pub draft_lower:Option<Id>,pub draft_target:Option<Id>,pub constraint_point:usize,pub constraint_follower:usize,pub constraint_reveal:bool,pub constraint_weight_bone:Option<Id>,pub constraint_weight_value:f32,pub mesh_cols:u32,pub mesh_rows:u32,pub weight_bone:Option<Id>,pub weight_value:f32,pub path_action:u8,pub texture_dirty:bool,pub pose_epoch:u64,pub onion_cache:Option<(u64,DrawList,DrawList)>,
 pub textures:HashMap<String,(Arc<Vec<u8>>,egui::TextureHandle)>,pub alpha_masks:HashMap<String,mesh_edit::AlphaMask>,
 preview_desired:std::collections::BTreeMap<String,[u32;2]>,preview_job:Option<PreviewJob>,preview_lru:VecDeque<String>,preview_failed:HashMap<String,(Arc<Vec<u8>>,[u32;2])>,
 pub mesh_op:MeshOp,pub mesh_outline:Vec<GVec>,pub mesh_preview:Option<(Id,u64,PreparedDraw)>,pub mesh_edges:Option<(Id,Arc<Vec<(u32,u32,bool)>>)>,pub mesh_reveal_asset:bool,pub brush_radius:f32,pub brush_strength:f32,pub brush_erase:bool,pub weight_select_only:bool,
 mesh_camera:Option<Camera>,pending_mesh:Option<(Id,Option<Mesh>)>,pending_mesh_fallback:bool,
 preferences:super::preferences::Store,learn:Option<course::Course>,reference_return:Option<ParkedPractice>,learn_open:bool,learn_width:f32,course_doc_epoch:u64,course_export_epoch:u64,pub(super) sent_epoch:u64,pub(super) ghost:Option<course::pip::Ghost>,pub(super) course_located:bool,course_export_kinds:[u64;3],course_refresh_epoch:u64,course_outline_epoch:u64,
 path:Option<PathBuf>,stamp:Option<FileStamp>,revision:u64,next_revision:u64,saved_revision:u64,undo:VecDeque<Snapshot>,redo:Vec<Snapshot>,gesture:Option<Snapshot>,worker:Option<Worker>,after_save:Option<Pending>,quit:bool,last_title:String,popup_was_open:bool,
 pub(super) files:files::Files,pub home:bool,pub hover:Option<(Selection,canvas::Part)>,pub brush_smooth:bool,said:Option<Instant>,
 swing:Option<ply::sway::Swing>,swing_dt:f32,swing_clock:f32,shake:f32,
}
impl Editor{
 fn new(cc:&eframe::CreationContext<'_>,open:Option<PathBuf>,dark:bool,vi:bool)->Self{
  setup(&cc.egui_ctx,dark);i18n::set_vi(vi);
  let (project,path,stamp,status,bad)=match open{
   Some(path)=>match open_source(&path){Ok((p,f,s))=>(p,f,s,String::new(),false),Err(e)=>(course::Exercise::Klea.project().unwrap_or_else(|_|Project::empty("Untitled",Canvas::default())),None,None,e,true)},
   None=>(course::Exercise::Klea.project().unwrap_or_else(|_|Project::empty("Untitled",Canvas::default())),None,None,String::new(),false)
  };
  let rig=project.validate().expect("valid project");let pose=rig.evaluate(&project.scene,None,0.,false);let skin=mixing::active_skin(&project.scene).map(str::to_owned);let mut draw=DrawList::new(&project.scene,&rig,skin.as_deref());draw.deform(&project.scene,&pose);
  let selection=project.scene.bones.iter().find(|b|b.name=="Torso").or(project.scene.bones.first()).map(|b|Selection::Bone(b.id.clone())).unwrap_or(Selection::None);
  let anim=project.scene.animations.iter().find(|a|a.name=="Wave").or(project.scene.animations.first()).map(|a|a.id.clone());
  Self{project,rig,pose,draw,selection,tool:Tool::Select,mode:Mode::Setup,camera:Camera::default(),canvas_drag:None,timeline_drag:None,selected_vertex:None,key:None,advanced_key:None,selected_keys:vec![],clip:None,film:Film{kind:0,all:true,height:256,fps:24,ground:0},fitting:vec![],fit_kind:None,fit_off:false,anim,skin,mix_open:false,mix_id:None,mix_plan:None,mix_scratch:MixScratch::default(),time:0.,rate:1.,playing:false,snap:true,fps:30,graph:false,only_selected:false,onion:false,show_bones:true,show_grid:true,timeline_view:Default::default(),timeline_h:220.,timeline_collapsed:false,inspector_split:0.55,inspector_width:264.,tree:Tree::Bones,collapsed:HashSet::new(),timeline_zoom:1.,timeline_offset:0.,status,bad,dark,vi,artist_samples:vec![],frame_time:Instant::now(),pose_dirty:false,dialog:None,draft_name:String::new(),draft_value:String::new(),draft_duration:2.,draft_upper:None,draft_lower:None,draft_target:None,constraint_point:0,constraint_follower:0,constraint_reveal:false,constraint_weight_bone:None,constraint_weight_value:0.5,mesh_cols:5,mesh_rows:4,weight_bone:None,weight_value:0.5,path_action:0,texture_dirty:true,pose_epoch:0,onion_cache:None,textures:HashMap::new(),alpha_masks:HashMap::new(),preview_desired:Default::default(),preview_job:None,preview_lru:VecDeque::new(),preview_failed:HashMap::new(),mesh_op:MeshOp::Move,mesh_outline:vec![],mesh_preview:None,mesh_edges:None,mesh_reveal_asset:false,brush_radius:35.,brush_strength:0.35,brush_erase:false,weight_select_only:true,mesh_camera:None,pending_mesh:None,pending_mesh_fallback:false,preferences:super::preferences::Store::memory(),learn:None,reference_return:None,learn_open:false,learn_width:290.,course_doc_epoch:0,course_export_epoch:0,sent_epoch:0,ghost:None,course_located:false,course_export_kinds:[0;3],course_refresh_epoch:0,course_outline_epoch:0,path,stamp,revision:0,next_revision:1,saved_revision:0,undo:VecDeque::new(),redo:vec![],gesture:None,worker:None,after_save:None,quit:false,last_title:String::new(),popup_was_open:false,files:Default::default(),home:false,hover:None,brush_smooth:false,said:None,swing:None,swing_dt:0.,swing_clock:0.,shake:0.}
 }
 fn with_preferences(mut self,store:super::preferences::Store)->Self{
  let p=&store.value;self.timeline_h=p.timeline_h;self.timeline_collapsed=p.timeline_collapsed;self.inspector_split=p.inspector_split;self.inspector_width=p.inspector_width;self.timeline_view.set_width(p.timeline_label_width);self.learn_width=p.learn_width;self.learn_open=p.learn_open;self.show_bones=p.show_bones;self.show_grid=p.show_grid;self.snap=p.snap;self.fps=p.fps;
  if self.learn_open{self.learn=Some(course::Course::new());}
  self.preferences=store;self
 }
 fn sync_preferences(&mut self,force:bool){
  let p=&mut self.preferences.value;p.timeline_h=self.timeline_h;p.timeline_collapsed=self.timeline_collapsed;p.inspector_split=self.inspector_split;p.inspector_width=self.inspector_width;p.timeline_label_width=self.timeline_view.requested_width();p.learn_width=self.learn_width;p.learn_open=self.learn_open;p.show_bones=self.show_bones;p.show_grid=self.show_grid;p.snap=self.snap;p.fps=self.fps;
  if let Err(e)=self.preferences.flush(force){self.say(format!("{}: {e}",tr("Could not save preferences")),true);}
 }
 pub(super) fn course_stamp(&self)->(u64,u64,u64){(self.course_doc_epoch,self.revision,self.course_export_epoch)}
 pub(super) fn course_sent(&self)->u64{self.sent_epoch}
 pub(super) fn course_edit_in_progress(&self)->bool{self.gesture.is_some()}
 pub(super) fn course_exports(&self)->[u64;3]{self.course_export_kinds}
 pub(super) fn course_outline_stamp(&self)->u64{self.course_outline_epoch}
 pub(super) fn course_refresh_stamp(&self)->u64{self.course_refresh_epoch}
 pub(super) fn course_calm(&self)->bool{self.preferences.value.reduce_motion}
 pub(super) fn course_saved(&self)->bool{self.path.is_some()&&!self.dirty()}
 pub fn say(&mut self,s:impl Into<String>,bad:bool){self.status=s.into();self.bad=bad;self.said=if self.status.is_empty(){None}else{Some(Instant::now())};}
 pub fn selected_bone(&self)->Option<Id>{
  match &self.selection{Selection::Bone(b)=>Some(b.clone()),Selection::Slot(s)=>self.project.scene.slot(s).map(|s|s.bone.clone()),Selection::Attachment(a)=>self.project.scene.attachment(a).and_then(|a|self.project.scene.slot(&a.slot)).map(|s|s.bone.clone()),_=>None}
 }
 pub fn selected_slot(&self)->Option<Id>{match &self.selection{Selection::Slot(s)=>Some(s.clone()),Selection::Attachment(a)=>self.project.scene.attachment(a).map(|a|a.slot.clone()),_=>None}}
 pub fn selected_attachment(&self)->Option<Id>{match &self.selection{Selection::Attachment(a)=>Some(a.clone()),Selection::Slot(s)=>self.draw.items.iter().find(|d|self.project.scene.slots[d.slot].id==*s).map(|d|self.project.scene.attachments[d.attachment].id.clone()),_=>None}}
 pub fn clear_timeline_selection(&mut self){self.key=None;self.advanced_key=None;self.selected_keys.clear();}
 pub fn timeline_primary(&mut self,k:Option<TimelineKey>){self.key=None;self.advanced_key=None;if let Some(k)=k{match k.track{TimelineTrack::Bone(track)=>self.key=Some(KeySelect{track,key:k.key}),TimelineTrack::Advanced(track)=>self.advanced_key=Some(AdvancedKeyRef{track,key:k.key})}}}
 pub fn timeline_select(&mut self,k:TimelineKey,target:Selection,additive:bool){
  self.selection=target;self.selected_vertex=None;
  if additive{if let Some(i)=self.selected_keys.iter().position(|x|*x==k){self.selected_keys.remove(i);}else{self.selected_keys.push(k);}}
  else{self.selected_keys.clear();self.selected_keys.push(k);}
  self.timeline_primary(self.selected_keys.last().copied());self.playing=false;if let Some(t)=self.current_animation().and_then(|a|a.timeline_key_time(k)){self.set_time(t);}
 }
 pub fn timeline_begin_drag(&mut self,k:TimelineKey,target:Selection,x:f32){
  if !self.selected_keys.contains(&k){self.timeline_select(k,target,false)}else{self.selection=target}
  let Some(a)=self.current_animation()else{return};let Some(anchor)=a.timeline_key_time(k)else{return};
  let (min,max)=self.selected_keys.iter().filter_map(|k|a.timeline_key_time(*k)).fold((anchor,anchor),|(lo,hi),v|(lo.min(v),hi.max(v)));
  let keys=self.selected_keys.clone();self.begin_gesture();self.playing=false;self.timeline_drag=Some(TimelineDrag::Batch{keys,start_x:x,anchor,min,max,applied:0.});
 }
 /// Group selection is exact-time, can span normal and advanced tracks, and
 /// reuses the existing atomic retime + gesture undo path.
 pub(super) fn timeline_select_group(&mut self,keys:&[TimelineKey],target:Selection,additive:bool){
  let Some(first)=keys.first().copied()else{return};
  let Some(time)=self.current_animation().and_then(|a|a.timeline_key_time(first))else{return};
  self.selection=target;self.selected_vertex=None;
  if additive{
   let group:HashSet<_>=keys.iter().copied().collect();
   let mut selected:HashSet<_>=self.selected_keys.iter().copied().collect();
   if keys.iter().all(|k|selected.contains(k)){self.selected_keys.retain(|k|!group.contains(k));}
   else{self.selected_keys.extend(keys.iter().copied().filter(|k|selected.insert(*k)));}
  }else{self.selected_keys=keys.to_vec();}
  self.timeline_primary(self.selected_keys.last().copied());self.playing=false;self.set_time(time);
 }
 pub(super) fn copied(&self)->bool{self.clip.as_ref().is_some_and(|c|!c.is_empty())}
 pub(super) fn choose_all_keys(&mut self){
  let Some(a)=self.current_animation()else{return};
  let tracks=(0..a.tracks.len()).map(TimelineTrack::Bone).chain(a.advanced_tracks().map(TimelineTrack::Advanced)).collect::<Vec<_>>();
  self.selected_keys=tracks.into_iter().flat_map(|track|(0..a.timeline_key_count(track)).map(move|key|TimelineKey{track,key})).collect();self.timeline_primary(self.selected_keys.last().copied());
 }
 fn can_key(&mut self)->bool{if self.mix_open{return false}if self.mode!=Mode::Animate{self.say(tr("Switch to Animate to edit keys"),true);return false}self.anim.is_some()}
 /// The chosen keys, or the whole pose under the playhead when none are chosen.
 pub(super) fn copy_keys(&mut self,ctx:&Context){
  if !self.can_key(){return}let Some(a)=self.current_animation()else{return};
  let keys=if self.selected_keys.is_empty(){ply::clips::Keys::pose(&self.project.scene,a,self.time)}else{ply::clips::Keys::take(&self.project.scene,a,&self.selected_keys)};
  if keys.is_empty(){self.say(tr("Nothing in this animation has a key yet."),true);return}
  let text=if keys.is_pose(){tr("Pose copied · move the playhead and press Ctrl+V").to_owned()}else if keys.len()==1{tr("Key copied · move the playhead and press Ctrl+V").to_owned()}else{format!("{} {}",keys.len(),tr("keys copied · move the playhead and press Ctrl+V"))};
  // The system only tells a window about Ctrl+V when it holds some text.
  ctx.copy_text("Ply".into());self.clip=Some(keys);self.say(text,false);
 }
 fn put_keys(&mut self,keys:&ply::clips::Keys,flip:ply::clips::Flip)->bool{
  let Some(id)=self.anim.clone()else{return false};let at=self.time;let mut done=None;
  if flip==ply::clips::Flip::Swap&&ply::clips::pairs(&self.project.scene).iter().all(Option::is_none){self.say(tr("No left and right found. Give the bones names like Arm L and Arm R."),true);return false}
  let changed=self.edit(false,|p|{let mut a=p.scene.animation(&id).ok_or("No animation")?.clone();done=Some(keys.put(&p.scene,&mut a,at,flip)?);*p.scene.animation_mut(&id).unwrap()=a;Ok(())});
  self.playing=false;
  if let Some((new,late))=done{
   if new.is_empty(){self.say(if late>0{tr("The playhead is too close to the end for these keys.")}else{tr("The bones these keys belong to are not in this project.")},true);return false}
   self.selected_keys=if keys.is_pose(){Vec::new()}else{new};self.timeline_primary(self.selected_keys.last().copied());self.set_time(at);
   if late>0{self.say(format!("{late} {}",tr("keys fell past the end and were left out. Make the animation longer to fit them.")),true);}
   return changed||late>0
  }false
 }
 pub(super) fn paste_keys(&mut self,flip:ply::clips::Flip){
  if !self.can_key(){return}let Some(keys)=self.clip.take()else{self.say(tr("Nothing copied yet. Press Ctrl+C on a pose first."),true);return};
  if self.put_keys(&keys,flip)&&!self.bad{self.say(match flip{ply::clips::Flip::No=>tr("Pasted"),ply::clips::Flip::Swap=>tr("Pasted with left and right swapped"),ply::clips::Flip::Mirror=>tr("Pasted as in a mirror")},false);}
  self.clip=Some(keys);
 }
 /// Where the course wants to be: this clip, at this time.
 fn go_to(&mut self,clip:&str,t:f32){
  let Some(id)=self.project.scene.animations.iter().find(|a|a.name==clip).map(|a|a.id.clone())else{return};
  self.mix_open=false;self.playing=false;if self.anim.as_ref()!=Some(&id){self.anim=Some(id);self.texture_dirty=true;self.clear_timeline_selection();self.timeline_offset=0.;}
  self.set_mode(Mode::Animate);self.timeline_collapsed=false;self.set_time(t);
 }
 /// How the chosen keys go on to the next one; without a choice, the keys at the playhead.
 pub(super) fn speed_keys(&mut self,v:ply::clips::Speed){
  if !self.can_key(){return}let Some(id)=self.anim.clone()else{return};let (at,chosen)=(self.time,self.selected_keys.clone());let mut n=0;
  self.edit(false,|p|{let a=p.scene.animation_mut(&id).ok_or("No animation")?;
   for (i,tr) in a.tracks.iter_mut().enumerate(){for (j,k) in tr.keys.iter_mut().enumerate(){
    let on=if chosen.is_empty(){(k.time-at).abs()<0.008}else{chosen.contains(&TimelineKey{track:TimelineTrack::Bone(i),key:j})};if on{v.set(k);n+=1;}
   }}Ok(())});
  if n==0{self.say(tr("No key here. Choose some keys, or go to one."),true);}else{self.say(format!("{} · {n}",tr(speed_name(v))),false);}
 }
 pub(super) fn turn_pose(&mut self,flip:ply::clips::Flip){
  if !self.can_key(){return}let Some(a)=self.current_animation()else{return};let keys=ply::clips::Keys::pose(&self.project.scene,a,self.time);
  if keys.is_empty(){self.say(tr("Nothing in this animation has a key yet."),true);return}
  self.put_keys(&keys,flip);
 }
 pub(super) fn timeline_begin_group_drag(&mut self,keys:&[TimelineKey],target:Selection,x:f32){
  let Some(first)=keys.first().copied()else{return};
  let selected:HashSet<_>=self.selected_keys.iter().copied().collect();
  if !keys.iter().all(|k|selected.contains(k)){self.timeline_select_group(keys,target.clone(),false);}
  self.timeline_begin_drag(first,target,x);
 }
 pub fn set_selection(&mut self,s:Selection){if self.selection!=s{self.selection=s;self.selected_vertex=None;self.mesh_outline.clear();self.mesh_preview=None;self.mesh_edges=None;if self.tool==Tool::Mesh&&self.mode==Mode::Setup{self.camera.fit=true;self.texture_dirty=true;self.mesh_reveal_asset=true;if !self.bad{self.status.clear();}}}self.clear_timeline_selection();}
 pub fn mesh_active(&self)->bool{self.tool==Tool::Mesh&&self.mode==Mode::Setup&&self.selected_attachment().is_some()}
 pub fn set_tool(&mut self,t:Tool){
  if self.mix_open&&!matches!(t,Tool::Select|Tool::Pan){return}
  if t==Tool::Mesh{self.enter_mesh();return}
  if self.tool==Tool::Mesh{self.mesh_outline.clear();self.mesh_preview=None;self.mesh_edges=None;if let Some(camera)=self.mesh_camera.take(){self.camera=camera;}}
  self.tool=t;
 }
 pub fn enter_mesh(&mut self){
  if self.tool!=Tool::Mesh&&self.mode==Mode::Setup{self.mesh_camera=Some(self.camera);self.camera.fit=true;self.mesh_op=MeshOp::Move;}
  self.tool=Tool::Mesh;
  if let Some(id)=self.selected_attachment(){self.set_selection(Selection::Attachment(id));self.tree=Tree::Assets;self.mesh_reveal_asset=true;self.texture_dirty=true;self.say("",false);}
  else{self.say(tr("Select an attachment to edit its mesh"),false);}
 }
 pub fn ensure_mesh_preview(&mut self){
  if !self.mesh_active(){self.mesh_preview=None;self.mesh_edges=None;return}
  let Some(id)=self.selected_attachment()else{return};
  if self.mesh_preview.as_ref().is_some_and(|(old,epoch,_)|*old==id&&*epoch==self.pose_epoch){return}
  self.mesh_preview=PreparedDraw::isolated(&self.project.scene,&self.rig,&self.pose,&id).map(|d|{
   if self.mesh_edges.as_ref().is_none_or(|(old,_)|*old!=id){self.mesh_edges=Some((id.clone(),Arc::new(mesh_edit::wire_edges(&d.indices))))}
   (id,self.pose_epoch,d)
  });
 }
 pub fn set_mesh_op(&mut self,op:MeshOp){if self.mesh_op!=op{self.mesh_outline.clear();self.mesh_op=op;if op==MeshOp::Weights{self.weight_select_only=true;if self.weight_bone.is_none(){self.weight_bone=self.selected_bone();}}}}
 pub fn request_mesh(&mut self,id:Id,mesh:Option<Mesh>){
  let Some(a)=self.project.scene.attachment(&id)else{return};
  if a.mesh.is_some(){self.pending_mesh=Some((id,mesh));self.pending_mesh_fallback=false;self.dialog=Some(Dialog::MeshReplace);}
  else{self.apply_mesh(id,mesh,false)}
 }
 fn apply_mesh(&mut self,id:Id,mesh:Option<Mesh>,confirmed:bool){
  let outline=self.mesh_op==MeshOp::Outline&&mesh.is_some();if self.edit(true,|p|p.replace_mesh(&id,mesh,confirmed)){if outline{self.course_outline_epoch=self.course_outline_epoch.wrapping_add(1);}self.selected_vertex=None;self.mesh_outline.clear();self.mesh_op=MeshOp::Move;self.texture_dirty=true;self.camera.fit=true;self.say(tr("Mesh updated"),false);}
 }
 pub fn auto_fit_mesh(&mut self,ctx:&Context,id:Id){
  let Some(a)=self.project.scene.attachment(&id)else{return};let Some(t)=self.project.textures.get(&a.texture).cloned()else{return};let(w,h,c,r)=(a.width,a.height,self.mesh_cols,self.mesh_rows);
  self.worker(ctx,"Auto-fit mesh",move||Reply::MeshAuto((||{let img=t.decode()?;let report=mesh_edit::auto_mesh_report(&img,c,r)?;let fallback=report.grid_fallback;let mut m=report.mesh;let sx=w as f32/img.width()as f32;let sy=h as f32/img.height()as f32;for v in &mut m.vertices{v.x*=sx;v.y*=sy;}Ok((id,m,fallback))})()));
 }
 pub fn finish_outline(&mut self){
  let Some(id)=self.selected_attachment()else{return};let Some(a)=self.project.scene.attachment(&id)else{return};
  match mesh_edit::from_outline(a.width,a.height,&self.mesh_outline){Ok(mesh)=>self.request_mesh(id,Some(mesh)),Err(err)=>self.say(err,true)}
 }
 pub fn delete_mesh_vertex(&mut self){let Some(id)=self.selected_attachment()else{return};let Some(i)=self.selected_vertex else{return};if self.edit(true,|p|p.remove_mesh_vertex(&id,i)){self.selected_vertex=None;self.mesh_preview=None;}}
 pub fn inspect_mesh_weight(&mut self,id:&str,index:usize){
  self.selected_vertex=Some(index);
  if let Some(a)=self.project.scene.attachment(id){if let Some(v)=a.mesh.as_ref().and_then(|m|m.vertices.get(index)){
   self.weight_bone=v.weights.iter().max_by(|a,b|a.weight.total_cmp(&b.weight)).map(|w|w.bone.clone()).or_else(||self.project.scene.slot(&a.slot).map(|s|s.bone.clone()));
   self.refresh_mesh_weight(id);
  }}
 }
 pub fn refresh_mesh_weight(&mut self,id:&str){
  let Some(a)=self.project.scene.attachment(id)else{return};let Some(v)=a.mesh.as_ref().and_then(|m|self.selected_vertex.and_then(|i|m.vertices.get(i)))else{return};
  self.weight_value=self.weight_bone.as_ref().and_then(|b|v.weights.iter().find(|w|&w.bone==b)).map_or_else(||if v.weights.is_empty()&&self.project.scene.slot(&a.slot).is_some_and(|s|Some(&s.bone)==self.weight_bone.as_ref()){1.}else{0.},|w|w.weight);
 }
 pub fn paint_mesh_weights(&mut self,id:&str,centers:&[GVec],radius:f32){
  let Some(bone)=self.weight_bone.clone().or_else(||self.selected_bone())else{return};
  let Some((_,_,preview))=&self.mesh_preview else{return};let Some(a)=self.project.scene.attachment(id)else{return};let Some(slot)=self.project.scene.slot(&a.slot)else{return};let Some(mesh)=a.mesh.as_ref()else{return};let Some(world)=self.pose.slot_transform(&self.rig,slot,a)else{return};
  let slot_bone=slot.bone.clone();let mut changes=Vec::new();let radius=radius.max(0.1);
  if self.brush_smooth{
   let amount:Vec<(usize,f32)>=preview.positions.iter().enumerate().map(|(i,p)|(i,centers.iter().map(|c|{let d=p.distance(*c);if d>radius{0.}else{(1.-(d/radius).powi(2)).powi(2)*self.brush_strength.max(0.15)}}).fold(0.,f32::max))).filter(|a|a.1>0.001).collect();
   match ply::rigging::smooth_weights(mesh,&amount,&slot_bone,world,&self.rig,&self.pose){Ok(c)=>changes=c,Err(e)=>{self.say(e,true);return}}
  }else{
  for (i,&pos) in preview.positions.iter().enumerate(){let amount=1.-centers.iter().fold(1.0f32,|remaining,center|{let d=pos.distance(*center);if d>radius{remaining}else{remaining*(1.-self.brush_strength*(1.-d/radius).powi(2))}});if amount<=0.000001{continue}let Some(v)=mesh.vertices.get(i)else{continue};let mut next=v.clone();
   if let Err(err)=mesh_edit::paint_weight(&mut next,&slot_bone,&bone,amount,self.brush_erase,world,&self.rig,&self.pose){self.say(err,true);return}
   if next!=*v{changes.push((i,next));}
  }}
  if changes.is_empty(){return}
  if let Some(m)=self.project.scene.attachments.iter_mut().find(|a|a.id==id).and_then(|a|a.mesh.as_mut()){for(i,v)in changes{m.vertices[i]=v;}}
 }
 pub fn cancel_gesture(&mut self,why:String){if let Some(s)=self.gesture.take(){self.project=s.project;let _=self.rebuild();}self.say(why,true);}

 pub fn current_animation(&self)->Option<&Animation>{self.anim.as_ref().and_then(|id|self.project.scene.animation(id))}
 pub fn selected_mix(&self)->Option<&MixPreset>{self.mix_id.as_ref().and_then(|id|self.project.scene.mixes.iter().find(|m|m.id==*id))}
 pub fn duration(&self)->f32{if self.mix_open{self.selected_mix().map(|m|m.duration).unwrap_or(1.)}else{self.current_animation().map(|a|a.duration).unwrap_or(1.)}}
 pub fn toggle_mixer(&mut self){
  self.finish_gesture();self.playing=false;self.pose_dirty=true;self.texture_dirty=true;self.time=0.;self.clear_timeline_selection();self.onion=false;
  if self.mix_open{self.mix_open=false;return}
  if self.project.scene.animations.is_empty(){self.say(tr("Create an animation first"),true);return}
  self.set_mode(Mode::Animate);self.set_tool(Tool::Select);self.mix_open=true;self.timeline_collapsed=false;
  if self.selected_mix().is_none(){self.mix_id=self.project.scene.mixes.first().map(|m|m.id.clone());}
 }
 pub fn add_mix(&mut self){
  let Some(a)=self.current_animation().or_else(||self.project.scene.animations.first())else{return};let clip=a.id.clone();let duration=a.duration;let name=format!("{} {}",tr("Mix"),self.project.scene.mixes.len()+1);
  let mut created=None;if self.edit(true,|p|{let id=p.id("mix");p.scene.mixes.push(MixPreset{id:id.clone(),name,duration,looping:true,layers:vec![MixLayer::clip(clip)]});created=Some(id);Ok(())}){self.mix_id=created;self.time=0.;self.pose_dirty=true}
 }
 pub fn change_mix(&mut self,m:MixPreset,gesture:bool){
  let id=m.id.clone();if gesture{self.begin_gesture();if let Some(old)=self.project.scene.mixes.iter_mut().find(|a|a.id==id){*old=m;self.mix_plan=None;self.pose_dirty=true;}}
  else{self.edit(false,|p|{*p.scene.mixes.iter_mut().find(|a|a.id==id).ok_or("Unknown mix")?=m;Ok(())});}
 }
 pub fn remove_mix(&mut self){if let Some(id)=self.mix_id.clone(){self.edit(true,|p|{p.scene.mixes.retain(|m|m.id!=id);Ok(())});self.mix_id=self.project.scene.mixes.first().map(|m|m.id.clone());self.time=0.;}}
 
 /// The length of the clip alone. Keys stay where they are, so it cannot end before the last of them.
 pub fn set_duration(&mut self,d:f32){
  let Some(a)=self.current_animation()else{return};let id=a.id.clone();
  if self.edit(false,|p|p.scene.animation_mut(&id).ok_or("Missing animation")?.duration_set(d)){self.set_time(self.time);}
  else{self.say(tr("Some keys lie after that. Move them first, or make the whole animation faster with the button next to its name"),true);}
 }
 /// The whole animation slower or faster, with every key in it.
 pub fn stretch_animation(&mut self,d:f32){
  let Some(a)=self.current_animation()else{return};let (id,by)=(a.id.clone(),d/a.duration);let time=self.time*by;
  if (by-1.).abs()<1e-5{return}
  if self.edit(true,|p|p.scene.animation_mut(&id).ok_or("Missing animation")?.stretch(d)){self.timeline_view.forget_range();self.set_time(time);self.say("",false);}
  else{self.say(tr("That is so short that keys would fall on one another"),true);}
 }
 /// Shows another animation from its beginning.
 pub fn show_animation(&mut self,id:Option<Id>){self.anim=id;self.time=0.;self.playing=false;self.pose_dirty=true;self.texture_dirty=true;self.clear_timeline_selection();self.timeline_offset=0.;}
 pub fn set_time(&mut self,t:f32){self.time=t.clamp(0.,self.duration());self.pose_dirty=true;}
 pub fn snap_time(&self,t:f32)->f32{let t=if self.snap{(t*self.fps as f32).round()/self.fps as f32}else{t};t.clamp(0.,self.duration())}
 fn snapshot(&self)->Snapshot{Snapshot{project:self.project.clone(),revision:self.revision,deep_bytes:deep_history_bytes(&self.project)}}
 fn history_usage(&self)->usize{
  let mut images=HashSet::new();let mut deforms=HashSet::new();
  for p in std::iter::once(&self.project).chain(self.reference_return.iter().map(|p|&p.project)){
   for t in p.textures.values(){images.insert(Arc::as_ptr(&t.png) as usize);}
   for k in p.scene.animations.iter().flat_map(|a|&a.deform_tracks).flat_map(|t|&t.keys){deforms.insert(Arc::as_ptr(&k.value) as usize);}
  }
  let mut bytes=0usize;
  for snapshot in self.undo.iter().chain(&self.redo).chain(self.reference_return.iter().flat_map(|p|p.undo.iter().chain(&p.redo))){
   bytes=bytes.saturating_add(snapshot.deep_bytes);
   for t in snapshot.project.textures.values(){if images.insert(Arc::as_ptr(&t.png) as usize){bytes=bytes.saturating_add(t.png.len());}}
   for k in snapshot.project.scene.animations.iter().flat_map(|a|&a.deform_tracks).flat_map(|t|&t.keys){if deforms.insert(Arc::as_ptr(&k.value) as usize){bytes=bytes.saturating_add(k.value.len()*8);}}
  }bytes
 }
 fn trim_history(&mut self){
  while self.undo.len()+self.redo.len()+self.reference_return.as_ref().map_or(0,|p|p.undo.len()+p.redo.len())>48||self.history_usage()>HISTORY_BYTES{
   if self.undo.pop_front().is_none(){if self.redo.is_empty(){break}self.redo.remove(0);}
  }
 }
 fn push_undo(&mut self,s:Snapshot){self.undo.push_back(s);self.redo.clear();self.trim_history();if self.undo.is_empty(){self.say(tr("Undo memory budget reached"),true);}self.revision=self.next_revision;self.next_revision=self.next_revision.wrapping_add(1).max(1);}
 pub fn rebuild(&mut self)->Result<()>{
  self.rig=self.project.validate()?;self.mix_plan=None;self.draw=DrawList::new(&self.project.scene,&self.rig,self.skin.as_deref());self.pose_dirty=true;
  self.textures.retain(|name,(bytes,_)|self.project.textures.get(name).is_some_and(|t|Arc::ptr_eq(&t.png,bytes)));self.alpha_masks.retain(|name,_|self.textures.contains_key(name));self.texture_dirty=true;self.onion_cache=None;self.mesh_preview=None;self.mesh_edges=None;Ok(())
 }
 pub fn edit<F>(&mut self,structure:bool,op:F)->bool where F:FnOnce(&mut Project)->Result<()>{
  self.finish_gesture();let before=self.snapshot();
  if let Err(e)=op(&mut self.project){self.project=before.project;self.say(e,true);return false}
  self.project.synchronize_version();if self.project==before.project{return false}
  if !structure{if let Err(e)=self.project.scene.validate(){self.project=before.project;self.say(e,true);return false}}
  if structure||self.mode==Mode::Setup&&(self.project.scene.imported_rig.is_some()||self.project.scene.animations.iter().any(|a|!a.deform_tracks.is_empty())){if let Err(e)=self.rebuild(){self.project=before.project;let _=self.rebuild();self.say(e,true);return false}}
  self.push_undo(before);self.mix_plan=None;self.pose_dirty=true;self.texture_dirty=true;true
 }
 pub fn begin_gesture(&mut self){if self.gesture.is_none(){self.gesture=Some(self.snapshot());}}
 pub fn add_joint(&mut self,id:&str,at:GVec){let mut new=None;if self.edit(true,|p|{new=Some(p.add_joint(id,at)?);Ok(())}){if let Some(n)=new{self.set_selection(Selection::Bone(n));}self.say(tr("It bends here now. Drag the joint to move it, or press Animate to try."),false);}}
 /// Does something to the project as it was when the drag began. What cannot be done leaves the last state.
 pub fn reshape(&mut self,op:impl FnOnce(&mut Project)->Result<()>){
  let Some(g)=&self.gesture else{return};let mut p=g.project.clone();if op(&mut p).is_err()||p.scene.validate().is_err(){return}
  self.project=p;if let Ok(rig)=self.project.scene.validate(){self.rig=rig;self.mix_plan=None;self.draw=DrawList::new(&self.project.scene,&self.rig,self.skin.as_deref());self.pose_dirty=true;self.onion_cache=None;}
 }
 pub fn finish_gesture(&mut self){
  if let Some(s)=self.gesture.take(){self.project.synchronize_version();if self.project!=s.project{if let Err(e)=self.project.validate(){self.project=s.project;let _=self.rebuild();self.say(e,true);}else{self.push_undo(s);self.mix_plan=None;self.pose_dirty=true;if self.mode==Mode::Setup&&(self.project.scene.imported_rig.is_some()||self.project.scene.animations.iter().any(|a|!a.deform_tracks.is_empty())){let _=self.rebuild();}}}}
 }
 pub fn undo(&mut self){self.finish_gesture();if let Some(s)=self.undo.pop_back(){let now=self.snapshot();self.redo.push(now);self.project=s.project;self.revision=s.revision;self.trim_history();self.reconcile();}}
 pub fn redo(&mut self){self.finish_gesture();if let Some(s)=self.redo.pop(){let now=self.snapshot();self.undo.push_back(now);self.project=s.project;self.revision=s.revision;self.trim_history();self.reconcile();}}
 fn reconcile(&mut self){
  if self.anim.as_ref().is_none_or(|id|self.project.scene.animation(id).is_none()){self.anim=self.project.scene.animations.first().map(|a|a.id.clone())}
  if self.skin.as_ref().is_some_and(|id|!self.project.scene.skins.iter().any(|s|s.id==*id)&&!self.project.scene.skin_sets.iter().any(|s|s.id==*id)){self.skin=mixing::active_skin(&self.project.scene).map(str::to_owned)}
  if self.selected_mix().is_none(){self.mix_id=self.project.scene.mixes.first().map(|m|m.id.clone())}self.mix_plan=None;
  let valid=match &self.selection{Selection::Bone(i)=>self.project.scene.bone(i).is_some(),Selection::Slot(i)=>self.project.scene.slot(i).is_some(),Selection::Attachment(i)=>self.project.scene.attachment(i).is_some(),Selection::Skin(i)=>self.project.scene.skins.iter().any(|s|s.id==*i)||self.project.scene.skin_sets.iter().any(|s|s.id==*i),Selection::Ik(i)=>self.project.scene.imported_rig.as_ref().is_some_and(|r|r.ik.iter().any(|c|c.id==*i))||self.project.scene.constraints.iter().any(|c|c.id==*i)||self.project.scene.live_ik.iter().any(|c|c.id==*i)||self.project.scene.transform_constraints.iter().any(|c|c.id==*i)||self.project.scene.path_constraints.iter().any(|c|c.id==*i)||self.project.scene.clipping.iter().any(|c|c.id==*i),Selection::Event(i)=>self.current_animation().is_some_and(|a|*i<a.events.len()),Selection::None=>true};
  if !valid{self.selection=Selection::None}self.clear_timeline_selection();self.selected_vertex=None;self.time=self.time.clamp(0.,self.duration());let _=self.rebuild();
 }
 pub fn ensure_pose(&mut self){if !self.pose_dirty{return}
  let scene=&self.project.scene;
  let mix=if self.mix_open&&self.mode==Mode::Animate{self.mix_id.as_ref().and_then(|id|scene.mixes.iter().find(|m|m.id==*id))}else{None};
  if let Some(m)=mix{
   if self.mix_plan.as_ref().is_none_or(|p|!p.matches(&m.id)){self.mix_plan=MixPlan::new(scene,&self.rig,m).ok();}
   if let Some(plan)=&self.mix_plan{plan.evaluate_into(scene,&self.rig,m,self.time,false,&mut self.pose,&mut self.mix_scratch);}
  }else{let a=if self.mode==Mode::Animate&&!self.mix_open{self.anim.as_ref().and_then(|i|scene.animation(i))}else{None};self.rig.evaluate_into(scene,a,self.time,false,&mut self.pose);}
  if !scene.sway.is_empty()&&(self.playing&&self.mode==Mode::Animate||self.shake>0.){
   if self.swing.as_ref().is_none_or(|s|!s.same_bones(scene)){self.swing=Some(ply::sway::Swing::new(scene,&self.rig));}
   let s=self.swing.as_mut().unwrap();s.tune(scene,&self.rig);s.go(scene,&self.rig,&mut self.pose,std::mem::take(&mut self.swing_dt),ply::sway::gust(self.swing_clock,0.45));
  }else{self.swing=None;}
self.texture_dirty|=self.draw.deform(&self.project.scene,&self.pose)||self.onion&&!self.playing;self.pose_dirty=false;self.pose_epoch=self.pose_epoch.wrapping_add(1);}
 /// Shows how hair, tails and clothes swing, without playing anything.
 pub fn try_sway(&mut self){
  if self.project.scene.sway.is_empty()||self.playing{return}
  self.shake=3.;self.swing_dt=0.;self.pose_dirty=true;self.ensure_pose();if let Some(s)=&mut self.swing{s.push(0.4);}
 }
 pub fn shaking(&self)->bool{self.shake>0.6}
 /// Everything back where it was posed, for working on it.
 pub fn calm(&mut self){if self.shake>0.{self.shake=0.;self.pose_dirty=true;self.ensure_pose();}}
 pub fn bone_transform(&self,id:&str)->Option<Transform>{let i=*self.rig.by_id.get(id)?;Some(if self.mode==Mode::Animate{self.pose.local[i]}else{self.project.scene.bones[i].rest})}
 /// Set a local transform. Animate writes scalar keys at the playhead, Setup edits rest.
 pub fn set_bone_transform(&mut self,id:&str,t:Transform,properties:&[Property]){if self.mix_open{return}
  if !t.valid(){return}let Some(i)=self.rig.by_id.get(id).copied()else{return};
  if self.mode==Mode::Setup{self.project.scene.bones[i].rest=t}
  else if let Some(aid)=self.anim.clone(){let time=self.time;let rest=self.project.scene.bones[i].rest;let a=self.project.scene.animation_mut(&aid).unwrap();for &property in properties{let _=a.author_key(id,property,time,t.get(property),rest.get(property));}}
  self.pose_dirty=true;
 }
 pub fn slot_state(&self,id:&str)->Option<SlotPose>{self.rig.slot_by_id.get(id).and_then(|&i|self.pose.slots.get(i)).copied()}
 pub fn slot_attachment(&self,id:&str)->Option<Id>{self.draw.items.iter().find(|d|self.project.scene.slots[d.slot].id==id).map(|d|self.project.scene.attachments[d.attachment].id.clone())}
 pub fn change_slot(&mut self,id:&str,value:AdvancedValue){if self.mix_open{return}
  let Some(old)=self.slot_state(id)else{return};
  if self.mode==Mode::Setup{let id=id.to_owned();self.edit(matches!(value,AdvancedValue::Attachment(_)),|p|{let s=p.scene.slots.iter_mut().find(|s|s.id==id).ok_or("Missing slot")?;match value{AdvancedValue::Visibility(v)=>s.visible=v,AdvancedValue::Color(v)=>s.color=v.value,AdvancedValue::Attachment(v)=>s.attachment=v,_=>return Err("Invalid slot edit".into())}Ok(())});return}
  let Some(aid)=self.anim.clone()else{return};let old_attachment=self.slot_attachment(id);let time=self.time;
  self.playing=false;
  self.edit(false,|p|{let a=p.scene.animation_mut(&aid).ok_or("No animation")?;
   match value{
    AdvancedValue::Visibility(v)=>{if time>0.&&!a.visibility_tracks.iter().any(|t|t.slot==id){a.set_visibility(id,0.,old.visible)?}a.set_visibility(id,time,v)?},
    AdvancedValue::Color(v)=>{if time>0.&&!a.color_tracks.iter().any(|t|t.slot==id){a.set_color(id,0.,old.color)?}a.set_color(id,time,v.value)?},
    AdvancedValue::Attachment(v)=>{if time>0.&&!a.attachment_tracks.iter().any(|t|t.slot==id){a.set_attachment(id,0.,old_attachment)?}a.set_attachment(id,time,v)?},
    _=>return Err("Invalid slot edit".into())
   }Ok(())});
 }
 pub fn move_slot_order(&mut self,id:&str,direction:isize){
  let mut order:Vec<_>=self.pose.draw_order.iter().map(|&i|self.project.scene.slots[i].id.clone()).collect();
  let Some(i)=order.iter().position(|s|s==id)else{return};let j=i as isize+direction;if j<0||j>=order.len()as isize{return}let old=order.clone();order.swap(i,j as usize);
  if self.mode==Mode::Setup{self.edit(true,|p|{p.scene.slots.swap(i,j as usize);Ok(())});return}
  let Some(aid)=self.anim.clone()else{return};let time=self.time;self.playing=false;
  self.edit(false,|p|{let a=p.scene.animation_mut(&aid).ok_or("No animation")?;if time>0.&&a.draw_order_keys.is_empty(){a.set_draw_order(0.,old)?}a.set_draw_order(time,order)});
 }
 pub fn key_draw_order(&mut self){if self.mode!=Mode::Animate{return}let Some(aid)=self.anim.clone()else{return};let time=self.time;let order=self.pose.draw_order.iter().map(|&i|self.project.scene.slots[i].id.clone()).collect();self.edit(false,|p|p.scene.animation_mut(&aid).ok_or("No animation")?.set_draw_order(time,order));}
 pub fn key_slot(&mut self,id:&str){if self.mode!=Mode::Animate{return}let Some(aid)=self.anim.clone()else{return};let Some(s)=self.slot_state(id)else{return};let att=self.slot_attachment(id);let time=self.time;self.edit(false,|p|{let a=p.scene.animation_mut(&aid).ok_or("No animation")?;a.set_visibility(id,time,s.visible)?;a.set_color(id,time,s.color)?;a.set_attachment(id,time,att)?;Ok(())});}
 fn deform_value(&self,id:&str)->Option<Vec<[f32;2]>>{
  let i=*self.rig.attachment_by_id.get(id)?;let n=self.project.scene.attachments[i].mesh.as_ref()?.vertices.len();
  let offsets=self.pose.deforms.get(i).map(Vec::as_slice).unwrap_or_default();
  Some((0..n).map(|i|offsets.get(i).copied().unwrap_or_default().to_array()).collect())
 }
 pub fn key_deform(&mut self,id:&str,reset:bool){if self.mode!=Mode::Animate{return}let Some(aid)=self.anim.clone()else{return};let Some(mut value)=self.deform_value(id)else{return};if reset{value.fill([0.,0.]);}let time=self.time;self.playing=false;
  self.edit(false,|p|{let a=p.scene.animation_mut(&aid).ok_or("No animation")?;if time>0.&&!a.deform_tracks.iter().any(|t|t.attachment==id){a.set_deform(id,0.,vec![[0.,0.];value.len()])?;}a.set_deform(id,time,value)?;Ok(())});
 }
 pub fn begin_deform_vertex(&mut self,id:&str,index:usize)->Option<(AdvancedKeyRef,GVec)>{
  let aid=self.anim.clone()?;let value=self.deform_value(id)?;let origin=GVec::from_array(*value.get(index)?);let time=self.time;
  self.begin_gesture();self.playing=false;let a=self.project.scene.animation_mut(&aid)?;
  if time>0.&&!a.deform_tracks.iter().any(|t|t.attachment==id){if let Err(err)=a.set_deform(id,0.,vec![[0.,0.];value.len()]){self.say(err,true);self.finish_gesture();return None}}
  let key=match a.set_deform(id,time,value){Ok(k)=>k,Err(err)=>{self.say(err,true);self.finish_gesture();return None}};
  let track=a.deform_tracks.iter().position(|t|t.attachment==id)?;self.project.synchronize_version();self.pose_dirty=true;
  Some((AdvancedKeyRef{track:AdvancedTrackRef{property:AdvancedProperty::Deform,track},key},origin))
 }
 pub fn update_deform_vertex(&mut self,key:AdvancedKeyRef,index:usize,offset:GVec){
  if !offset.is_finite()||offset.abs().max_element()>1.0e7{return}
  let Some(aid)=self.anim.as_ref()else{return};let Some(a)=self.project.scene.animation_mut(aid)else{return};
  if let Some(k)=a.deform_tracks.get_mut(key.track.track).and_then(|t|t.keys.get_mut(key.key)){if let Some(v)=Arc::make_mut(&mut k.value).get_mut(index){*v=offset.to_array();self.pose_dirty=true;}}
 }
 pub fn key_pose(&mut self){if self.mix_open||self.mode!=Mode::Animate{return}if self.tool==Tool::Mesh{if let Some(id)=self.selected_attachment(){self.key_deform(&id,false);return}}if let Some(id)=self.selected_slot(){self.key_slot(&id);return}let Some(id)=self.selected_bone()else{return};let Some(t)=self.bone_transform(&id)else{return};if self.anim.is_none(){return}self.begin_gesture();self.set_bone_transform(&id,t,&Property::ALL);self.finish_gesture();}
 pub fn set_mode(&mut self,m:Mode){if self.mode!=m{if m==Mode::Setup{self.mix_open=false;}self.finish_gesture();self.mesh_outline.clear();self.mesh_preview=None;if m==Mode::Animate{if self.tool==Tool::Bone{self.tool=Tool::Select;}if let Some(camera)=self.mesh_camera.take(){self.camera=camera;}}else if self.tool==Tool::Mesh{self.mesh_camera=Some(self.camera);self.camera.fit=true;self.mesh_op=MeshOp::Move;}self.mode=m;self.playing=false;self.pose_dirty=true;self.texture_dirty=true;self.clear_timeline_selection();if m==Mode::Animate&&self.anim.is_none(){self.dialog=Some(Dialog::Animation);self.draft_name="Idle".into();self.draft_duration=2.;}}}
 pub fn set_skin(&mut self,id:Option<Id>){self.skin=id;self.draw=DrawList::new(&self.project.scene,&self.rig,self.skin.as_deref());self.pose_dirty=true;self.texture_dirty=true;self.onion_cache=None;}
 fn dirty(&self)->bool{self.revision!=self.saved_revision||self.gesture.as_ref().is_some_and(|g|g.project!=self.project)}
 pub fn busy(&self)->bool{self.worker.is_some()}
 fn perform_pending(&mut self,ctx:&Context,mut a:Pending){
  self.playing=false;self.finish_gesture();
  if matches!(a,Pending::CourseReference(_))&&self.reference_return.is_none(){self.do_pending(ctx,a);return}
  if self.reference_return.is_some()&&!matches!(a,Pending::CourseReference(_)|Pending::ResumePractice|Pending::ResumeThen(_)){a=Pending::ResumeThen(Box::new(a));}
  if self.dirty(){self.dialog=Some(Dialog::Confirm(a));return}
  self.do_pending(ctx,a)
 }
 fn park_practice(&mut self){
  if self.reference_return.is_some(){return}
  let project=std::mem::replace(&mut self.project,Project::empty("Untitled",Canvas::default()));let mut sheet=std::mem::take(&mut self.timeline_view);sheet.clear_sheet_cache();
  self.reference_return=Some(ParkedPractice{project,path:self.path.take(),stamp:self.stamp.take(),revision:self.revision,saved_revision:self.saved_revision,next_revision:self.next_revision,
   undo:std::mem::take(&mut self.undo),redo:std::mem::take(&mut self.redo),camera:self.camera,mode:self.mode,skin:self.skin.clone(),animation:self.anim.clone(),selection:self.selection.clone(),time:self.time,tool:self.tool,tree:self.tree,zoom:self.timeline_zoom,offset:self.timeline_offset,mix_open:self.mix_open,mix_id:self.mix_id.clone(),export_epoch:self.course_export_epoch,key:self.key,advanced_key:self.advanced_key,selected_keys:self.selected_keys.clone(),mesh_camera:self.mesh_camera,mesh_op:self.mesh_op,graph:self.graph,sheet,only_selected:self.only_selected,onion:self.onion,timeline_collapsed:self.timeline_collapsed,export_kinds:self.course_export_kinds,refresh_epoch:self.course_refresh_epoch,outline_epoch:self.course_outline_epoch});
 }
 fn import_course_kit(&mut self,ctx:&Context,kit:course::Kit){
  if !course::build::BuildSession::can_continue(self,kit)||self.project.scene.bones.len()!=1||!self.project.scene.slots.is_empty(){self.say(tr("Start with the empty practice rig"),true);return}
  self.worker(ctx,"Import image",move||Reply::CourseArt(course::build::imported(kit)));
 }
 fn locate_course_control(&mut self,loc:course::Locate){
  match loc{
   course::Locate::Bone(id)=>{if self.project.scene.bone(&id).is_some(){self.tree=Tree::Bones;let mut parent=self.project.scene.bone(&id).and_then(|b|b.parent.clone());while let Some(p)=parent{self.collapsed.remove(&p);parent=self.project.scene.bone(&p).and_then(|b|b.parent.clone());}self.set_selection(Selection::Bone(id));self.course_located=true;}},
   course::Locate::Slot(id)=>{if self.project.scene.slot(&id).is_some(){self.tree=Tree::Slots;self.set_selection(Selection::Slot(id));self.course_located=true;}},
   course::Locate::TrackBone(id,property)=>{if self.project.scene.bone(&id).is_some(){self.locate_course_control(course::Locate::Bone(id.clone()));let query=match property{Some(p)=>p.label(),None=>id.as_str()};self.timeline_view.reveal_course_channel(Some(&id),query);self.only_selected=true;self.timeline_collapsed=false;self.graph=false;self.timeline_zoom=1.;self.timeline_offset=0.;}},
   course::Locate::TrackSlot(id)=>{if self.project.scene.slot(&id).is_some(){self.locate_course_control(course::Locate::Slot(id.clone()));self.timeline_view.reveal_course_channel(None,&id);self.only_selected=true;self.timeline_collapsed=false;self.graph=false;self.timeline_zoom=1.;self.timeline_offset=0.;}},
   course::Locate::Tree(tree)=>{self.tree=tree;},
   course::Locate::Timeline=>{self.timeline_collapsed=false;},
   course::Locate::Header|course::Locate::Canvas=>{}
  }
 }
 fn resume_practice(&mut self){
  if let Some(p)=self.reference_return.take(){
   self.replace(p.project,p.path,p.stamp);self.revision=p.revision;self.saved_revision=p.saved_revision;self.next_revision=p.next_revision;self.undo=p.undo;self.redo=p.redo;self.camera=p.camera;self.mode=p.mode;self.skin=p.skin;self.anim=p.animation;self.selection=p.selection;self.time=p.time;self.tool=p.tool;self.tree=p.tree;self.timeline_zoom=p.zoom;self.timeline_offset=p.offset;self.mix_open=p.mix_open;self.mix_id=p.mix_id;self.course_export_epoch=p.export_epoch;self.mesh_camera=p.mesh_camera;self.mesh_op=p.mesh_op;self.graph=p.graph;self.timeline_view=p.sheet;self.only_selected=p.only_selected;self.onion=p.onion;self.timeline_collapsed=p.timeline_collapsed;self.course_export_kinds=p.export_kinds;self.course_refresh_epoch=p.refresh_epoch;self.course_outline_epoch=p.outline_epoch;self.reconcile();self.key=p.key;self.advanced_key=p.advanced_key;self.selected_keys=p.selected_keys;
   if let Some(mut c)=self.learn.take(){c.reference_returned(self);self.learn=Some(c);}
  }
 }
 fn open_artist_gallery(&mut self){
  self.playing=false;
  self.artist_samples=ply::artist_samples::directory().and_then(|dir|ply::artist_samples::list(&dir).ok()).unwrap_or_default();
  self.dialog=Some(Dialog::Artists);
 }
 fn install_artist_pack(&mut self,ctx:&Context){
  self.worker(ctx,"Install artist pack",||{
   let Some(src)=super::ask::folder("")else{return Reply::ArtistPackCancelled};
   Reply::ArtistPack(ply::artist_samples::directory().ok_or("No writable user data directory.".into()).and_then(|dst|ply::artist_samples::install_pack(&src,&dst)))
  });
 }
 fn do_pending(&mut self,ctx:&Context,a:Pending){match a{
  Pending::New=>{self.replace(Project::empty("Untitled",Canvas::default()),None,None);if let Some(mut c)=self.learn.take(){c.project_changed(self);self.learn=Some(c);}},
  Pending::Demo=>match course::Exercise::Klea.project(){Ok(p)=>{self.replace(p,None,None);if let Some(mut c)=self.learn.take(){c.project_changed(self);self.learn=Some(c);}},Err(e)=>self.say(e,true)},
  Pending::ArtistSample(path)=>self.worker(ctx,"Open project",move||Reply::ArtistOpen(document::load(&path).map(|(p,_)|p))),
  Pending::CourseExercise(exercise)=>self.worker(ctx,"Open project",move||Reply::CourseOpen(exercise.project(),false)),
  Pending::CourseReference(exercise)=>self.worker(ctx,"Open reference copy",move||Reply::CourseOpen(exercise.project(),true)),
  Pending::ResumePractice=>self.resume_practice(),
  Pending::ResumeThen(next)=>{self.resume_practice();self.perform_pending(ctx,*next);},
  Pending::Open=>self.worker(ctx,"Open project",||{
    let Some(path)=super::ask::file("Ply / Smock",&["ply","json"])else{return Reply::Cancelled};
    Reply::Open(open_source(&path))
  }),
  Pending::OpenAt(path)=>self.worker(ctx,"Open project",move||Reply::Open(open_source(&path))),
  Pending::Quit=>{self.sync_preferences(true);self.files.leave();self.quit=true;ctx.send_viewport_cmd(egui::ViewportCommand::Close);}
 }}
 fn replace(&mut self,p:Project,path:Option<PathBuf>,stamp:Option<FileStamp>){
  self.home=false;self.hover=None;self.timeline_view.reset_document();self.fitting.clear();self.fit_off=false;self.project=p;self.path=path;self.stamp=stamp;self.revision=0;self.saved_revision=0;self.next_revision=1;self.undo.clear();self.redo.clear();self.gesture=None;self.camera.fit=true;self.textures.clear();self.alpha_masks.clear();self.preview_desired.clear();self.preview_lru.clear();self.preview_failed.clear();self.mode=Mode::Setup;self.mesh_preview=None;self.mesh_outline.clear();self.mesh_camera=None;self.tool=Tool::Select;self.time=0.;self.playing=false;self.skin=mixing::active_skin(&self.project.scene).map(str::to_owned);self.mix_open=false;self.mix_id=None;self.mix_plan=None;self.anim=self.project.scene.animations.first().map(|a|a.id.clone());self.selection=self.project.scene.bones.first().map(|b|Selection::Bone(b.id.clone())).unwrap_or(Selection::None);self.reconcile();self.say("",false);self.course_doc_epoch=self.course_doc_epoch.wrapping_add(1);
 }
 fn worker(&mut self,ctx:&Context,label:&'static str,f:impl FnOnce()->Reply+Send+'static){
  if self.worker.is_some(){return}self.finish_gesture();self.playing=false;let (tx,rx)=mpsc::channel();let c=ctx.clone();
  match std::thread::Builder::new().name("ply-file-operation".into()).spawn(move||{let _=tx.send(f());c.request_repaint();}){
    Ok(_)=>self.worker=Some(Worker{rx,label}),Err(e)=>self.say(e.to_string(),true)
  }
 }
 fn poll(&mut self,ctx:&Context){
  let res=match self.worker.as_ref().map(|w|w.rx.try_recv()){Some(Ok(v))=>Some(v),Some(Err(mpsc::TryRecvError::Disconnected))=>{self.worker=None;self.say("File operation ended unexpectedly.",true);None},_=>None};
  if let Some(r)=res{self.worker=None;match r{
   Reply::Cancelled=>{self.after_save=None},
   Reply::Open(Ok((p,path,stamp)))=>{let file=path.clone();self.replace(p,path,stamp);self.opened(file.as_deref());if let Some(mut c)=self.learn.take(){c.project_changed(self);self.learn=Some(c);}},
   Reply::ArtistOpen(Ok(p))=>{self.replace(p,None,None);self.mode=Mode::Animate;self.pose_dirty=true;if let Some(mut c)=self.learn.take(){c.project_changed(self);self.learn=Some(c);}},
   Reply::ArtistPack(Ok(report))=>{self.open_artist_gallery();let summary=format!("{}: {} · {}: {}",tr("Installed"),report.installed,tr("Skipped"),report.skipped);if report.failures.is_empty(){self.say(summary,false)}else{self.say(format!("{summary}. {}{}",report.failures.iter().take(3).cloned().collect::<Vec<_>>().join("; "),if report.failures.len()>3{format!(" (+{})",report.failures.len()-3)}else{String::new()}),true)}},
   Reply::ArtistPackCancelled=>{self.open_artist_gallery();},
   Reply::ArtistPack(Err(e))=>{self.open_artist_gallery();self.say(e,true)},
   Reply::ArtistOpen(Err(e))=>{self.say(e,true)},
   Reply::CourseOpen(Ok(p),reference)=>{if reference{self.park_practice();}self.replace(p,None,None);if !reference{self.graph=false;self.timeline_zoom=1.;self.timeline_offset=0.;self.only_selected=false;self.onion=false;self.timeline_collapsed=false;}if let Some(mut c)=self.learn.take(){if reference{c.reference_opened();}else{if c.moving()&&!self.project.scene.animations.is_empty(){self.set_mode(Mode::Animate);}c.start_live(self,true);}self.learn=Some(c);}},
   Reply::CourseArt(Ok(p))=>{if self.edit(true,|old|{*old=p;Ok(())}){self.camera.fit=true;self.tree=Tree::Bones;self.say(tr("Practice artwork imported"),false);}},
   Reply::Save(Ok((path,stamp,rev)))=>{self.saved_as(&path);self.path=Some(path);self.stamp=Some(stamp);self.saved_revision=rev;self.say(tr("Project saved"),false);if let Some(p)=self.after_save.take(){self.do_pending(ctx,p)}},
   Reply::Import(Ok((name,t,bone_or_slot,alt)))=>{
    if alt{let Some(slot)=bone_or_slot else{return};let mut result=None;if self.edit(true,|p|{result=Some(p.add_alternate(&slot,name,t)?);Ok(())}){if let Some(a)=result{self.set_selection(Selection::Attachment(a));}}}
    else{let bone=bone_or_slot.or_else(||self.project.scene.bones.first().map(|b|b.id.clone()));if let Some(bone)=bone{let (w,h)=(t.width as f32,t.height as f32);let m=self.rig.by_id.get(&bone).map(|&i|self.pose.world[i]).unwrap_or(glam::Affine2::IDENTITY);
       let center=if m.translation.length()<0.001{GVec::new(self.project.scene.canvas.width as f32*0.5,self.project.scene.canvas.height as f32*0.5)}else{m.translation};
       let tr=Transform::from_affine(m.inverse()*glam::Affine2::from_translation(center-GVec::new(w*0.5,h*0.5))).unwrap_or(Transform::at(-w*0.5,-h*0.5,0.));let mut result=None;if self.edit(true,|p|{result=Some(p.add_image(name,&bone,t,tr,true)?);Ok(())}) {if let Some((s,_))=result{self.set_selection(Selection::Slot(s));self.tree=Tree::Slots;}}}}
   },
   Reply::Export(kind,Ok(s))=>{if let Some(epoch)=self.course_export_kinds.get_mut(kind as usize){*epoch=epoch.wrapping_add(1);}if kind==0{self.course_export_epoch=self.course_export_epoch.wrapping_add(1);}self.say(s,false)},
   Reply::MeshAuto(Ok((id,m,fallback)))=>{self.request_mesh(id,Some(m));if fallback{if matches!(self.dialog,Some(Dialog::MeshReplace)){self.pending_mesh_fallback=true;}else{self.say(tr("Auto-fit used a regular grid to avoid poor triangles."),false);}}},
   Reply::Refresh(Ok((p,r,_)))=>{if r.quiet(){self.course_refresh_epoch=self.course_refresh_epoch.wrapping_add(1);self.project.links=p.links;self.say(tr("This is the newest drawing already."),false);}else{self.edit(true,|old|{*old=p;Ok(())});self.drawing_came(&r);}},
   Reply::Images(Ok(list))=>self.place_images(list),
   Reply::Godot(Ok((home,sent)))=>self.in_game(home,sent),
   Reply::Open(Err(e))|Reply::CourseOpen(Err(e),_)|Reply::CourseArt(Err(e))|Reply::Import(Err(e))|Reply::Images(Err(e))|Reply::Godot(Err(e))|Reply::MeshAuto(Err(e))|Reply::Export(_,Err(e))|Reply::Refresh(Err(e))|Reply::Save(Err(e))=>{self.after_save=None;self.say(e,true)}
  }}
 }
 pub fn save(&mut self,ctx:&Context,as_new:bool){
  self.finish_gesture();let p=self.project.clone();let path=self.path.clone();let stamp=self.stamp;let rev=self.revision;
  self.worker(ctx,"Save project",move||{
   let file=if !as_new{path.clone()}else{None};let file=match file{Some(f)=>f,None=>{let Some(f)=super::ask::save(&format!("{}.ply",safe_name(&p.name)),"Ply project",&["ply"])else{return Reply::Cancelled};if f.extension().is_none(){f.with_extension("ply")}else{f}}};
   let expected=if path.as_ref()==Some(&file){stamp}else{None};let out=document::save(&file,&p,expected).map(|s|(file,s,rev));Reply::Save(out)
  })
 }
 pub fn save_to_path(&mut self,ctx:&Context,mut file:PathBuf){
  if file.extension().is_none(){file=file.with_extension("ply")}let p=self.project.clone();let rev=self.revision;
  let expected=if self.path.as_ref()==Some(&file){self.stamp}else{None};
  self.worker(ctx,"Save project",move||Reply::Save(document::save(&file,&p,expected).map(|s|(file,s,rev))));
 }
 pub fn export_to_path(&mut self,ctx:&Context,dest:PathBuf,kind:u8){
  let p=self.project.clone();let anim=if self.mix_open{self.mix_id.clone()}else{self.anim.clone()};let fps=self.fps;let skin=self.skin.clone();
  if kind==2&&anim.is_none(){self.say(tr("Choose an animation first"),true);return}
  self.worker(ctx,"Export",move||Reply::Export(kind,match kind{0=>document::export_runtime(&dest,&p).map(|p|format!("Exported {}",p.display())),1=>document::export_atlas(&dest,&p).map(|_|format!("Exported {}",dest.display())),_=>document::export_sequence(&dest,&p,anim.as_deref().unwrap(),fps,skin.as_deref()).map(|n|format!("Exported {n} frames to {}",dest.display()))}));
 }
 pub fn import_image(&mut self,ctx:&Context,alt:bool){
  let selected=if alt{self.selected_slot()}else{self.selected_bone()};
  if alt&&selected.is_none(){self.say(tr("Select a slot first"),true);return}
  self.worker(ctx,"Import image",move||{
   let Some(path)=super::ask::file("Images",&["png","jpg","jpeg"])else{return Reply::Cancelled};
   let name=path.file_stem().and_then(|s|s.to_str()).unwrap_or("Image").to_owned();
   Reply::Import(Texture::from_file(&path).map(|t|(name,t,selected,alt)))
  });
 }
 pub fn export(&mut self,ctx:&Context,kind:u8){
  let p=self.project.clone();let anim=if self.mix_open{self.mix_id.clone()}else{self.anim.clone()};let fps=self.fps;let skin=self.skin.clone();
  if kind==2&&anim.is_none(){self.say(tr("Choose an animation first"),true);return}
  self.worker(ctx,"Export",move||{
   let Some(folder)=super::ask::folder("")else{return Reply::Cancelled};
   let suffix=match kind{0=>"runtime",1=>"atlas",_=>"sequence"};let base=format!("{}-{suffix}",safe_name(&p.name));let mut dest=folder.join(&base);for i in 2..1000{if !dest.exists(){break}dest=folder.join(format!("{base}-{i}"))}
   let result=match kind{0=>document::export_runtime(&dest,&p).map(|p|format!("Exported {}",p.display())),1=>document::export_atlas(&dest,&p).map(|_|format!("Exported {}",dest.display())),_=>document::export_sequence(&dest,&p,anim.as_deref().unwrap(),fps,skin.as_deref()).map(|n|format!("Exported {n} frames to {}",dest.display()))};Reply::Export(kind,result)
  });
 }
 pub fn refresh_link(&mut self,ctx:&Context,i:usize){
  let mut p=self.project.clone();self.worker(ctx,"Refresh Smock link",move||Reply::Refresh(document::refresh_smock(&mut p,i).map(|r|(p,r,i))))
 }
 pub fn relink_smock(&mut self,ctx:&Context,i:usize){
   let mut p=self.project.clone();self.worker(ctx,"Relink Smock source",move||{
    let Some(path)=super::ask::file("Smock manifest",&["json"])else{return Reply::Cancelled};
    Reply::Refresh(document::relink_smock(&mut p,i,&path).map(|r|(p,r,i)))
   })
 }
 pub fn unlink_smock(&mut self,i:usize){
  self.edit(true,|p|{if i>=p.links.len(){return Err("Unknown Smock link.".into())}p.links.remove(i);Ok(())});
 }
 pub fn open_smock(&mut self,i:usize){
  let Some(src)=self.project.links.get(i).and_then(|l|l.source_project.clone())else{self.say(tr("No Smock source linked"),true);return};
  if !src.is_file(){self.say(format!("{}: {}",tr("Smock source missing"),src.display()),true);return}
  if let Some(p)=home::find_smock(){match std::process::Command::new(p).arg(&src).spawn(){Ok(mut child)=>{let _=std::thread::spawn(move||{let _=child.wait();});self.say(tr("Opened in Smock"),false)},Err(e)=>self.say(format!("{e} · {}",src.display()),true)}}else{self.say(format!("{}: {}",tr("Smock not found"),src.display()),true)}
 }
 pub fn delete(&mut self){
  if self.mix_open{return}
  if self.mode==Mode::Setup&&(!self.selected_keys.is_empty()||self.key.is_some()||self.advanced_key.is_some()){self.say(tr("Switch to Animate to edit keys"),true);return}
  if self.mesh_active(){if self.mesh_op==MeshOp::Outline{self.mesh_outline.pop();}else{self.delete_mesh_vertex();}return}
  let selected=self.selection.clone();
  if self.mode==Mode::Animate{if !self.selected_keys.is_empty(){let keys=std::mem::take(&mut self.selected_keys);self.timeline_primary(None);if let Some(id)=self.anim.clone(){self.edit(false,|p|p.scene.animation_mut(&id).ok_or("No animation")?.remove_keys(&keys));return}}if let Some(k)=self.advanced_key.take(){if let Some(id)=self.anim.clone(){self.edit(false,|p|p.scene.animation_mut(&id).ok_or("No animation")?.remove_advanced_key(k));return}}if let Some(k)=self.key.take(){if let Some(id)=self.anim.clone(){self.edit(false,|p|{let a=p.scene.animation_mut(&id).ok_or("No animation")?;let t=a.tracks.get_mut(k.track).ok_or("No track")?;if k.key<t.keys.len(){t.keys.remove(k.key);}Ok(())});return}}}
  if self.mode==Mode::Animate&&!matches!(selected,Selection::Event(_)){self.say(tr("Switch to Setup to edit the rig"),true);return}
  match selected{
   Selection::Bone(id)=>{if self.edit(true,|p|p.delete_bone(&id)){self.selection=Selection::None}}
   Selection::Slot(id)=>{if self.edit(true,|p|p.delete_slot(&id)){self.selection=Selection::None}}
   Selection::Ik(id)=>{self.edit(true,|p|{if let Some(r)=&mut p.scene.imported_rig{r.ik.retain(|c|c.id!=id);}p.scene.constraints.retain(|c|c.id!=id);p.scene.live_ik.retain(|c|c.id!=id);p.scene.transform_constraints.retain(|c|c.id!=id);p.scene.path_constraints.retain(|c|c.id!=id);p.scene.clipping.retain(|c|c.id!=id);Ok(())});self.selection=Selection::None;}
   Selection::Skin(id)=>{self.edit(true,|p|{p.scene.skins.retain(|s|s.id!=id);p.scene.skin_sets.retain(|s|s.id!=id);for s in &mut p.scene.skin_sets{s.skins.retain(|x|x!=&id);}if p.scene.default_skin.as_deref()==Some(&id){p.scene.default_skin=None;}if p.scene.default_skin_set.as_deref()==Some(&id){p.scene.default_skin_set=None;}Ok(())});self.skin=mixing::active_skin(&self.project.scene).map(str::to_owned);self.reconcile();}
   Selection::Event(i)=>{if let Some(aid)=self.anim.clone(){self.edit(false,|p|{let a=p.scene.animation_mut(&aid).ok_or("No animation")?;if i<a.events.len(){a.events.remove(i);}Ok(())});self.selection=Selection::None}}
   _=>{}
  }
 }
 fn toggle_learn(&mut self){
  if self.busy()||self.dialog.is_some()||self.canvas_drag.is_some()||self.timeline_drag.is_some(){return}
  if self.learn_open{self.learn_open=false;}
  else{self.finish_gesture();self.learn.get_or_insert_with(course::Course::new);self.learn_open=true;}
 }
 fn keys(&mut self,ctx:&Context){
  let text_edit=ctx.memory(|m|m.focused()).and_then(|id|egui::TextEdit::load_state(ctx,id)).is_some();
  // The event carries modifier state at the instant of key-down. Reading
  // modifiers from the end of the input frame drops fast Ctrl+Z chords.
  // A popup from the preceding frame always owns Escape before the workspace.
  if self.dialog.is_some()||text_edit||self.busy()||self.popup_was_open||egui::Popup::is_any_open(ctx){return}
  let chord=|wanted:egui::Key,command:bool,shift:bool|ctx.input(|input|input.events.iter().any(|e|matches!(e,egui::Event::Key{key,pressed:true,repeat:false,modifiers,..}if *key==wanted&&(modifiers.command||modifiers.ctrl)==command&&modifiers.shift==shift&&!modifiers.alt)));
  let key=|k|chord(k,false,false);
  if chord(egui::Key::Comma,true,false){self.playing=false;self.dialog=Some(Dialog::Settings);return}
  if chord(egui::Key::Z,true,true)||chord(egui::Key::Y,true,false){self.redo()}
  else if chord(egui::Key::Z,true,false){self.undo()}
  if chord(egui::Key::S,true,true){self.save(ctx,true)}else if chord(egui::Key::S,true,false){self.save(ctx,false)}
  if chord(egui::Key::O,true,true){self.say("",false);self.open_artist_gallery();return}
  if chord(egui::Key::O,true,false){self.perform_pending(ctx,Pending::Open)}
  if chord(egui::Key::N,true,false){self.perform_pending(ctx,Pending::New)}
  if self.home{if key(egui::Key::Escape)&&!self.project.scene.attachments.is_empty(){self.home=false;}if key(egui::Key::F2){self.home=false;self.toggle_learn();}return}
  if chord(egui::Key::E,true,false){self.to_godot(ctx,false);return}
  let (copy,cut,paste)=ctx.input(|i|i.events.iter().fold((false,false,false),|a,e|(a.0||matches!(e,egui::Event::Copy),a.1||matches!(e,egui::Event::Cut),a.2||matches!(e,egui::Event::Paste(_)))));
  if self.mode==Mode::Animate{
   if copy{self.copy_keys(ctx)}
   if cut&&!self.selected_keys.is_empty(){self.copy_keys(ctx);self.delete();}
   if paste{self.paste_keys(ply::clips::Flip::No)}
   if chord(egui::Key::V,true,true){self.paste_keys(ply::clips::Flip::Swap);}
   if chord(egui::Key::A,true,false){self.choose_all_keys()}
  }
  if key(egui::Key::Tab){self.set_mode(if self.mode==Mode::Setup{Mode::Animate}else{Mode::Setup});}
  if self.mode==Mode::Animate&&(self.anim.is_some()||self.mix_open){
   let frame=1./self.fps.max(1)as f32;let to=if key(egui::Key::Home){Some(0.)}else if key(egui::Key::End){Some(self.duration())}else if key(egui::Key::ArrowLeft){Some(((self.time/frame-0.01).ceil()-1.)*frame)}else if key(egui::Key::ArrowRight){Some(((self.time/frame+0.01).floor()+1.)*frame)}else{None};
   if let Some(t)=to{self.playing=false;self.set_time(t);}
  }
  if key(egui::Key::Space)&&self.mode==Mode::Animate&&(if self.mix_open{self.selected_mix().is_some()}else{self.anim.is_some()}){self.playing=!self.playing;self.frame_time=Instant::now();}
  if key(egui::Key::F3){self.toggle_mixer();}
  for (k,t) in [(egui::Key::V,Tool::Select),(egui::Key::B,Tool::Bone),(egui::Key::G,Tool::Move),(egui::Key::R,Tool::Rotate),(egui::Key::A,Tool::Attachment),(egui::Key::M,Tool::Mesh),(egui::Key::H,Tool::Pan)]{if key(k)&&(!self.mix_open||matches!(t,Tool::Select|Tool::Pan)){self.set_tool(t)}}
  if self.mesh_active(){for(k,op)in [(egui::Key::Num1,MeshOp::Move),(egui::Key::Num2,MeshOp::Insert),(egui::Key::Num3,MeshOp::Remove),(egui::Key::O,MeshOp::Outline),(egui::Key::W,MeshOp::Weights)]{if key(k){self.set_mesh_op(op)}}if key(egui::Key::Enter)&&self.mesh_op==MeshOp::Outline{self.finish_outline();}}
  if key(egui::Key::Escape){if self.mix_open{self.toggle_mixer();}else if self.mesh_active()&&self.mesh_op==MeshOp::Outline{self.mesh_outline.clear();self.mesh_op=MeshOp::Move;}else if self.tool==Tool::Mesh&&self.mode==Mode::Setup{self.set_tool(Tool::Select);}else{self.clear_timeline_selection();}}
  if key(egui::Key::F){self.camera.fit=true}
  if key(egui::Key::K){self.key_pose()}
  if key(egui::Key::Delete){self.delete()}
  if key(egui::Key::F1){self.dialog=Some(Dialog::Help)}
  if key(egui::Key::F2){self.toggle_learn();}
  if key(egui::Key::F11){let full=ctx.input(|i|i.viewport().fullscreen.unwrap_or(false));ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(!full));}
 }
 fn tick(&mut self,ctx:&Context){
  if self.playing&&self.mode==Mode::Animate{
   let dt=self.frame_time.elapsed().as_secs_f32()*self.rate;self.frame_time=Instant::now();let prev=self.time;self.swing_dt+=dt;self.swing_clock+=dt;self.shake=0.;
   if self.mix_open{if let Some(m)=self.selected_mix(){let d=m.duration;let looping=m.looping;let mut next=prev+dt;let finished=!looping&&next>d;if next>=d{if looping{next=next.rem_euclid(d)}else{next=d;}}
    let event=self.mix_plan.as_ref().and_then(|p|if looping&&prev+dt>=d{
      p.last_event(&self.project.scene,m,-0.001,next,false).or_else(||p.last_event(&self.project.scene,m,if dt>=d{-0.001}else{prev},d,false))
     }else{p.last_event(&self.project.scene,m,prev,next,false)}).map(|(i,e)|format!("{} {} · {} · {}",tr("Layer"),i+1,e.name,e.value));
    if finished{self.playing=false}self.time=next;self.pose_dirty=true;if let Some(event)=event{self.say(event,false)}
   }else{self.playing=false;}}
   else if let Some(a)=self.current_animation(){let duration=a.duration;let looping=a.looping;
    let range=self.timeline_view.playback_range(&a.id,duration).filter(|_|looping);let (start,end)=range.unwrap_or((0.,duration));
    let entering=range.is_some()&&(prev<start||prev>=end);let prev=if entering{start}else{prev};let mut next=prev+dt;
    if next>=end{if looping{next=start+(next-start).rem_euclid(end-start)}else{next=end;self.playing=false;}}
    let event=self.current_animation().and_then(|a|{let last=if looping&&prev+dt>=end{
      crossed_events(a,if range.is_none(){-0.001}else{start-0.001},next,false).last().copied().filter(|ev|ev.time>=start).or_else(||crossed_events(a,if dt>=end-start{start-0.001}else{prev},end,false).into_iter().rev().find(|ev|ev.time>=start))
     }else if entering{crossed_events(a,start-0.001,next,false).into_iter().rev().find(|ev|ev.time>=start)}else{crossed_events(a,prev,next,false).last().copied()};last.map(|e|format!("{} · {}",e.name,e.value))});self.time=next;self.pose_dirty=true;if let Some(e)=event{self.say(e,false)}
   }else{self.playing=false}ctx.request_repaint_after(Duration::from_millis(16));
  }else{
   if self.shake>0.{let dt=self.frame_time.elapsed().as_secs_f32().min(0.05);self.shake-=dt;self.swing_dt+=dt;self.swing_clock+=dt;self.pose_dirty=true;ctx.request_repaint_after(Duration::from_millis(16));}
   self.frame_time=Instant::now();
  }
  self.ensure_pose();
 }
 pub(super) fn preview_status(&self)->Option<&'static str>{
  let names=self.draw.items.iter().filter(|d|d.visible&&d.color[3]>0.).map(|d|self.project.scene.attachments[d.attachment].texture.as_str());
  let selected=if self.tool==Tool::Mesh{self.selected_attachment().and_then(|id|self.project.scene.attachment(&id)).map(|a|a.texture.as_str())}else{None};
  let mut missing=false;for n in names.chain(selected){if !self.textures.contains_key(n){if self.preview_failed.contains_key(n){return Some(tr("Artwork preview unavailable"))}missing=true;}}
  missing.then(||tr("Loading artwork…"))
 }
 fn prepare_textures(&mut self,ctx:&Context){
  if std::mem::take(&mut self.texture_dirty){
   let mut names:Vec<_>=self.draw.items.iter().filter(|d|d.visible||self.onion).map(|d|self.project.scene.attachments[d.attachment].texture.clone()).collect();
   if self.tool==Tool::Mesh{if let Some(a)=self.selected_attachment().and_then(|id|self.project.scene.attachment(&id)){names.push(a.texture.clone());}}
   if self.onion&&self.mode==Mode::Animate{if let Some(a)=self.current_animation(){let dt=1./self.fps.max(1)as f32;
    for tr in &a.attachment_tracks{for time in [(self.time-dt).max(0.),(self.time+dt).min(a.duration)]{if let Some(Some(id))=sample_discrete(&tr.keys,time){if let Some(attachment)=self.project.scene.attachment(id){names.push(attachment.texture.clone())}}}}
   }}
   names.sort();names.dedup();
   let max=ctx.input(|i|i.max_texture_side).clamp(1,8192)as u32;
   let required:Vec<_>=names.into_iter().filter_map(|n|self.project.textures.get(&n).map(|t|(n,preview_dimensions(t.width,t.height,1.,max)))).collect();
   let total=required.iter().map(|(_,s)|s[0]as u64*s[1]as u64).sum::<u64>();
   let scale=(PREVIEW_PIXELS as f64/total.max(1)as f64).sqrt().min(1.);
   self.preview_desired=required.into_iter().map(|(n,s)|(n,preview_dimensions(s[0],s[1],scale,max))).collect();
   // Prewarm swaps only in leftover space: an animation with thousands of
   // alternate sprites must not downsample the artwork that is visible now.
   let mut used=self.preview_desired.values().map(|s|s[0]as u64*s[1]as u64).sum::<u64>();
   if self.mode==Mode::Animate&&used<PREVIEW_PIXELS{
    let selected=self.selected_mix().filter(|_|self.mix_open);let mut warm=std::collections::BTreeSet::new();
    for a in self.project.scene.animations.iter().filter(|a|if let Some(m)=selected{m.layers.iter().any(|l|l.references(&a.id))}else{self.anim.as_ref()==Some(&a.id)}){
     for tr in &a.attachment_tracks{for key in &tr.keys{if let Some(att)=key.value.as_deref().and_then(|id|self.project.scene.attachment(id)){warm.insert(att.texture.as_str());}}}
    }
    for n in warm{if self.preview_desired.contains_key(n){continue}if let Some(t)=self.project.textures.get(n){let size=preview_dimensions(t.width,t.height,1.,max);let pixels=size[0]as u64*size[1]as u64;if used+pixels<=PREVIEW_PIXELS{used+=pixels;self.preview_desired.insert(n.to_owned(),size);}}}
   }
   self.preview_failed.retain(|n,(b,size)|self.preview_desired.get(n)==Some(size)&&self.project.textures.get(n).is_some_and(|t|Arc::ptr_eq(&t.png,b)));
   self.textures.retain(|n,(b,h)|self.project.textures.get(n).is_some_and(|t|Arc::ptr_eq(&t.png,b))&&self.preview_desired.get(n).is_none_or(|size|h.resolution()==[size[0]as usize,size[1]as usize]));
   self.preview_lru.retain(|n|self.textures.contains_key(n)&&!self.preview_desired.contains_key(n));
   self.preview_lru.extend(self.preview_desired.keys().filter(|n|self.textures.contains_key(*n)).cloned());
  }
  let ready=self.preview_job.as_ref().map(|j|j.rx.try_recv());
  if let Some(result)=ready{match result{
   Ok(result)=>{let job=self.preview_job.take().unwrap();
    if self.preview_desired.get(&job.name)==Some(&job.size)&&self.project.textures.get(&job.name).is_some_and(|t|Arc::ptr_eq(&t.png,&job.bytes)){
     match result{Ok((img,mask))=>{
      let pixels=job.size[0]as u64*job.size[1]as u64;
      let mut current=self.textures.values().map(|(_,h)|{let s=h.resolution();s[0]as u64*s[1]as u64}).sum::<u64>();
      while current+pixels>PREVIEW_PIXELS{
       let Some(i)=self.preview_lru.iter().position(|n|!self.preview_desired.contains_key(n))else{break};let n=self.preview_lru.remove(i).unwrap();
       if let Some((_,h))=self.textures.remove(&n){let s=h.resolution();current-=s[0]as u64*s[1]as u64;}self.alpha_masks.remove(&n);
      }
      // Avoid unbounded allocation even at an extremely small preview scale.
      if current+pixels<=PREVIEW_PIXELS{
       let h=ctx.load_texture(&job.name,egui::ColorImage::from_rgba_unmultiplied([img.width()as usize,img.height()as usize],img.as_raw()),egui::TextureOptions::LINEAR);
       self.alpha_masks.insert(job.name.clone(),mask);self.textures.insert(job.name.clone(),(job.bytes,h));self.preview_lru.push_back(job.name);
      }else{self.preview_failed.insert(job.name,(job.bytes,job.size));self.say(tr("Preview texture budget reached"),true);}
     },Err(err)=>{self.preview_failed.insert(job.name,(job.bytes,job.size));self.say(err,true)}}
    }
   },Err(mpsc::TryRecvError::Disconnected)=>{if let Some(job)=self.preview_job.take(){if self.preview_desired.get(&job.name)==Some(&job.size)&&self.project.textures.get(&job.name).is_some_and(|t|Arc::ptr_eq(&t.png,&job.bytes)){self.preview_failed.insert(job.name,(job.bytes,job.size));self.say(tr("Preview decode failed"),true);}}},Err(mpsc::TryRecvError::Empty)=>{}
  }}
  self.alpha_masks.retain(|n,_|self.textures.contains_key(n));
  if self.preview_job.is_none(){
   let visible:HashSet<_>=self.draw.items.iter().filter(|d|d.visible&&d.color[3]>0.).map(|d|self.project.scene.attachments[d.attachment].texture.as_str()).collect();
   let next=self.preview_desired.iter().filter(|(n,_)|!self.textures.contains_key(*n)&&!self.preview_failed.contains_key(*n)).min_by_key(|(n,_)|!visible.contains(n.as_str())).map(|(n,s)|(n.clone(),*s));
   if let Some((name,size))=next{if let Some(t)=self.project.textures.get(&name).cloned(){
    let bytes=t.png.clone();let (tx,rx)=mpsc::sync_channel(1);let c=ctx.clone();
    match std::thread::Builder::new().name("ply-preview-decode".into()).spawn(move||{
     let result=t.decode().map(|img|{let img=if [img.width(),img.height()]==size{img}else{image::imageops::resize(&img,size[0],size[1],image::imageops::FilterType::Triangle)};let mask=mesh_edit::AlphaMask::from_image(&img);(img,mask)});
     let _=tx.send(result);c.request_repaint();
    }){Ok(_)=>self.preview_job=Some(PreviewJob{name,bytes,size,rx}),Err(err)=>{self.preview_failed.insert(name,(bytes,size));self.say(err.to_string(),true);}}
   }}
  }
 }
 fn header(&mut self,ui:&mut Ui,ctx:&Context){
  let t=theme();ui.horizontal(|ui|{
   let menu=icon(ui,icons::MENU,false,34.,tr("File menu"),"");
   popup(&menu,310.,|ui|{
    if menu_row(ui,tr("Start page"),"",Some(icons::HOME)).clicked(){ui.close();self.home=true;self.playing=false;}
    for (label,key,ico,action) in [(tr("New project"),"Ctrl+N",icons::NEW,Pending::New),(tr("Open project or Smock manifest"),"Ctrl+O",icons::FOLDER,Pending::Open)]{
      if menu_row(ui,label,key,Some(ico)).clicked(){ui.close();self.perform_pending(ctx,action);}
    }
    if menu_row(ui,tr("Open sample"),"Ctrl+Shift+O",Some(icons::FIGURE)).clicked(){ui.close();self.say("",false);self.open_artist_gallery();}
    rule(ui);
    if menu_row(ui,tr("Save project"),"Ctrl+S",Some(icons::SAVE)).clicked(){ui.close();self.save(ctx,false)}
    if menu_row(ui,tr("Save As"),"Ctrl+Shift+S",Some(icons::COPY)).clicked(){ui.close();self.save(ctx,true)}
    if menu_row(ui,tr("Import image"),"",Some(icons::IMAGES)).clicked(){ui.close();self.import_images(ctx)}
    if menu_row(ui,tr("Edit mesh"),"M",Some(icons::MESH)).clicked(){ui.close();self.enter_mesh()}
    rule(ui);if menu_row(ui,tr("Send to Godot"),"Ctrl+E",Some(icons::GAME)).clicked(){ui.close();self.to_godot(ctx,false);}
    if self.project.godot.is_some()&&menu_row(ui,tr("Send to another game…"),"",Some(icons::GAME)).clicked(){ui.close();self.to_godot(ctx,true);}
    for (label,kind)in [(tr("Export runtime"),0),(tr("Export texture atlas"),1)]{if menu_row(ui,label,"",Some(icons::EXPORT)).clicked(){ui.close();self.export(ctx,kind)}}
    if menu_row(ui,tr("Save as GIF or sprite sheet"),"",Some(icons::FILM)).clicked(){ui.close();self.open_film();}
    rule(ui);if menu_row(ui,tr("File path…"),"",Some(icons::FOLDER)).clicked(){ui.close();self.draft_value.clear();self.path_action=0;self.say("",false);self.dialog=Some(Dialog::FilePath);}
    if menu_row(ui,tr("Animation mixer"),"F3",Some(icons::BLEND)).clicked(){ui.close();self.toggle_mixer();}
    if menu_row(ui,tr("Learn animation"),"F2",Some(icons::BOOK)).clicked(){ui.close();self.toggle_learn();}
    if menu_row(ui,tr("Keyboard shortcuts"),"F1",Some(icons::KEYBOARD)).clicked(){ui.close();self.dialog=Some(Dialog::Help)}
    rule(ui);if menu_row(ui,tr("Settings"),"Ctrl+,",Some(icons::SETTINGS)).clicked(){ui.close();self.playing=false;self.dialog=Some(Dialog::Settings);}
   });
   let title=if self.home{"Ply".to_owned()}else{format!("{}{}",self.project.name,if self.dirty(){" •"}else{""})};
   let max=(ui.available_width()*0.24).clamp(75.,260.);
   let(r,drag)=ui.allocate_exact_size(vec2(max,34.),egui::Sense::click_and_drag());
   if drag.drag_started(){ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);}
   if drag.double_clicked(){let max=ctx.input(|i|i.viewport().maximized.unwrap_or(false));ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!max));}
   let mut job=egui::text::LayoutJob::simple(title.clone(),bold(14.),t.text,(r.width()-8.).max(1.));job.wrap.max_rows=1;job.wrap.break_anywhere=true;job.break_on_newline=false;let galley=ui.painter().layout_job(job);ui.painter().with_clip_rect(r).galley(pos2(r.left()+4.,r.center().y-galley.size().y*0.5),galley,t.text);drag.on_hover_text(title);
   if !self.home{
   ui.add_enabled_ui(!self.undo.is_empty(),|ui|if icon(ui,icons::UNDO,false,32.,tr("Undo"),"Ctrl+Z").clicked(){self.undo()});
   ui.add_enabled_ui(!self.redo.is_empty(),|ui|if icon(ui,icons::REDO,false,32.,tr("Redo"),"Ctrl+Shift+Z").clicked(){self.redo()});
   if icon(ui,icons::SAVE,false,32.,tr("Save project"),"Ctrl+S").clicked(){self.save(ctx,false)}
   let left=ui.cursor().left();let bar=ui.max_rect();
   // The two rooms of the app, in the middle where nobody misses them.
   let w=if bar.width()>980.{232.}else{190.};let x=(bar.center().x-w*0.5).max(left+6.);
   let q=Rect::from_min_size(pos2(x,bar.center().y-16.),vec2(w,32.));
   if let Some(m)=self.rooms(ui,q){self.set_mode(m);}
   }
   ui.with_layout(Layout::right_to_left(Align::Center),|ui|{
    if icon(ui,icons::X,false,32.,tr("Close"),"").clicked(){self.perform_pending(ctx,Pending::Quit)}
    let max=ctx.input(|i|i.viewport().maximized.unwrap_or(false));if icon(ui,icons::MAXIMIZE,false,29.,tr("Maximize"),"").clicked(){ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!max));}
    if icon(ui,icons::MINUS,false,27.,tr("Minimize"),"").clicked(){ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));}
    if !self.home{
     ui.add_space(6.);
     if button_icon(ui,icons::GAME,if ui.available_width()>1000.||ctx.content_rect().width()>1120.{tr("Send to Godot")}else{"Godot"},true).on_hover_text(match &self.project.godot{Some(h)=>format!("{}\n{}",tr("Puts the newest version into your game"),h.game.display()),None=>tr("Puts the figure into your game, ready to drag into a level").to_owned()}).clicked(){self.to_godot(ctx,false);}
     if icon(ui,icons::BOOK,self.learn_open,32.,tr("Learn animation"),"F2").clicked(){self.toggle_learn();}
    }
   });
  });
 }
 fn rooms(&mut self,ui:&mut Ui,r:Rect)->Option<Mode>{
  use super::sheets::Family;let t=theme();ui.painter().rect_filled(r,10.,t.raised);let mut go=None;
  let on=if self.mode==Mode::Setup{0.}else{1.};let x=ui.ctx().animate_value_with_time(egui::Id::unique("rooms"),on,if ui.style().animation_time==0.{0.}else{0.16});
  let w=r.width()*0.5;ui.painter().rect_filled(Rect::from_min_size(pos2(r.left()+w*x,r.top()),vec2(w,r.height())).shrink(2.),8.,t.tile(Family::Bones).lerp_to_gamma(t.tile(Family::Time),x));
  for (i,(m,ico,name,key)) in [(Mode::Setup,icons::BONE,tr("Setup"),tr("Build the figure: pictures, bones, meshes")),(Mode::Animate,icons::KEYFRAME,tr("Animate"),tr("Make it move: poses on a timeline"))].into_iter().enumerate(){
   let q=Rect::from_min_size(pos2(r.left()+w*i as f32,r.top()),vec2(w,r.height()));let resp=ui.interact(q,egui::Id::unique(("room",i)),egui::Sense::click());
   let g=ui.painter().layout_no_wrap(name.into(),bold(13.),t.text);let c=if self.mode==m||resp.hovered(){t.text}else{t.dim};let left=q.center().x-(g.size().x+22.)*0.5;
   ico.live(ui.painter(),&resp,pos2(left+8.,q.center().y),17.,self.mode==m,c);ui.painter().galley_with_override_text_color(pos2(left+22.,q.center().y-g.size().y*0.5),g,c);
   resp.widget_info(||egui::WidgetInfo::selected(egui::Role::RadioButton,true,self.mode==m,name));
   if resp.on_hover_text(key).clicked(){go=Some(m);}
  }go
 }
 pub(super) fn open_film(&mut self){
  if self.project.scene.animations.is_empty(){self.say(tr("Make an animation first, then drag the parts."),true);return}
  if !self.mix_open&&self.anim.is_none(){self.anim=self.project.scene.animations.first().map(|a|a.id.clone());}
  self.playing=false;self.say("",false);self.dialog=Some(Dialog::Film);
 }
 fn film_form(&mut self,ui:&mut Ui,ctx:&Context)->bool{
  let t=theme();let mut f=self.film;let w=ui.available_width();
  let (r,_)=ui.allocate_exact_size(vec2(w,76.),egui::Sense::hover());
  for (i,(name,what,ico)) in [(tr("GIF"),tr("to show around"),icons::FILM),(tr("Sprite sheet"),tr("for a game"),icons::SPRITES),(tr("PNG frames"),tr("one by one"),icons::IMAGES)].into_iter().enumerate(){
   let q=Rect::from_min_size(pos2(r.left()+(w+8.)/3.*i as f32,r.top()),vec2((w+8.)/3.-8.,r.height()));let on=f.kind==i as u8;
   let resp=ui.interact(q,egui::Id::unique(("film-kind",i)),egui::Sense::click());let m=super::motion::hover(&resp,ui.style().animation_time==0.);
   ui.painter().rect_filled(q,10.,if on{t.tile(ico.family())}else{t.raised.lerp_to_gamma(t.hover,m.hover)});if on{ui.painter().rect_stroke(q,10.,egui::Stroke::new(1.5,ico.family().front(t.dark)),egui::StrokeKind::Inside);}
   ico.live(ui.painter(),&resp,pos2(q.center().x,q.top()+22.),24.,on,t.text);
   ui.painter().text(pos2(q.center().x,q.top()+46.),egui::Align2::CENTER_CENTER,name,bold(12.5),t.text);ui.painter().text(pos2(q.center().x,q.top()+62.),egui::Align2::CENTER_CENTER,what,font(11.),t.dim);
   resp.widget_info(||egui::WidgetInfo::selected(egui::Role::RadioButton,true,on,name));if resp.clicked(){f.kind=i as u8;}
  }
  ui.add_space(4.);
  let many=self.project.scene.animations.len()>1&&!self.mix_open;
  if f.kind==1&&many{settings_row(ui,tr("Animations"),|ui|{if let Some(v)=segment(ui,tr("This one"),tr("All of them"),f.all){f.all=v;}});}
  if f.kind<2{settings_row(ui,tr("Height"),|ui|{ui.add_sized([184.,26.],egui::DragValue::new(&mut f.height).range(16..=2048).speed(2.).suffix(" px"));});}
  settings_row(ui,tr("Frames a second"),|ui|{let v=[8,12,15,24,30,60].map(|n|(n,n.to_string()));combo(ui,"film-fps",&mut f.fps,&v,184.);});
  if f.kind==0{settings_row(ui,tr("Background"),|ui|{let v=[(0,tr("Clear").to_owned()),(1,tr("White").to_owned()),(2,tr("Dark").to_owned())];combo(ui,"film-ground",&mut f.ground,&v,184.);});}
  self.film=f;
  let clip=if self.mix_open{self.selected_mix().map(|m|(m.duration,m.looping))}else{self.current_animation().map(|a|(a.duration,a.looping))};
  let n=if f.kind==1&&many&&f.all{self.project.scene.animations.iter().map(|a|ply::film::count(a.duration,f.fps,a.looping)).sum()}else{clip.map_or(0,|(d,l)|ply::film::count(d,f.fps,l))};
  note(ui,&match f.kind{0=>format!("{n} {}",tr("frames. Lines look softer on a white or dark background; a clear one has hard edges.")),1=>format!("{n} {}",tr("frames. In Godot, drop the folder into your game and give frames.tres to an AnimatedSprite2D.")),_=>format!("{n} {}",tr("frames, each a PNG as large as the canvas."))});
  ui.add_space(4.);let mut go=false;ui.with_layout(Layout::right_to_left(Align::Center),|ui|{go=button(ui,if f.kind==0{tr("Save GIF")}else{tr("Choose a folder")},true).clicked();});
  if go{self.save_film(ctx);}go
 }
 fn save_film(&mut self,ctx:&Context){
  let p=self.project.clone();let f=self.film;let skin=self.skin.clone();
  let Some(one)=(if self.mix_open{self.mix_id.clone()}else{self.anim.clone()})else{self.say(tr("Choose an animation first"),true);return};
  let name=p.scene.animation(&one).map(|a|a.name.clone()).or_else(||p.scene.mixes.iter().find(|m|m.id==one).map(|m|m.name.clone())).unwrap_or_default();
  let (saved,frames)=(tr("Saved"),tr("frames"));let title=tr("Where should the pictures go?");
  self.worker(ctx,"Export",move||{
   let ground=match f.ground{1=>Some([255;3]),2=>Some([30;3]),_=>None};
   let all=f.kind==1&&f.all&&p.scene.animation(&one).is_some();
   let clips=if all{p.scene.animations.iter().map(|a|a.id.as_str()).collect()}else{vec![one.as_str()]};
   let shot=ply::film::Shot{clips,fps:f.fps,height:f.height,skin:skin.as_deref(),ground};
   let tell=|dest:&Path,m:ply::film::Made|format!("{saved} {} · {} {frames} · {}×{} px · {} KB",dest.file_name().and_then(|n|n.to_str()).unwrap_or(""),m.frames,m.width,m.height,m.bytes.div_ceil(1024));
   if f.kind==0{
    let Some(mut dest)=super::ask::save(&format!("{}-{}.gif",safe_name(&p.name),safe_name(&name)),"GIF",&["gif"])else{return Reply::Cancelled};
    if dest.extension().is_none_or(|e|!e.eq_ignore_ascii_case("gif")){dest.as_mut_os_string().push(".gif");}
    return Reply::Export(2,ply::film::save_gif(&dest,&p,&shot).map(|m|tell(&dest,m)))
   }
   let Some(folder)=super::ask::folder(title)else{return Reply::Cancelled};
   let base=format!("{}-{}",safe_name(&p.name),if f.kind==1{"sprites"}else{"frames"});let mut dest=folder.join(&base);for i in 2..1000{if !dest.exists(){break}dest=folder.join(format!("{base}-{i}"));}
   Reply::Export(2,if f.kind==1{ply::film::save_sheets(&dest,&p,&shot).map(|m|tell(&dest,m))}else{document::export_sequence(&dest,&p,&one,f.fps,skin.as_deref()).map(|n|format!("{saved} {} · {n} {frames}",dest.file_name().and_then(|n|n.to_str()).unwrap_or("")))})
  });
 }
 /// A ready skeleton over the artwork, to be pulled into place.
 pub(super) fn lay_skeleton(&mut self,kind:ply::templates::Template){
  self.set_mode(Mode::Setup);self.set_tool(Tool::Select);self.show_bones=true;let mut ids=vec![];let mut back=false;
  if self.edit(true,|p|{back=kind==ply::templates::Template::Animal&&p.looks_left()?;ids=p.add_template(kind,back,bone_word)?;Ok(())}){self.fit_off=false;self.fit_kind=Some((kind,back));self.fitting=ids;self.tree=Tree::Bones;self.set_selection(Selection::None);self.say(tr("Look at the joints, and drag any that are off."),false);}
 }
 pub(super) fn tie_pictures(&mut self){
  let mut n=(0,0);let done=self.edit(true,|p|{n=p.tie_pictures()?;Ok(())});
  if n.0==0{if !self.bad{self.say(tr("Every picture is tied to a bone already."),false);}self.fitting.clear();return}
  if done{self.fitting.clear();self.say(if n.0==1{tr("The picture is tied. Press Animate at the top and drag a limb to try it.").to_owned()}else{format!("{} {}",n.0,tr("pictures tied. Press Animate at the top and drag a limb to try it."))},false);}
 }
 /// What a figure without bones, or with bones that hold nothing yet, needs next.
 fn fit_bar(&mut self,ui:&mut Ui,canvas:Rect){
  let s=&self.project.scene;
  if self.mode!=Mode::Setup||self.fit_off||self.learn_open||self.mesh_active()||self.mix_open||s.attachments.is_empty()||canvas.width()<520.||canvas.height()<200.{return}
  self.fitting.retain(|i|self.project.scene.bones.iter().any(|b|b.id==*i));
  let bare=s.bones.len()<2;if !bare&&self.fitting.is_empty()&&!(s.bones.len()>2&&self.tool==Tool::Select&&self.project.loose_pictures()==s.slots.len()){return}
  let t=theme();let turn=!self.fitting.is_empty()&&self.fit_kind.is_some_and(|k|k.0==ply::templates::Template::Animal);
  let text=if bare{tr("Give it bones:")}else{tr("Drag any joint that is off, then")};
  let w=ui.painter().layout_no_wrap(text.into(),font(13.),t.text).size().x;
  let names:Vec<(&str,super::motion::Icon)>=if bare{vec![(tr("Person"),icons::FIGURE),(tr("Four legs"),icons::PET),(tr("Draw them"),icons::BONE)]}else{let mut v=vec![];if turn{v.push((tr("Turn around"),icons::FLIP));}v.push((tr("Tie the pictures"),icons::LINK));v};
  let wide:Vec<f32>=names.iter().map(|n|ui.painter().layout_no_wrap(n.0.into(),bold(12.5),t.text).size().x+44.).collect();
  let all=w+28.+wide.iter().map(|w|w+6.).sum::<f32>()+34.;
  let r=Rect::from_center_size(pos2(canvas.center().x,canvas.bottom()-38.),vec2(all,46.));
  ui.interact(r,egui::Id::unique("fit-bar"),egui::Sense::click_and_drag());
  ui.painter().add(shadow().as_shape(r,13.));ui.painter().rect(r,13.,t.panel,egui::Stroke::new(1.,t.line),egui::StrokeKind::Inside);
  ui.painter().text(pos2(r.left()+16.,r.center().y),egui::Align2::LEFT_CENTER,text,font(13.),t.text);
  let mut x=r.left()+28.+w;let mut go=None;
  for (i,((name,ico),w)) in names.iter().zip(&wide).enumerate(){
   let q=Rect::from_min_size(pos2(x,r.center().y-16.),vec2(*w,32.));x+=w+6.;let main=!bare&&i+1==names.len();
   let resp=ui.interact(q,egui::Id::unique(("fit",i,bare)),egui::Sense::click());let m=super::motion::hover(&resp,ui.style().animation_time==0.);
   let (fill,ink)=if main{(t.on.lerp_to_gamma(egui::Color32::WHITE,m.hover*0.12),t.on_text)}else{(t.raised.lerp_to_gamma(t.hover,m.hover),t.text)};
   ui.painter().rect_filled(q,9.,fill);if main{ico.paint(ui.painter(),pos2(q.left()+18.,q.center().y),17.,false,ink);}else{ico.live(ui.painter(),&resp,pos2(q.left()+18.,q.center().y),18.,false,ink);}
   ui.painter().text(pos2(q.left()+32.,q.center().y),egui::Align2::LEFT_CENTER,*name,bold(12.5),ink);
   resp.widget_info(||egui::WidgetInfo::labeled(egui::Role::Button,true,*name));if resp.clicked(){go=Some(i);}
  }
  let q=Rect::from_center_size(pos2(r.right()-18.,r.center().y),vec2(24.,24.));let off=ui.interact(q,egui::Id::unique("fit-off"),egui::Sense::click()).on_hover_text(tr("Hide"));
  if off.hovered(){ui.painter().rect_filled(q,6.,t.hover);}icons::X.paint(ui.painter(),q.center(),12.,false,t.dim);if off.clicked(){self.fit_off=true;self.fitting.clear();}
  match (go,bare,turn){
   (Some(0),true,_)=>self.lay_skeleton(ply::templates::Template::Person),(Some(1),true,_)=>self.lay_skeleton(ply::templates::Template::Animal),
   (Some(_),true,_)=>{self.set_tool(Tool::Bone);self.say(tr("Draw a bone on the canvas"),false);}
   (Some(0),false,true)=>{let old=self.fitting.clone();let Some((kind,back))=self.fit_kind else{return};let mut ids=vec![];self.set_selection(Selection::None);if self.edit(true,|p|{p.drop_bones(&old)?;ids=p.add_template(kind,!back,bone_word)?;Ok(())}){self.fitting=ids;self.fit_kind=Some((kind,!back));}}
   (Some(_),false,_)=>self.tie_pictures(),_=>{}
  }
 }
 fn rail(&mut self,ui:&mut Ui){
  let size=if ui.available_height()<420.{(ui.available_height()/11.).clamp(23.,32.)}else{36.};if size<36.{ui.spacing_mut().item_spacing.y=1.;}
  for (t,i,n,k)in [(Tool::Select,icons::POINTER,tr("Select"),"V"),(Tool::Bone,icons::BONE,tr("Draw bone"),"B"),(Tool::Move,icons::TRANSLATE,tr("Move"),"G"),(Tool::Rotate,icons::ROTATE,tr("Rotate"),"R"),(Tool::Attachment,icons::IMAGE,tr("Attachment"),"A"),(Tool::Mesh,icons::MESH,if self.mode==Mode::Setup{tr("Edit mesh")}else{tr("Mesh deform")},"M"),(Tool::Pan,icons::HAND,tr("Pan"),"H")]{ui.add_enabled_ui(!self.mix_open||matches!(t,Tool::Select|Tool::Pan),|ui|if icon(ui,i,self.tool==t,size,n,k).clicked(){self.set_tool(t)});}
  rule(ui);if icon(ui,icons::FIT,false,size,tr("Fit artwork"),"F").clicked(){self.camera.fit=true}
  if icon(ui,icons::FIGURE,self.show_bones,size,tr("Show bones"),"").clicked(){self.show_bones=!self.show_bones}
  if icon(ui,icons::GRID,self.show_grid,size,tr("Show grid"),"").clicked(){self.show_grid=!self.show_grid}
 }
 fn settings(&mut self,ui:&mut Ui)->(bool,bool,bool){
  let (mut dark,mut vi,mut calm)=(self.dark,self.vi,self.preferences.value.reduce_motion);
  settings_section(ui,tr("Appearance"),icons::SUN);
  settings_row(ui,tr("Theme"),|ui|{if let Some(light)=segment(ui,tr("Dark"),tr("Light"),!dark){dark=!light;}});
  settings_row(ui,tr("Language"),|ui|{if let Some(v)=segment(ui,"English","Tiếng Việt",vi){vi=v;}});
  settings_switch(ui,tr("Reduce motion"),tr("Disable interface animations"),&mut calm);
  rule(ui);
  settings_section(ui,tr("Editor"),icons::TUNE);
  settings_switch(ui,tr("Show bones"),tr("Show bones"),&mut self.show_bones);
  settings_switch(ui,tr("Show grid"),tr("Show grid"),&mut self.show_grid);
  settings_switch(ui,tr("Snap frames"),tr("Snap frames"),&mut self.snap);
  settings_row(ui,tr("Frame rate"),|ui|{let values=[12,24,30,60].map(|f|(f,format!("{f} fps")));combo(ui,"settings-fps",&mut self.fps,&values,184.);});
  rule(ui);
  (dark,vi,calm)
 }
 fn apply_settings(&mut self,ctx:&Context,dark:bool,vi:bool,calm:bool){
  // Apply only after the complete old frame was painted; the next frame is
  // entirely in the new theme/language, including modal chrome and buttons.
  if self.dark!=dark{self.dark=dark;self.preferences.value.dark=dark;apply(ctx,dark);ctx.request_repaint();}
  if self.vi!=vi{self.vi=vi;self.preferences.value.vi=vi;i18n::set_vi(vi);ctx.request_repaint();}
  if self.preferences.value.reduce_motion!=calm{self.preferences.value.reduce_motion=calm;set_reduced_motion(ctx,calm);}
 }
 fn dialog(&mut self,ctx:&Context){
  let Some(d)=self.dialog.clone()else{return};let artists_dialog=matches!(&d,Dialog::Artists);let mut close=false;let mut settings_changes=None;
  let name=match d{Dialog::Confirm(_)=>tr("Unsaved changes"),Dialog::Animation=>tr("New animation"),Dialog::Ik=>tr("Two-bone IK"),Dialog::LiveConstraint(0)=>tr("Transform constraint"),Dialog::LiveConstraint(1)=>tr("Path constraint"),Dialog::LiveConstraint(2)=>tr("Clipping window"),Dialog::LiveConstraint(_)=>tr("Flexible IK"),Dialog::Event=>tr("New event"),Dialog::Film=>tr("Save as pictures"),Dialog::Help=>tr("Keyboard shortcuts"),Dialog::Settings=>tr("Settings"),Dialog::Artists=>tr("Artist samples"),Dialog::FilePath=>tr("File path…"),Dialog::InGame(_)=>tr("It is in your game"),Dialog::MeshReplace=>tr("Replace mesh?")};
  let t=theme();
  let w=egui::Modal::new(egui::Id::unique("ply-dialog")).frame(egui::Frame::new().fill(t.panel).corner_radius(14).stroke(egui::Stroke::new(1.,t.line)).inner_margin(18).shadow(shadow())).backdrop_color(Color32::from_black_alpha(if self.dark{100}else{45}));
  let resp=w.show(ctx,|ui|{
   ui.set_width((if matches!(d,Dialog::Settings|Dialog::Artists){440f32}else{350f32}).min((ctx.content_rect().width()-72.).max(240.)));
   ui.horizontal(|ui|{ui.label(egui::RichText::new(name).font(bold(17.)).color(t.text));ui.with_layout(Layout::right_to_left(Align::Center),|ui|{if icon(ui,icons::X,false,28.,if matches!(d,Dialog::Settings){tr("Close")}else{tr("Cancel")},"Esc").clicked(){close=true;}});});
   rule(ui);
   match d{
    Dialog::Confirm(a)=>{note(ui,tr("Save changes before continuing?"));ui.horizontal(|ui|{if button(ui,tr("Save"),true).clicked(){self.after_save=Some(a.clone());self.save(ctx,false);close=true}if button(ui,tr("Discard"),false).clicked(){self.dialog=None;self.do_pending(ctx,a.clone());close=self.dialog.is_none()}if button(ui,tr("Cancel"),false).clicked(){close=true}});}
    Dialog::Animation=>{
     // The names a game asks for first, each with a length that suits it.
     ui.horizontal_wrapped(|ui|{ui.spacing_mut().item_spacing=vec2(6.,6.);for (name,long) in [("Idle",2.),("Walk",0.8),("Run",0.6),("Jump",1.),("Attack",0.8)]{
      if !self.project.scene.animations.iter().any(|a|a.name==name)&&ui.add(egui::Button::new(name).selected(self.draft_name==name).corner_radius(9)).clicked(){self.draft_name=name.into();self.draft_duration=long;}
     }});ui.add_space(4.);
     ui.label(tr("Name"));ui.add(egui::TextEdit::singleline(&mut self.draft_name).desired_width(f32::INFINITY));ui.horizontal(|ui|{ui.label(tr("Duration (s)"));ui.add(egui::DragValue::new(&mut self.draft_duration).range(0.01..=3600.).speed(0.1));});ui.add_space(4.);
     if button(ui,tr("Create"),true).clicked()||ui.ctx().input(|i|i.key_pressed(egui::Key::Enter)){let name=self.draft_name.trim().to_owned();let d=self.draft_duration;let mut id=None;if self.edit(true,|p|{let new=p.add_animation(if name.is_empty(){"Animation"}else{&name},d)?;
      // These happen once.
      if matches!(name.as_str(),"Jump"|"Attack"|"Hit"|"Hurt"|"Die"|"Death"){p.scene.animation_mut(&new).unwrap().looping=false;}id=Some(new);Ok(())}){self.anim=id;self.mode=Mode::Animate;self.time=0.;self.pose_dirty=true;close=true}}}
    Dialog::Ik=>{note(ui,tr("Select a connected upper and lower bone, and an independent target."));let mut opts=vec![(None,tr("Choose bone").to_owned())];opts.extend(self.project.scene.bones.iter().map(|b|(Some(b.id.clone()),b.name.clone())));
     for(label,id,v)in [(tr("Upper"),"ik-u",&mut self.draft_upper),(tr("Lower"),"ik-l",&mut self.draft_lower),(tr("Target"),"ik-t",&mut self.draft_target)]{ui.horizontal(|ui|{ui.label(label);combo(ui,id,v,&opts,190.);});}
     if button(ui,tr("Create IK"),true).clicked(){if let (Some(u),Some(l),Some(t))=(self.draft_upper.clone(),self.draft_lower.clone(),self.draft_target.clone()){let mut id=None;if self.edit(true,|p|{id=Some(p.add_ik(&u,&l,&t)?);Ok(())}){self.selection=Selection::Ik(id.unwrap());self.tree=Tree::Ik;close=true}}else{self.say(tr("Choose all three bones"),true)}}}
    Dialog::LiveConstraint(kind)=>{
     let mut opts=vec![(None,tr("Choose bone").to_owned())];opts.extend(self.project.scene.bones.iter().map(|b|(Some(b.id.clone()),b.name.clone())));
     let mut slots=vec![(None,tr("Choose slot").to_owned())];slots.extend(self.project.scene.slots.iter().map(|s|(Some(s.id.clone()),s.name.clone())));
     let labels=match kind{0=>[tr("Driven bone"),tr("Target"),""],1=>[tr("Follower"),tr("Path anchor"),tr("Position driver (optional)")],2=>[tr("Mask bone"),tr("First slot"),tr("Last slot")],_=>[tr("Upper"),tr("Target"),tr("Lower (optional)")]};
     for (i,(label,v)) in labels.into_iter().zip([&mut self.draft_upper,&mut self.draft_lower,&mut self.draft_target]).enumerate(){if label.is_empty(){continue}note(ui,label);combo(ui,("live-create",kind,i),v,if kind==2&&i>0{&slots}else{&opts},ui.available_width());}
     if kind==1{note(ui,tr("Use a separate bone’s X value to animate travel along the path."));}
     if kind==3{note(ui,tr("Leave the lower bone empty for single-bone IK. Stretch is optional."));}
     if button(ui,tr("Create"),true).clicked(){let mut out=None;let first=self.draft_upper.clone();let second=self.draft_lower.clone();let third=self.draft_target.clone();
      if let (Some(bone),Some(target))=(first,second){
       if self.edit(true,|p|{let id=p.id("constraint");match kind{
        0=>{p.scene.transform_constraints.push(ply::constraints::TransformConstraint{id:id.clone(),name:"Transform".into(),bone,target,translate_mix:0.,rotate_mix:0.,scale_mix:0.,offset:Transform::default()});},
        1=>{p.scene.path_constraints.push(ply::constraints::PathConstraint{id:id.clone(),name:"Path".into(),closed:false,points:[(0.,0.),(60.,-50.),(140.,50.),(200.,0.)].into_iter().map(|(x,y)|ply::constraints::PathPoint::at(target.clone(),x,y)).collect(),followers:vec![ply::constraints::PathFollower{bone,position:0.,rotation_offset:0.}],driver:third,position:0.,translate_mix:1.,rotate_mix:1.});},
        2=>{let end=third.ok_or("Choose the last slot.")?;p.scene.clipping.push(ply::clipping::ClipWindow{id:id.clone(),name:"Clipping window".into(),bone,polygon:vec![[-60.,-60.],[60.,-60.],[60.,60.],[-60.,60.]],start_slot:target,end_slot:end});}
        _=>{p.scene.live_ik.push(ply::constraints::LiveIk{id:id.clone(),name:"Flexible IK".into(),upper:bone,lower:third,target,mix:1.,bend:1,stretch:false,max_stretch:1.5});}
       }out=Some(id);Ok(())}){self.set_selection(Selection::Ik(out.unwrap()));self.tree=Tree::Ik;self.set_mode(Mode::Setup);self.constraint_point=0;self.constraint_follower=0;self.constraint_weight_bone=None;self.constraint_reveal=true;close=true;}
      }else{self.say(tr("Choose all required references"),true)}
     }
    }
    Dialog::Film=>{if self.film_form(ui,ctx){close=true;}}
    Dialog::Event=>{ui.label(tr("Name"));ui.text_edit_singleline(&mut self.draft_name);ui.label(tr("Value"));ui.text_edit_singleline(&mut self.draft_value);if button(ui,tr("Add event"),true).clicked(){if let Some(a)=self.anim.clone(){let name=self.draft_name.trim().to_owned();let value=self.draft_value.clone();let time=self.time;if name.is_empty(){self.say(tr("Event needs a name"),true)}else if self.edit(true,|p|{let a=p.scene.animation_mut(&a).ok_or("No animation")?;a.events.push(Event{time,name,value});a.events.sort_by(|a,b|a.time.total_cmp(&b.time));Ok(())}){close=true}}}}
    Dialog::InGame(ref sent)=>{in_game(ui,sent,&self.current_animation().or_else(||self.project.scene.animations.first()).map_or("Idle".to_owned(),|a|a.name.clone()));if button(ui,tr("Done"),true).clicked(){close=true}}
    Dialog::MeshReplace=>{note(ui,tr("Replacing this mesh discards its current topology, weights and deform keys. Undo can restore them."));ui.horizontal(|ui|{if button(ui,tr("Replace mesh"),true).clicked(){if let Some((id,mesh))=self.pending_mesh.take(){self.apply_mesh(id,mesh,true);if self.pending_mesh_fallback{self.say(tr("Auto-fit used a regular grid to avoid poor triangles."),false);self.pending_mesh_fallback=false;}}close=true}if button(ui,tr("Cancel"),false).clicked(){self.pending_mesh=None;self.pending_mesh_fallback=false;close=true}});}
    Dialog::FilePath=>{let choices=[(0,tr("Open project or Smock manifest")),(1,tr("Save As")),(2,tr("Export runtime")),(3,tr("Export texture atlas")),(4,tr("Export animation sequence"))];for (action,label) in choices{if ui.add_sized([ui.available_width(),27.],egui::Button::selectable(self.path_action==action,label)).clicked(){self.path_action=action;}}rule(ui);note(ui,tr("Enter a local file path or new export folder."));let r=ui.text_edit_singleline(&mut self.draft_value);if button(ui,tr("Continue"),true).clicked()||(r.lost_focus()&&ctx.input(|i|i.key_pressed(egui::Key::Enter))){let path=PathBuf::from(self.draft_value.trim());if !path.as_os_str().is_empty(){let action=self.path_action;close=true;self.dialog=None;match action{0=>{self.perform_pending(ctx,Pending::OpenAt(path));if self.dialog.is_some(){close=false;}},1=>self.save_to_path(ctx,path),k=>self.export_to_path(ctx,path,k-2)}}}}
    Dialog::Artists=>{
     if menu_row(ui,"Klea · Skadii (CC BY 4.0)","",Some(icons::FIGURE)).clicked(){self.dialog=None;self.perform_pending(ctx,Pending::Demo);close=self.dialog.is_none();}
     rule(ui);
     note(ui,tr("Artist projects · personal study"));
     if self.artist_samples.is_empty(){note(ui,tr("Install an extracted artist pack to explore authentic rigs."));}
     else{egui::ScrollArea::vertical().max_height((ctx.content_rect().height()*0.46).clamp(80.,325.)).show(ui,|ui|{
      for sample in self.artist_samples.clone(){if menu_row(ui,&sample.title,"",Some(icons::FIGURE)).clicked(){self.dialog=None;self.perform_pending(ctx,Pending::ArtistSample(sample.path));close=self.dialog.is_none();}}
     });}
     rule(ui);
     if button(ui,tr("Install artist pack…"),false).clicked(){self.install_artist_pack(ctx);close=true;}
     if self.worker.is_none()&&!self.status.is_empty(){ui.add(egui::Label::new(egui::RichText::new(&self.status).color(if self.bad{theme().bad}else{theme().dim})).truncate()).on_hover_text(&self.status);}
    }
    Dialog::Settings=>{settings_changes=Some(self.settings(ui));ui.with_layout(Layout::right_to_left(Align::Center),|ui|{if button(ui,tr("Done"),true).clicked(){close=true;}});}
    Dialog::Help=>{for(k,v)in [("Ctrl+N",tr("New project")),("Ctrl+O",tr("Open project or Smock manifest")),("Ctrl+Shift+O",tr("Open sample")),("Ctrl+S",tr("Save project")),("Ctrl+E",tr("Send to Godot")),("Tab",tr("Setup / Animate")),("Ctrl+Z",tr("Undo")),("Ctrl+Shift+Z",tr("Redo")),("Ctrl+,",tr("Settings")),("V / B / G / R",tr("Select / Bone / Move / Rotate")),("A / M / H",tr("Attachment / Mesh / Pan")),("F",tr("Fit canvas")),("K",tr("Key pose")),("Ctrl+C / Ctrl+V",tr("Copy and paste keys or a whole pose")),("Ctrl+Shift+V",tr("Paste, left and right swapped")),("Ctrl+A",tr("Choose all keys")),("Space",tr("Play / pause")),("Home / End",tr("First / last frame")),("← / →",tr("One frame back / on")),("Delete",tr("Delete selection")),("F2",tr("Learn animation")),("F11",tr("Fullscreen"))]{ui.horizontal(|ui|{ui.label(egui::RichText::new(k).font(bold(12.)).color(theme().dim));ui.label(v);});}}
   }
   if self.bad&&!self.status.is_empty()&&!artists_dialog{ui.label(egui::RichText::new(&self.status).color(theme().bad).size(12.));}
  });
  if let Some((dark,vi,calm))=settings_changes{self.apply_settings(ctx,dark,vi,calm);}
  if close||resp.should_close(){if matches!(self.dialog,Some(Dialog::MeshReplace)){self.pending_mesh=None;self.pending_mesh_fallback=false;}self.dialog=None}
 }
}
fn settings_section(ui:&mut Ui,label:&str,ico:super::motion::Icon){
 let t=theme();let (r,_)=ui.allocate_exact_size(vec2(ui.available_width(),25.),egui::Sense::hover());
 ico.paint(ui.painter(),r.left_center()+vec2(9.,0.),16.,false,t.icon);
 ui.painter().text(r.left_center()+vec2(24.,0.),egui::Align2::LEFT_CENTER,label,bold(13.),t.text);
}
fn settings_row(ui:&mut Ui,label:&str,right:impl FnOnce(&mut Ui)){
 let t=theme();let (r,_)=ui.allocate_exact_size(vec2(ui.available_width(),32.),egui::Sense::hover());
 let q=Rect::from_min_max(pos2(r.right()-184.,r.top()+2.),pos2(r.right(),r.bottom()));
 let text=Rect::from_min_max(r.min,pos2(q.left()-8.,r.bottom()));
 ui.painter().with_clip_rect(text).text(text.left_center()+vec2(2.,0.),egui::Align2::LEFT_CENTER,label,font(13.),t.text);
 let mut c=child(ui,("settings-row",label),q);right(&mut c);
}
fn settings_switch(ui:&mut Ui,label:&str,help:&str,on:&mut bool){
 let t=theme();let (r,resp)=ui.allocate_exact_size(vec2(ui.available_width(),32.),egui::Sense::click());
 if resp.clicked(){*on=!*on;}
 resp.widget_info(||egui::WidgetInfo::selected(egui::Role::CheckBox,resp.enabled(),*on,label));
 let m=super::motion::interaction(&resp,*on,reduced_motion(ui.ctx()));
 if m.hover>0.{ui.painter().rect_filled(r,6.,t.hover.gamma_multiply(m.hover*0.48));}
 let switch=Rect::from_center_size(r.right_center()-vec2(19.,0.),vec2(36.,20.));
 let track=if *on{t.on}else{t.raised};let knob=if *on{t.on_text}else{t.dim};
 ui.painter().rect_filled(switch,10.,track);
 if !*on{ui.painter().rect_stroke(switch,10.,egui::Stroke::new(1.,t.dim),egui::StrokeKind::Inside);}
 let x=if *on{1.-m.settling}else{m.settling};
 ui.painter().circle_filled(pos2(switch.left()+10.+16.*x,switch.center().y),6.5,knob);
 let text=Rect::from_min_max(r.min,pos2(switch.left()-8.,r.bottom()));
 ui.painter().with_clip_rect(text).text(text.left_center()+vec2(2.,0.),egui::Align2::LEFT_CENTER,label,font(13.),t.text);
 if resp.has_focus(){ui.painter().rect_stroke(r.shrink(1.),6.,egui::Stroke::new(1.,t.icon),egui::StrokeKind::Inside);}
 if label!=help{resp.on_hover_text(help);}
}
fn safe_name(s:&str)->String{let n=s.chars().map(|c|if c.is_alphanumeric()||c=='-'||c=='_'{c}else{'-'}).take(64).collect::<String>();if n.is_empty(){"ply".into()}else{n}}
impl Editor{
 fn rename(&mut self,ctx:&Context){let title=format!("{}{} – Ply",self.project.name,if self.dirty(){" •"}else{""});if title!=self.last_title{ctx.send_viewport_cmd(egui::ViewportCommand::Title(title.clone()));self.last_title=title;}}
 /// What lies over the work for a moment: a word about what happened, what is being done, what is about to be dropped.
 fn over(&mut self,ui:&mut Ui,body:Rect,ctx:&Context){
  let t=theme();let calm=ui.style().animation_time==0.;
  let pill=|p:&egui::Painter,text:&str,ico:Option<super::motion::Icon>,k:f32,bad:bool|{
   let wide=(body.width()-60.).clamp(120.,560.);let g=p.layout(text.into(),font(13.),t.panel,wide-if ico.is_some(){26.}else{0.});let size=g.size()+vec2(if ico.is_some(){56.}else{28.},18.);
   let r=Rect::from_center_size(pos2(body.center().x,body.top()+18.+size.y*0.5-12.*(1.-k)),size);let fill=if bad{t.text.lerp_to_gamma(t.bad,0.25)}else{t.text};
   p.add(shadow().as_shape(r,14));p.rect_filled(r,14.,fill.gamma_multiply(k));let x=r.left()+14.;if let Some(i)=ico{i.paint(p,pos2(x+9.,r.center().y),18.,false,t.panel.gamma_multiply(k));}
   p.galley(pos2(x+if ico.is_some(){28.}else{0.},r.center().y-g.size().y*0.5),g,t.panel.gamma_multiply(k));
  };
  let p=ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground,egui::Id::unique("over")));
  if let Some(w)=&self.worker{pill(&p,tr(w.label),Some(icons::SYNC),1.,false);}
  else if let Some(at)=self.said.filter(|_|!self.status.is_empty()&&self.dialog.is_none()){
   let age=at.elapsed().as_secs_f32();let long=if self.bad{9.}else{3.6}+self.status.chars().count()as f32*0.03;
   let k=if calm{if age<long{1.}else{0.}}else{((age/0.16).min(1.)*((long-age)/0.3).clamp(0.,1.)).clamp(0.,1.)};
   if k>0.{pill(&p,&self.status,Some(if self.bad{icons::WARNING}else{icons::CHECK}),1.-(1.-k).powi(3),self.bad);ctx.request_repaint_after(if k<1.{Duration::ZERO}else{Duration::from_secs_f32((long-0.3-age).max(0.01))});}else{self.said=None;}
  }
  if ctx.input(|i|!i.raw.hovered_files.is_empty()){
   let r=body.shrink(16.);p.rect_filled(r,18.,t.tile(super::sheets::Family::Files).gamma_multiply(0.94));p.rect_stroke(r,18.,egui::Stroke::new(2.,super::sheets::Family::Files.front(t.dark)),egui::StrokeKind::Inside);
   icons::DOWNLOAD.paint(&p,r.center()-vec2(0.,22.),46.,false,t.text);p.text(r.center()+vec2(0.,22.),egui::Align2::CENTER_CENTER,tr("Drop pictures or a project here"),bold(16.),t.text);
  }
 }
}
pub(super) fn speed_name(v:ply::clips::Speed)->&'static str{use ply::clips::Speed::*;match v{Even=>"Even",Smooth=>"Smooth",SlowStart=>"Slow start",SlowEnd=>"Slow end",Hold=>"Hold"}}
fn in_game(ui:&mut Ui,sent:&ply::godot::Sent,clip:&str){
 let t=theme();note(ui,tr("The figure, its player and a scene are in the folder of your game."));
 let player=sent.scene.rsplit('/').next().unwrap_or("").trim_end_matches(".tscn").to_owned();
 let mut steps=vec![];if sent.plugin{steps.push(tr("Go back to Godot. If it was open, choose Project > Reload Current Project once.").to_owned());}
 steps.push(format!("{} {}",tr("Drag this scene into your level:"),sent.scene));
 steps.push(tr("Let it move from a script, with the name of your animation:").to_owned());
 for (i,s) in steps.iter().enumerate(){ui.horizontal(|ui|{let(r,_)=ui.allocate_exact_size(vec2(24.,24.),egui::Sense::hover());ui.painter().circle_filled(r.center(),11.,t.tile(super::sheets::Family::Files));ui.painter().text(r.center(),egui::Align2::CENTER_CENTER,i+1,bold(12.),t.text);ui.add(egui::Label::new(egui::RichText::new(s).font(font(13.))).wrap().selectable(true));});}
 let code=format!("${}/Ply.play(\"{}\")",if player.is_empty(){"Figure"}else{&player},clip.replace('"',""));
 ui.horizontal(|ui|{let w=ui.available_width()-36.;egui::Frame::new().fill(t.raised).corner_radius(8).inner_margin(9).show(ui,|ui|{ui.set_width(w-18.);ui.add(egui::Label::new(egui::RichText::new(&code).font(font(13.))).selectable(true));});if icon(ui,icons::COPY,false,30.,tr("Copy"),"").clicked(){ui.ctx().copy_text(code.clone());}});
 note(ui,tr("After a change, press Send to Godot again: the newest version takes its place."));
}
impl eframe::App for Editor{
 fn ui(&mut self,ui:&mut Ui,_:&mut eframe::Frame){
  let ctx=ui.ctx().clone();self.poll(&ctx);if ctx.input(|i|i.viewport().close_requested())&&!self.quit{ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);if self.busy(){self.say(tr("Wait for the active file operation to finish."),true);}else{self.perform_pending(&ctx,Pending::Quit);}}
  self.keep_files(&ctx);
  let dropped=ctx.input(|i|i.raw.dropped_files.iter().map(|f|f.path().to_path_buf()).filter(|p|p.is_absolute()).collect::<Vec<_>>());if !dropped.is_empty()&&!self.busy()&&self.dialog.is_none(){self.drop_files(&ctx,dropped);}
  self.keys(&ctx);self.tick(&ctx);self.prepare_textures(&ctx);
  let full=ui.max_rect();ui.painter().rect_filled(full,0.,theme().table);
  let h=full.height();let w=full.width();let top=44.;let rail=46.;
  let dock_width=if self.learn_open{self.learn_width.clamp(218.,(w-570.).clamp(218.,360.))}else{0.};
  if self.home{
   let head=Rect::from_min_max(full.min,pos2(full.right(),full.top()+top));ui.painter().rect_filled(full,0.,theme().panel);
   let busy=self.busy();{let mut c=child(ui,"header",head.shrink2(vec2(7.,4.)));if busy{c.disable();}self.header(&mut c,&ctx);}
   {let mut c=child(ui,"home-page",full);if busy{c.disable();}self.show_home(&mut c,Rect::from_min_max(pos2(full.left(),head.bottom()),full.max),&ctx);}
   self.over(ui,full,&ctx);self.dialog(&ctx);self.popup_was_open=egui::Popup::is_any_open(&ctx);self.rename(&ctx);return
  }
  let work_left=full.left()+if self.learn_open{dock_width+5.}else{0.};
  let work_width=full.right()-work_left;
  let side_max=(work_width-rail-260.).clamp(202.,540.);let preferred=if self.inspector_width==264.{264f32.min((work_width*0.36).max(202.))}else{self.inspector_width};let side=preferred.clamp(202.,side_max);let mesh_workspace=self.tool==Tool::Mesh&&self.mode==Mode::Setup;let slim=self.mode==Mode::Setup;
  let th=if slim{30.}else if self.timeline_collapsed{42.}else{let desired=if self.mix_open&&self.timeline_h==220.{220.}else{self.timeline_h.min(if h<720.&&self.timeline_h==220.{190.}else{self.timeline_h})};desired.clamp(110.,(h-325.).max(110.))};let main_bottom=full.bottom()-th-5.;
  let head=Rect::from_min_max(full.min,pos2(full.right(),full.top()+top));
  let body=Rect::from_min_max(pos2(work_left+rail,head.bottom()),pos2(full.right()-side,main_bottom));
  let tools=Rect::from_min_max(pos2(work_left,head.bottom()),pos2(work_left+rail,main_bottom));
  let right=Rect::from_min_max(pos2(body.right(),body.top()),pos2(full.right(),body.bottom()));
  let timeline=Rect::from_min_max(pos2(work_left,main_bottom+5.),full.max);
  let t=theme();for r in [head,tools,right,timeline]{ui.painter().rect_filled(r,0.,t.panel);}
  ui.painter().line_segment([pos2(full.left(),head.bottom()),pos2(full.right(),head.bottom())],egui::Stroke::new(1.,t.line));
  ui.painter().line_segment([pos2(body.right(),body.top()),pos2(body.right(),body.bottom())],egui::Stroke::new(1.,t.line));
  let busy=self.busy();
  {let mut child=child(ui,"header",head.shrink2(vec2(7.,4.)));if busy{child.disable();}self.header(&mut child,&ctx);}
  {let mut child=child(ui,"rail",tools.shrink2(vec2(5.,7.)));if busy{child.disable();}self.rail(&mut child);}
  {let mut child=child(ui,"canvas",body);if busy{child.disable();}canvas::show(self,&mut child,body);if !busy&&self.dialog.is_none(){self.fit_bar(&mut child,body);}}
  {let mut child=child(ui,"inspector",right.shrink2(vec2(10.,7.)));if busy{child.disable();}inspector::show(self,&mut child,right.shrink2(vec2(10.,7.)),&ctx);}
  // The resize hit area is inside the Properties column, never over the
  // canvas. Preserve the user's requested width when a small window clamps it.
  let side_grip=Rect::from_min_max(pos2(right.left(),right.top()),pos2(right.left()+7.,right.bottom()));
  let side_response=ui.interact(side_grip,egui::Id::unique("inspector-width"),egui::Sense::click_and_drag()).on_hover_text(tr("Drag to resize properties · double-click to reset"));
  let side_drag=egui::Id::unique("inspector-width-grab");
  if !busy&&self.dialog.is_none(){
   if side_response.drag_started(){let press=ctx.input(|i|i.pointer.press_origin()).map_or(side_grip.center().x,|p|p.x);ctx.data_mut(|d|d.insert_temp(side_drag,(press,side)));}
   if side_response.dragged(){if let (Some(pos),Some((x,w)))=(side_response.interact_pointer_pos(),ctx.data(|d|d.get_temp::<(f32,f32)>(side_drag))){self.inspector_width=(w+x-pos.x).clamp(202.,side_max);ctx.request_repaint();}}
   if side_response.double_clicked(){self.inspector_width=264.;ctx.request_repaint();}
   if side_response.hovered()||side_response.dragged(){ctx.set_cursor_icon(egui::CursorIcon::ResizeHorizontal);ui.painter().vline(right.left()+1.,right.y_range(),egui::Stroke::new(2.,t.icon));}
  }
  if side_response.drag_stopped(){ctx.data_mut(|d|d.remove::<(f32,f32)>(side_drag));}
  let grip=Rect::from_min_max(pos2(work_left,main_bottom),pos2(full.right(),main_bottom+5.));
  if slim{ui.painter().hline(grip.x_range(),grip.bottom(),egui::Stroke::new(1.,t.line));ui.painter().rect_filled(grip,0.,t.panel);
   let keys=if mesh_workspace{tr("M · Mesh   Esc · Exit")}else{tr("Wheel · zoom   Middle button · pan")};let g=ui.painter().layout_no_wrap(keys.into(),font(11.),t.dim);
   let text=if !self.status.is_empty(){self.status.as_str()}else if mesh_workspace{tr("Setup · mesh workspace")}else{self.next_step()};let room=Rect::from_min_max(timeline.min,pos2((timeline.right()-g.size().x-26.).max(timeline.left()+100.),timeline.bottom()));
   let q=ui.painter().layout_no_wrap(text.into(),font(12.),if self.bad{t.bad}else{t.dim});let at=timeline.left_center()+vec2(11.,-q.size().y*0.5);let cut=q.size().x>room.width()-11.;ui.painter().with_clip_rect(room).galley(at,q,t.dim);if cut{let text=text.to_owned();ui.interact(room,egui::Id::unique("setup-status"),egui::Sense::hover()).on_hover_text(text);}
   ui.painter().galley(pos2(timeline.right()-g.size().x-11.,timeline.center().y-g.size().y*0.5),g,t.dim);}
  else{
   let r=ui.interact(grip,egui::Id::unique("timeline-divider"),egui::Sense::drag());ui.painter().rect_filled(grip,0.,if r.hovered(){t.hover}else{t.line});
   if r.dragged(){self.timeline_collapsed=false;self.timeline_h=(th-r.drag_delta().y).clamp(110.,(h-325.).max(110.));ctx.request_repaint();}if r.double_clicked(){self.timeline_collapsed=!self.timeline_collapsed;ctx.request_repaint();}if r.hovered(){ctx.set_cursor_icon(egui::CursorIcon::ResizeVertical);}r.on_hover_text(tr("Drag to resize · double-click to collapse"));
   {let mut child=child(ui,"timeline",timeline.shrink2(vec2(7.,4.)));if busy{child.disable();}if self.mix_open{super::mixer::show(self,&mut child,timeline.shrink2(vec2(7.,4.)));}else{timeline::show(self,&mut child,timeline.shrink2(vec2(7.,4.)),&ctx);}}
  }
  if ctx.input(|i|i.pointer.any_released())&&self.canvas_drag.is_none()&&self.timeline_drag.is_none(){self.finish_gesture();}
  if !self.learn_open{self.ghost=None;}
  if self.learn_open&&dock_width>0.{
   let dock=Rect::from_min_max(pos2(full.left(),head.bottom()),pos2(full.left()+dock_width,full.bottom()));
   let grip=Rect::from_min_max(pos2(dock.right(),dock.top()),pos2(work_left,dock.bottom()));
   let drag=ui.interact(grip,egui::Id::unique("learn-divider"),egui::Sense::drag());
   ui.painter().rect_filled(grip,0.,if drag.hovered(){t.hover}else{t.line});
   if drag.dragged(){self.learn_width=(dock_width+drag.drag_delta().x).clamp(218.,(w-570.).clamp(218.,360.));ctx.request_repaint();}
   if drag.double_clicked(){self.toggle_learn();ctx.request_repaint();}
   if drag.hovered(){ctx.set_cursor_icon(egui::CursorIcon::ResizeHorizontal);}
   drag.on_hover_text(tr("Drag to resize · double-click to collapse"));
   if let Some(mut c)=self.learn.take(){
    let action={let mut sub=child(ui,"learn-dock",dock);if busy{ sub.disable();}c.dock(&mut sub,dock,Some(self))};
    if !busy&&self.dialog.is_none(){if let Some(f)=c.active_focus(){
     let region=match f{course::Focus::Canvas=>body,course::Focus::Inspector=>right,course::Focus::Timeline=>timeline,course::Focus::Header=>head};
     let color=if self.dark{Color32::from_rgb(92,174,164)}else{Color32::from_rgb(29,117,108)};
     let a=region.left_top()+vec2(1.5,1.5);let b=region.right_bottom()-vec2(1.5,1.5);
     for (p,dx,dy) in [(a,1.,1.),(b,-1.,-1.)]{ui.painter().line_segment([p,p+vec2(dx*14.,0.)],egui::Stroke::new(2.,color));ui.painter().line_segment([p,p+vec2(0.,dy*14.)],egui::Stroke::new(2.,color));}
    }}
    if !busy&&self.dialog.is_none()&&self.mode==Mode::Setup{if let Some((a,b))=c.target_guide(){
     let canvas=self.project.scene.canvas;
     let origin=body.center()+self.camera.pan-vec2(canvas.width as f32,canvas.height as f32)*0.5*self.camera.zoom;
     let screen=|v:GVec|origin+vec2(v.x,v.y)*self.camera.zoom;
     let p=ui.painter().with_clip_rect(body);let a=screen(a);let b=screen(b);
     let color=if self.dark{Color32::from_rgb(118,221,207)}else{Color32::from_rgb(21,111,104)};
     let d=b-a;let length=d.length();let dir=d/length.max(0.001);
     if length>24.{for k in 0..((length-24.)/12.).floor().min(250.) as usize{
       let s=a+dir*(12.+12.*k as f32);p.line_segment([s,s+dir*5.],egui::Stroke::new(1.5,color));
     }}
     let radius=(length*0.32).clamp(3.,10.);
     for (point,tag,sign) in [(a,"1",-1.),(b,"2",1.)]{
      p.circle_stroke(point,radius,egui::Stroke::new(3.,t.panel));p.circle_stroke(point,radius,egui::Stroke::new(1.6,color));
      let label=if length<32.{point+dir*sign*13.+vec2(-dir.y,dir.x)*(-13.)}else{point+vec2(15.,-15.)};
      p.circle_filled(label,9.,t.panel);p.text(label,egui::Align2::CENTER_CENTER,tag,bold(12.),color);
     }
    }}
    self.ghost=c.ghost(&ctx,self);
    self.learn=Some(c);
    if let Some(a)=action{match a{course::Action::StepDone=>{self.clear_timeline_selection();ctx.request_repaint();},course::Action::Go(clip,t)=>{self.go_to(clip,t);ctx.request_repaint();},course::Action::Do(ask)=>{let ok=self.edit(true,|p|course::pip::solve(p,ask));if ok{if let Some((c,t))=course::pip::spot(ask){self.go_to(c,t);}else if let course::pip_plan::Ask::Clip(c,..)=ask{self.go_to(c,0.);}}ctx.request_repaint();},course::Action::Close=>{self.learn_open=false;ctx.request_repaint();},course::Action::ArtistSamples=>{self.say("",false);self.open_artist_gallery();ctx.request_repaint();},course::Action::Open(exercise)=>{self.perform_pending(&ctx,Pending::CourseExercise(exercise));ctx.request_repaint();},course::Action::Reference(exercise)=>{self.perform_pending(&ctx,Pending::CourseReference(exercise));ctx.request_repaint();},course::Action::ResumePractice=>{self.perform_pending(&ctx,Pending::ResumePractice);ctx.request_repaint();},course::Action::ImportKit(kit)=>{self.import_course_kit(&ctx,kit);ctx.request_repaint();},course::Action::Locate(control)=>{self.locate_course_control(control);ctx.request_repaint();}}}
   }
  }

  self.over(ui,body,&ctx);
  self.dialog(&ctx);self.popup_was_open=egui::Popup::is_any_open(&ctx);
  if !ctx.input(|i|i.pointer.any_down()){self.sync_preferences(false);}
  self.rename(&ctx);
 }
}
pub fn run(open:Option<PathBuf>,dark:Option<bool>,vi:Option<bool>)->Result<()>{
 let fresh=open.is_none();let store=super::preferences::Store::open();let dark=dark.unwrap_or(store.value.dark);let vi=vi.unwrap_or(store.value.vi);
 // Match the installed .desktop ID exactly for Wayland and X11 window grouping.
 let pixels=image::load_from_memory(include_bytes!("../../packaging/ply-128.png")).map_err(|e|e.to_string())?.into_rgba8();
 let icon=egui::IconData{width:pixels.width(),height:pixels.height(),rgba:pixels.into_raw()};
 let v=egui::ViewportBuilder::default().with_app_id("io.github.quangapp.Ply").with_icon(icon).with_title("Ply").with_inner_size([1360.,850.]).with_min_inner_size([820.,560.]).with_decorations(false).with_drag_and_drop(true);
 let o=eframe::NativeOptions{viewport:v,renderer:eframe::Renderer::Glow,multisampling:0,persist_window:false,centered:true,..Default::default()};
 eframe::run_native("Ply",o,Box::new(move|cc|{set_reduced_motion(&cc.egui_ctx,store.value.reduce_motion);let file=open.clone();let mut e=Editor::new(cc,open,dark,vi).with_preferences(store);e.files=files::Files::open();e.home=(fresh||e.bad)&&!e.learn_open||!e.files.found.is_empty()&&fresh;if !e.bad{let path=e.path.clone();e.opened(path.as_deref());}let _=file;Ok(Box::new(e))})).map_err(|e|e.to_string())
}

#[cfg(test)]
mod hardening_tests {
 use super::*;
 pub(super) fn test_editor()->(Context,Editor,eframe::Frame){
  let ctx=Context::default();let cc=eframe::CreationContext::_new_kittest(ctx.clone());
  let mut e=Editor::new(&cc,None,true,false);
  let mut project=Project::empty("UI fixture",Canvas{width:64,height:64});let root=project.scene.bones[0].id.clone();
  for i in 0..2{let t=Texture::from_rgba(image::RgbaImage::from_pixel(16,16,image::Rgba([50+i*50,90,130,255]))).unwrap();project.add_image(format!("Part {i}"),&root,t,Transform::at(i as f32*16.,0.,0.),true).unwrap();}
  let a=project.add_animation("Practice",2.).unwrap();project.scene.animation_mut(&a).unwrap().set_key(&root,Property::X,0.,0.).unwrap();
  e.replace(project,None,None);(ctx,e,eframe::Frame::_new_kittest())
 }
 fn frame(ctx:&Context,e:&mut Editor,frame:&mut eframe::Frame,size:Vec2,events:Vec<egui::Event>)->Rect{
  let screen=Rect::from_min_size(pos2(0.,0.),size);let mut bounds=screen;
  let mut output=ctx.run_ui(egui::RawInput{screen_rect:Some(screen),events,..Default::default()},|ui|{
   bounds=ui.max_rect();eframe::App::ui(e,ui,frame);
  });
  output.textures_delta.clear();
  let primitives=ctx.tessellate(output.shapes,output.pixels_per_point);
  assert!(!primitives.is_empty());
  for item in primitives{if let egui::epaint::Primitive::Mesh(mesh)=item.primitive{
   assert!(mesh.vertices.iter().all(|v|v.pos.x.is_finite()&&v.pos.y.is_finite()));
  }}
  bounds
 }
 fn click(ctx:&Context,e:&mut Editor,f:&mut eframe::Frame,size:Vec2,p:Pos2){
  frame(ctx,e,f,size,vec![egui::Event::PointerMoved(p),egui::Event::PointerButton{pos:p,button:egui::PointerButton::Primary,pressed:true,modifiers:egui::Modifiers::NONE}]);
  frame(ctx,e,f,size,vec![egui::Event::PointerButton{pos:p,button:egui::PointerButton::Primary,pressed:false,modifiers:egui::Modifiers::NONE}]);
 }
 #[test]fn learn_skin_and_binding_reject_wrong_target_and_revalidate_after_undo(){
  let (ctx,mut e,mut f)=test_editor();let size=vec2(1024.,700.);
  let p=course::Exercise::CourierLab.project().unwrap();
  e.replace(p,None,None);
  {let target=e.project.scene.skins.iter().find(|s|s.name=="Ocean helmet").unwrap().id.clone();
   e.set_skin(None);let mut live=course::live::Live::new(&e,"skin",true);
   let wrong=e.project.scene.skins.iter().find(|s|s.id!=target).map(|s|s.id.clone());
   if wrong.is_some(){e.set_skin(wrong);frame(&ctx,&mut e,&mut f,size,vec![]);live.update(&e,"skin");assert!(!live.passed);}
   e.set_skin(Some(target));frame(&ctx,&mut e,&mut f,size,vec![]);live.update(&e,"skin");assert!(live.passed,"activation is a real UI operation, not a project edit");
   e.set_skin(None);frame(&ctx,&mut e,&mut f,size,vec![]);live.update(&e,"skin");assert!(!live.passed);
  }
  let p=course::Exercise::ArmBind.project().unwrap();e.replace(p,None,None);
  let mut live=course::live::Live::new(&e,"bind",true);
  let upper=e.project.scene.bones.iter().find(|b|b.name=="Upper arm").unwrap().id.clone();
  let fore=e.project.scene.bones.iter().find(|b|b.name=="Forearm").unwrap().id.clone();
  let a=e.project.scene.slots.iter().find(|s|s.name=="Upper arm plate").unwrap().id.clone();
  let b=e.project.scene.slots.iter().find(|s|s.name=="Forearm plate").unwrap().id.clone();
  e.edit(true,|p|p.rebind_slot(&a,&fore));e.edit(true,|p|p.rebind_slot(&b,&upper));
  live.update(&e,"bind");assert!(!live.passed);
  e.edit(true,|p|p.rebind_slot(&a,&upper));e.edit(true,|p|p.rebind_slot(&b,&fore));
  live.update(&e,"bind");assert!(live.passed);
  e.undo();live.update(&e,"bind");assert!(!live.passed);
 }
 #[test]fn workshop_mesh_create_and_outline_gate_real_project_edits(){
  let (_,mut e,_)=test_editor();let aid=e.project.scene.attachments[0].id.clone();let other=e.project.scene.attachments[1].id.clone();
  let mut state=course::workshop::State::new(&e,"mesh-create");assert!(!state.update(&e,"mesh-create"));
  e.set_selection(Selection::Attachment(aid.clone()));e.enter_mesh();e.request_mesh(aid.clone(),Some(grid_mesh(16,16,2,2).unwrap()));
  assert!(!state.update(&e,"mesh-create"));assert_eq!(state.phase(),1);
  let mut index=0;e.edit(true,|p|{index=p.insert_mesh_vertex(&aid,0,[0.3,0.3,0.4])?;Ok(())});assert!(!state.update(&e,"mesh-create"));assert_eq!(state.phase(),2);
  e.edit(true,|p|{let m=p.scene.attachments.iter_mut().find(|a|a.id==aid).unwrap().mesh.as_mut().unwrap();m.vertices[index].x+=0.3;Ok(())});
  assert!(!state.update(&e,"mesh-create"));assert_eq!(state.phase(),3);
  e.selected_vertex=Some(index);e.delete_mesh_vertex();assert!(state.update(&e,"mesh-create"));
  let mut outline=course::workshop::State::new(&e,"mesh-outline");e.set_selection(Selection::Attachment(other.clone()));e.enter_mesh();e.set_mesh_op(MeshOp::Outline);
  e.mesh_outline=vec![GVec::new(1.,1.),GVec::new(15.,1.),GVec::new(12.,14.),GVec::new(1.,15.)];e.finish_outline();
  assert!(!outline.update(&e,"mesh-outline"));assert_eq!(outline.phase(),1);
  e.mesh_cols=2;e.mesh_rows=2;e.request_mesh(other.clone(),Some(grid_mesh(16,16,2,2).unwrap()));
  let (id,m)=e.pending_mesh.take().unwrap();e.apply_mesh(id,m,true);
  assert!(outline.update(&e,"mesh-outline"));e.project.validate().unwrap();
 }
 #[test]fn workshop_constraint_and_mixer_checks_reject_unrelated_edits(){
  let (_,mut e,_)=test_editor();e.replace(course::Exercise::Klea.project().unwrap(),None,None);
  let root=e.project.scene.bones.iter().find(|b|b.parent.is_none()).unwrap().id.clone();
  let id=|name:&str|e.project.scene.bones.iter().find(|b|b.name==name).unwrap().id.clone();
  let fore=id("forearm_l");let hand=id("hand_r");let upper=id("upperarm_r");let lower=id("forearm_r");
  let mut state=course::workshop::State::new(&e,"constraint-create");assert!(!state.update(&e,"constraint-create"));
  let (start,end)=state.guide().unwrap();let mut target=String::new();e.edit(true,|p|{target=p.add_bone("Practice target".into(),Some(root.clone()),start,end)?;Ok(())});assert!(!state.update(&e,"constraint-create"));assert_eq!(state.phase(),1);
  e.edit(true,|p|{let id=p.id("constraint");p.scene.live_ik.push(ply::constraints::LiveIk{id,name:"Flexible IK".into(),upper:fore.clone(),lower:None,target:target.clone(),mix:1.,bend:1,stretch:false,max_stretch:1.5});Ok(())});
  assert!(!state.update(&e,"constraint-create"));assert_eq!(state.phase(),2);
  e.edit(true,|p|{p.scene.live_ik.last_mut().unwrap().mix=0.7;Ok(())});assert!(!state.update(&e,"constraint-create"));assert_eq!(state.phase(),3);
  e.edit(true,|p|{let id=p.id("constraint");p.scene.transform_constraints.push(ply::constraints::TransformConstraint{id,name:"Transform".into(),bone:hand.clone(),target:target.clone(),translate_mix:0.,rotate_mix:0.,scale_mix:0.,offset:Transform::default()});Ok(())});
  assert!(!state.update(&e,"constraint-create"));assert_eq!(state.phase(),3);
  e.edit(true,|p|{p.scene.transform_constraints.last_mut().unwrap().rotate_mix=0.2;Ok(())});assert!(!state.update(&e,"constraint-create"));assert_eq!(state.phase(),4);
  e.ensure_pose();let i=e.rig.by_id[&hand];assert!(e.pose.world[i].translation.distance(e.rig.bind_world[i].translation)<0.01,"rotation-only transform must not move hand pivot");
  e.edit(true,|p|{let length=p.scene.bone(&lower).unwrap().rest.x;p.scene.bones.iter_mut().find(|b|b.id==upper).unwrap().length=length;p.scene.bones.iter_mut().find(|b|b.id==lower).unwrap().rest.y=0.;Ok(())});assert!(!state.update(&e,"constraint-create"));assert_eq!(state.phase(),5);
  let (start,end)=state.guide().unwrap();let mut right=String::new();e.edit(true,|p|{right=p.add_bone("Practice target R".into(),Some(root.clone()),start,end)?;Ok(())});assert!(!state.update(&e,"constraint-create"));assert_eq!(state.phase(),6);
  e.edit(true,|p|{p.add_ik(&upper,&lower,&right)?;Ok(())});assert!(state.update(&e,"constraint-create"));e.undo();assert!(!state.update(&e,"constraint-create"));
  let mut second=String::new();e.edit(true,|p|{second=p.add_animation("Second",2.)?;Ok(())});
  let mut mix=course::workshop::State::new(&e,"mix-create");e.toggle_mixer();e.add_mix();
  assert!(!mix.update(&e,"mix-create"));assert_eq!(mix.phase(),1);
  let mut m=e.selected_mix().unwrap().clone();m.layers.push(MixLayer::clip(second));m.layers[1].weight=0.5;e.change_mix(m,false);
  assert!(!mix.update(&e,"mix-create"));assert_eq!(mix.phase(),2);
  let mut m=e.selected_mix().unwrap().clone();m.layers[1].fade_in=0.2;e.change_mix(m,false);assert!(!mix.update(&e,"mix-create"));assert_eq!(mix.phase(),3);
  let mut m=e.selected_mix().unwrap().clone();let clip=e.current_animation().unwrap().id.clone();let other=e.project.scene.animations.last().unwrap().id.clone();m.layers[1].source=ply::mixing::MixSource::Directional{points:vec![ply::mixing::DirectionPoint{animation:clip.clone(),x:-1.,y:0.},ply::mixing::DirectionPoint{animation:other,x:1.,y:0.},ply::mixing::DirectionPoint{animation:clip,x:0.,y:0.}],x:0.3,y:0.2};e.change_mix(m,false);assert!(mix.update(&e,"mix-create"));e.undo();assert!(!mix.update(&e,"mix-create"));
 }
 #[test]fn workshop_slot_skin_and_export_checks_use_real_operations(){
  let (ctx,mut e,_)=test_editor();let slot=e.project.scene.slots[0].id.clone();
  let mut slots=course::workshop::State::new(&e,"slot-motion");let mut id=String::new();
  e.edit(true,|p|{id=p.add_animation("Slot study",2.)?;Ok(())});e.anim=Some(id.clone());e.set_mode(Mode::Animate);e.set_selection(Selection::Slot(slot.clone()));e.ensure_pose();
  assert!(!slots.update(&e,"slot-motion"));assert_eq!(slots.phase(),1);
  e.set_time(0.);e.ensure_pose();e.key_slot(&slot);e.set_time(1.);e.ensure_pose();e.change_slot(&slot,AdvancedValue::Visibility(false));e.ensure_pose();
  assert!(!slots.update(&e,"slot-motion"));assert_eq!(slots.phase(),2);
  e.set_time(2.);e.ensure_pose();e.change_slot(&slot,AdvancedValue::Visibility(true));e.change_slot(&slot,AdvancedValue::Color(ColorKey{time:2.,value:[0.5,0.8,1.,1.],interpolation:Interpolation::Linear,curve:[0.25,0.1,0.25,1.]}));e.ensure_pose();
  assert!(!slots.update(&e,"slot-motion"));assert_eq!(slots.phase(),3);
  e.set_time(1.);e.ensure_pose();e.move_slot_order(&slot,1);e.ensure_pose();e.key_draw_order();assert!(slots.update(&e,"slot-motion"));e.undo();e.undo();assert!(!slots.update(&e,"slot-motion"));
  e.set_mode(Mode::Setup);let mut state=course::workshop::State::new(&e,"skin-create");let mut skin=String::new();let mut alt=String::new();
  let texture=Texture::from_rgba(image::RgbaImage::from_pixel(16,16,image::Rgba([200,50,25,255]))).unwrap();e.edit(true,|p|{alt=p.add_alternate(&slot,"Alternate".into(),texture)?;skin=p.add_skin("Practice skin");Ok(())});assert!(!state.update(&e,"skin-create"));
  e.edit(true,|p|{p.scene.skins.iter_mut().find(|s|s.id==skin).unwrap().slots.insert(slot.clone(),alt.clone());p.scene.default_skin=Some(skin.clone());Ok(())});assert!(!state.update(&e,"skin-create"));
  let mut set=String::new();e.edit(true,|p|{set=p.id("skin-set");p.scene.skin_sets.push(ply::mixing::SkinSet{id:set.clone(),name:"Practice set".into(),skins:vec![skin.clone()]});p.scene.default_skin_set=Some(set.clone());Ok(())});e.set_skin(Some(set));assert!(state.update(&e,"skin-create"));
  let folder=std::env::temp_dir().join(format!("ply-course-output-{}-{}",std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_nanos()));std::fs::create_dir_all(&folder).unwrap();
  let mut outputs=course::workshop::State::new(&e,"outputs");for (n,kind) in [("atlas",1),("frames",2),("rig",0)]{e.export_to_path(&ctx,folder.join(n),kind);let until=Instant::now()+std::time::Duration::from_secs(20);while e.busy()&&Instant::now()<until{std::thread::sleep(std::time::Duration::from_millis(10));e.poll(&ctx);}assert!(!e.busy()&&!e.bad,"{}",e.status);assert_eq!(outputs.update(&e,"outputs"),kind==0);}
  assert!(folder.join("rig/rig.plyanim").is_file());assert!(folder.join("atlas/atlas.png").is_file());assert!(std::fs::read_dir(folder.join("frames")).unwrap().count()>2);std::fs::remove_dir_all(folder).unwrap();
 }
 #[test]fn workshop_workspace_timeline_and_rig_phases_are_real_not_checkboxes(){
  let (ctx,mut e,_)=test_editor();let mut settings=course::workshop::State::new(&e,"workspace-preferences");
  assert!(!settings.update(&e,"workspace-preferences"));e.apply_settings(&ctx,!e.dark,e.vi,e.course_calm());assert!(!settings.update(&e,"workspace-preferences"));assert_eq!(settings.phase(),1);
  e.apply_settings(&ctx,e.dark,e.vi,!e.course_calm());assert!(!settings.update(&e,"workspace-preferences"));e.fps=24;assert!(!settings.update(&e,"workspace-preferences"));e.apply_settings(&ctx,e.dark,!e.vi,e.course_calm());assert!(!settings.update(&e,"workspace-preferences"));e.show_bones=!e.show_bones;e.show_grid=!e.show_grid;assert!(!settings.update(&e,"workspace-preferences"));e.snap=!e.snap;assert!(!settings.update(&e,"workspace-preferences"));e.inspector_width+=40.;assert!(settings.update(&e,"workspace-preferences"));
  let root=e.project.scene.bones[0].id.clone();let mut focus=course::workshop::State::new(&e,"sheet-focus");
  for phase in 0..4{e.timeline_view.course_test_focus(&root,phase);assert!(!focus.update(&e,"sheet-focus"));assert_eq!(focus.phase(),phase+1);}
  e.timeline_zoom=2.;assert!(!focus.update(&e,"sheet-focus"));e.graph=true;assert!(focus.update(&e,"sheet-focus"));e.graph=false;
  let aid=e.anim.clone().unwrap();e.edit(false,|p|{let a=p.scene.animation_mut(&aid).unwrap();a.set_key(&root,Property::Y,0.5,1.)?;a.set_key(&root,Property::X,0.5,1.)?;a.set_key(&root,Property::X,1.,2.)?;Ok(())});
  let mut sheet=course::workshop::State::new(&e,"sheet-edit");e.set_mode(Mode::Animate);let a=e.current_animation().unwrap();let group=a.tracks.iter().enumerate().filter_map(|(i,t)|t.keys.iter().position(|k|(k.time-0.5).abs()<0.001).map(|j|TimelineKey{track:TimelineTrack::Bone(i),key:j})).collect::<Vec<_>>();
  e.timeline_select_group(&group,Selection::Bone(root.clone()),false);assert!(!sheet.update(&e,"sheet-edit"));assert_eq!(sheet.phase(),1);
  // Preserve selected poses at two distinct times; this is the same typed
  // selection the native summary and overlap chooser use.
  let a=e.current_animation().unwrap();let at1=a.tracks.iter().enumerate().find_map(|(i,t)|t.keys.iter().position(|k|(k.time-1.).abs()<0.001).map(|j|TimelineKey{track:TimelineTrack::Bone(i),key:j})).unwrap();
  e.timeline_select_group(&[at1],Selection::Bone(root.clone()),true);e.edit(false,|p|{let a=p.scene.animation_mut(&aid).unwrap();for t in &mut a.tracks{for k in &mut t.keys{if k.time>=0.5{k.time+=0.15;}}}Ok(())});
  assert!(!sheet.update(&e,"sheet-edit"));assert_eq!(sheet.phase(),2);e.undo();assert!(!sheet.update(&e,"sheet-edit"));assert_eq!(sheet.phase(),3);e.redo();assert!(!sheet.update(&e,"sheet-edit"));assert_eq!(sheet.phase(),4);let a=e.current_animation().unwrap();let moved=a.tracks.iter().enumerate().filter_map(|(i,t)|t.keys.iter().position(|k|(k.time-0.65).abs()<0.001).map(|j|TimelineKey{track:TimelineTrack::Bone(i),key:j})).collect::<Vec<_>>();e.timeline_select_group(&moved,Selection::Bone(root.clone()),false);e.delete();assert!(!sheet.update(&e,"sheet-edit"));assert_eq!(sheet.phase(),5);e.undo();assert!(!sheet.update(&e,"sheet-edit"));assert_eq!(sheet.phase(),6);e.onion=true;assert!(!sheet.update(&e,"sheet-edit"));e.timeline_view.range_set(&aid,2.,0.3,true,e.fps);assert!(sheet.update(&e,"sheet-edit"));
  e.set_mode(Mode::Setup);let mut bone=String::new();let mut parent=String::new();e.edit(true,|p|{bone=p.add_bone("Part".into(),Some(root.clone()),GVec::new(5.,5.),GVec::new(10.,5.))?;parent=p.add_bone("Parent".into(),Some(root.clone()),GVec::new(3.,3.),GVec::new(3.,8.))?;Ok(())});
  e.set_selection(Selection::Bone(bone.clone()));let mut rig=course::workshop::State::new(&e,"rig-edit");assert!(!rig.update(&e,"rig-edit"));e.edit(true,|p|{p.scene.bones.iter_mut().find(|b|b.id==bone).unwrap().rest.x+=1.;Ok(())});assert!(!rig.update(&e,"rig-edit"));e.undo();assert!(!rig.update(&e,"rig-edit"));e.redo();e.edit(true,|p|{p.scene.bones.iter_mut().find(|b|b.id==bone).unwrap().rest.scale_x=1.2;Ok(())});assert!(!rig.update(&e,"rig-edit"));assert_eq!(rig.phase(),3);e.edit(true,|p|p.reparent(&bone,Some(parent)));assert!(rig.update(&e,"rig-edit"));
 }
 #[test]fn workshop_import_refresh_weight_and_path_validate_real_state(){
  let (ctx,mut e,_)=test_editor();let root=e.project.scene.bones[0].id.clone();
  let mut import=course::workshop::State::new(&e,"image-import");let mut aid=String::new();e.edit(true,|p|{let t=Texture::from_rgba(image::RgbaImage::from_pixel(16,16,image::Rgba([20,60,80,255])))?;let(_,id)=p.add_image("Own image".into(),&root,t,Transform::default(),true)?;aid=id;Ok(())});assert!(!import.update(&e,"image-import"));e.edit(true,|p|{p.scene.attachments.iter_mut().find(|a|a.id==aid).unwrap().transform.x+=3.;Ok(())});assert!(import.update(&e,"image-import"));
  let mut a=String::new();let mut b=String::new();e.edit(true,|p|{a=p.add_bone("A".into(),Some(root.clone()),GVec::new(0.,0.),GVec::new(15.,0.))?;b=p.add_bone("B".into(),Some(root.clone()),GVec::new(0.,15.),GVec::new(15.,15.))?;p.replace_mesh(&aid,Some(grid_mesh(16,16,2,2)?),false)?;Ok(())});e.set_selection(Selection::Attachment(aid.clone()));e.enter_mesh();e.set_mesh_op(MeshOp::Weights);
  let mut weights=course::workshop::State::new(&e,"weight-paint");assert!(!weights.update(&e,"weight-paint"));
  e.edit(true,|p|super::super::inspector::auto_weights(p,&aid,false));assert!(!weights.update(&e,"weight-paint"));assert_eq!(weights.phase(),1);
  e.weight_bone=Some(a.clone());e.weight_select_only=false;e.brush_erase=false;e.brush_strength=0.4;e.ensure_pose();e.ensure_mesh_preview();let pt=e.mesh_preview.as_ref().unwrap().2.positions[0];e.begin_gesture();e.paint_mesh_weights(&aid,&[pt],16.);e.finish_gesture();assert!(!weights.update(&e,"weight-paint"));assert_eq!(weights.phase(),2);
  e.brush_erase=true;e.ensure_pose();e.ensure_mesh_preview();e.begin_gesture();e.paint_mesh_weights(&aid,&[pt],16.);e.finish_gesture();assert!(weights.update(&e,"weight-paint"));
  e.replace(course::Exercise::Klea.project().unwrap(),None,None);let root=e.project.scene.bones.iter().find(|b|b.parent.is_none()).unwrap().id.clone();
  let mut path=course::workshop::State::new(&e,"path-clip-create");
  let (start,end)=path.guide().unwrap();let mut anchor=String::new();e.edit(true,|p|{anchor=p.add_bone("Path anchor".into(),Some(root.clone()),start,end)?;Ok(())});assert!(!path.update(&e,"path-clip-create"));assert_eq!(path.phase(),1);
  let (start,end)=path.guide().unwrap();let mut follower=String::new();e.edit(true,|p|{follower=p.add_bone("Path follower".into(),Some(root.clone()),start,end)?;Ok(())});assert!(!path.update(&e,"path-clip-create"));assert_eq!(path.phase(),2);
  e.edit(true,|p|{let id=p.id("constraint");p.scene.path_constraints.push(ply::constraints::PathConstraint{id,name:"Path".into(),closed:false,points:[(0.,0.),(6.,-5.),(14.,5.),(20.,0.)].into_iter().map(|(x,y)|ply::constraints::PathPoint::at(anchor.clone(),x,y)).collect(),followers:vec![ply::constraints::PathFollower{bone:follower.clone(),position:0.5,rotation_offset:0.}],driver:None,position:0.,translate_mix:1.,rotate_mix:1.});Ok(())});assert!(!path.update(&e,"path-clip-create"));assert_eq!(path.phase(),3);
  e.edit(true,|p|{p.scene.path_constraints.last_mut().unwrap().points[1].y+=1.;Ok(())});assert!(!path.update(&e,"path-clip-create"));assert_eq!(path.phase(),4);
  e.edit(true,|p|{let id=p.id("clip");let pin=p.scene.slots.iter().find(|s|s.name=="hair pin").unwrap().id.clone();let head=p.scene.bones.iter().find(|b|b.name=="head").unwrap().id.clone();p.scene.clipping.push(ply::clipping::ClipWindow{id,name:"Clip".into(),bone:head,polygon:vec![[0.,0.],[16.,0.],[16.,16.],[0.,16.]],start_slot:pin.clone(),end_slot:pin});Ok(())});assert!(path.update(&e,"path-clip-create"));
  let bridge=PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/smock_bridge/manifest-v1.json");let p=document::from_smock(&bridge).unwrap();e.replace(p,None,None);let mut refresh=course::workshop::State::new(&e,"smock-refresh");assert!(!refresh.update(&e,"smock-refresh"));e.refresh_link(&ctx,0);let until=Instant::now()+std::time::Duration::from_secs(10);while e.busy()&&Instant::now()<until{std::thread::sleep(std::time::Duration::from_millis(10));e.poll(&ctx);}assert!(refresh.update(&e,"smock-refresh"));
 }
 #[test]fn actual_editor_timeline_button_and_reference_return_at_compact_width(){
  let (ctx,mut e,mut f)=test_editor();let size=vec2(820.,516.);e.set_mode(Mode::Animate);
  let rect=frame(&ctx,&mut e,&mut f,size,vec![]);
  let plus=pos2(rect.right()-7.-125.+35.,rect.bottom()-4.-26.+2.+11.);
  click(&ctx,&mut e,&mut f,size,plus);
  assert_eq!(e.timeline_zoom,2.,"actual compact timeline + control is reachable");
  let fit=plus+vec2(24.,0.);click(&ctx,&mut e,&mut f,size,fit);assert_eq!(e.timeline_zoom,1.);
  e.edit(false,|p|{p.name="Unsaved practice".into();Ok(())});assert!(e.dirty());
  e.timeline_zoom=4.;e.timeline_offset=0.3;let root=e.project.scene.bones[0].id.clone();let aid=e.anim.clone().unwrap();e.timeline_view.course_test_focus(&root,0);e.timeline_view.course_test_focus(&root,1);e.timeline_view.course_test_focus(&root,2);e.timeline_view.range_set(&aid,2.,0.4,true,e.fps);e.only_selected=true;e.onion=true;e.course_export_kinds=[1,2,3];e.course_refresh_epoch=4;e.course_outline_epoch=5;let revision=e.revision;let undo=e.undo.len();let project=e.project.clone();
  e.park_practice();e.replace(Project::empty("Reference",Canvas::default()),None,None);e.course_export_kinds=[99,99,99];e.course_refresh_epoch=99;e.course_outline_epoch=99;e.only_selected=false;e.onion=false;
  e.resume_practice();assert_eq!(e.timeline_view.course_focus(),(true,true,true,false));assert_eq!(e.timeline_view.playback_range(&aid,2.),Some((0.4,2.)));assert!(e.only_selected&&e.onion);assert_eq!(e.course_exports(),[1,2,3]);assert_eq!(e.course_refresh_stamp(),4);assert_eq!(e.course_outline_stamp(),5);
  assert_eq!(e.project,project);assert_eq!(e.revision,revision);assert!(e.dirty());assert_eq!(e.undo.len(),undo);assert_eq!(e.timeline_zoom,4.);assert_eq!(e.timeline_offset,0.3);
  e.tree=Tree::Assets;frame(&ctx,&mut e,&mut f,size,vec![]);
  for _ in 0..120{if e.preview_status().is_none(){break}std::thread::sleep(Duration::from_millis(5));frame(&ctx,&mut e,&mut f,size,vec![]);}
  assert!(e.preview_status().is_none());assert_eq!(e.textures.len(),2);assert_eq!(e.alpha_masks.len(),2);
 }
 #[test]fn a_box_over_the_sheet_chooses_keys_that_can_be_copied_and_pasted(){
  let (ctx,mut e,mut f)=test_editor();let size=vec2(1360.,850.);let root=e.project.scene.bones[0].id.clone();let aid=e.anim.clone().unwrap();
  assert!(e.edit(false,|p|{let a=p.scene.animation_mut(&aid).unwrap();for t in [0.5,0.7,1.5]{a.set_key(&root,Property::X,t,t*10.)?;a.set_key(&root,Property::Rotation,t,t)?;}Ok(())}));
  e.set_mode(Mode::Animate);e.timeline_h=320.;
  let bounds=frame(&ctx,&mut e,&mut f,size,vec![]);let left=bounds.left()+7.+197.+12.;let right=bounds.right()-7.-14.;let top=bounds.bottom()-320.+4.+34.+3.+23.;
  let at=|time:f32,row:f32|pos2(left+(right-left)*time/2.,top+24.*row);
  let none=egui::Modifiers::NONE;
  let pull=|ctx:&Context,e:&mut Editor,f:&mut eframe::Frame,from:Pos2,to:Pos2,modifiers:egui::Modifiers|{
   frame(ctx,e,f,size,vec![egui::Event::PointerMoved(from),egui::Event::PointerButton{pos:from,button:egui::PointerButton::Primary,pressed:true,modifiers}]);
   frame(ctx,e,f,size,vec![egui::Event::PointerMoved(from.lerp(to,0.5))]);frame(ctx,e,f,size,vec![egui::Event::PointerMoved(to)]);
   frame(ctx,e,f,size,vec![egui::Event::PointerButton{pos:to,button:egui::PointerButton::Primary,pressed:false,modifiers}]);frame(ctx,e,f,size,vec![]);
  };
  // Row 0 is the summary, 1 the events, 2 the bone. An empty place lets go again.
  let undo=e.undo.len();pull(&ctx,&mut e,&mut f,at(0.4,4.6),at(0.8,2.2),none);assert_eq!(e.selected_keys.len(),4);assert_eq!(e.undo.len(),undo);
  click(&ctx,&mut e,&mut f,size,at(1.1,4.6));assert!(e.selected_keys.is_empty());
  pull(&ctx,&mut e,&mut f,at(0.4,0.2),at(0.8,0.8),none);assert_eq!(e.selected_keys.len(),4);
  e.selected_keys.clear();pull(&ctx,&mut e,&mut f,at(0.6,0.2),at(0.8,0.8),none);assert_eq!(e.selected_keys.len(),2);
  pull(&ctx,&mut e,&mut f,at(0.4,0.5),at(0.8,0.6),none);assert_eq!(e.selected_keys.len(),4);
  frame(&ctx,&mut e,&mut f,size,vec![egui::Event::Copy]);assert!(e.copied());e.set_time(1.);
  frame(&ctx,&mut e,&mut f,size,vec![egui::Event::Paste("Ply".into())]);
  let times=|e:&Editor|e.current_animation().unwrap().track(&root,Property::X).unwrap().keys.iter().map(|k|(k.time*100.).round()as i32).collect::<Vec<_>>();
  assert_eq!(times(&e),[0,50,70,100,120,150]);assert_eq!(e.selected_keys.len(),4);assert_eq!(e.undo.len(),undo+1);assert!((e.time-1.).abs()<1e-4);
  // A whole pose, when no key is chosen.
  e.clear_timeline_selection();e.set_time(0.5);frame(&ctx,&mut e,&mut f,size,vec![egui::Event::Copy]);e.set_time(1.8);frame(&ctx,&mut e,&mut f,size,vec![egui::Event::Paste("Ply".into())]);
  let a=e.current_animation().unwrap();assert!((a.track(&root,Property::X).unwrap().sample(1.8).unwrap()-5.).abs()<1e-3);
  e.undo();e.undo();assert_eq!(times(&e),[0,50,70,150]);
 }
 #[test]fn a_skeleton_is_laid_turned_and_tied_in_the_editor(){
  let (ctx,mut e,mut f)=test_editor();let size=vec2(1360.,850.);
  let mut p=Project::empty("Flat",Canvas{width:300,height:480,..Default::default()});let root=p.scene.bones[0].id.clone();
  let img=image::RgbaImage::from_fn(300,480,|x,y|{let c=(x as f32-150.).abs();let y=y as f32;let on=y<130.&&c<50.||(130. ..300.).contains(&y)&&c<34.||(150. ..180.).contains(&y)&&c<130.||y>=300.&&(8. ..30.).contains(&c);image::Rgba([90,120,200,if on{255}else{0}])});
  p.add_image("All".into(),&root,Texture::from_rgba(img).unwrap(),Transform::default(),true).unwrap();e.replace(p,None,None);e.home=false;
  frame(&ctx,&mut e,&mut f,size,vec![]);e.lay_skeleton(ply::templates::Template::Animal);assert_eq!(e.project.scene.bones.len(),20);assert_eq!(e.fitting.len(),19);frame(&ctx,&mut e,&mut f,size,vec![]);
  e.undo();assert_eq!(e.project.scene.bones.len(),1);frame(&ctx,&mut e,&mut f,size,vec![]);assert!(e.fitting.is_empty());
  e.lay_skeleton(ply::templates::Template::Person);assert_eq!(e.project.scene.bones.len(),16);frame(&ctx,&mut e,&mut f,size,vec![]);
  e.tie_pictures();assert!(!e.bad,"{}",e.status);assert!(e.fitting.is_empty()&&e.project.scene.attachments[0].mesh.is_some()&&e.project.loose_pictures()==0);
  e.tie_pictures();assert!(!e.bad);frame(&ctx,&mut e,&mut f,size,vec![]);
 }
 #[test]fn summary_click_drag_undo_and_collision_use_real_editor(){
  let (ctx,mut e,mut f)=test_editor();let size=vec2(1360.,850.);let root=e.project.scene.bones[0].id.clone();let slot=e.project.scene.slots[0].id.clone();let aid=e.anim.clone().unwrap();
  assert!(e.edit(false,|p|{let a=p.scene.animation_mut(&aid).unwrap();a.set_key(&root,Property::X,0.5,10.)?;a.set_key(&root,Property::X,1.,20.)?;a.set_key(&root,Property::Rotation,0.5,0.25)?;a.set_visibility(&slot,0.5,false)?;a.events.push(Event{time:0.5,name:"marker".into(),value:String::new()});Ok(())}));
  e.set_mode(Mode::Animate);e.timeline_h=320.;
  let bounds=frame(&ctx,&mut e,&mut f,size,vec![]);
  let left=bounds.left()+7.+197.+12.;let right=bounds.right()-7.-14.;
  let y=bounds.bottom()-320.+4.+34.+3.+23.+12.;
  let point=|time:f32|pos2(left+(right-left)*time/2.,y);
  click(&ctx,&mut e,&mut f,size,point(0.5));
  assert_eq!(e.selected_keys.len(),3,"global summary selected normal and advanced pose keys, not events");
  assert!((e.time-0.5).abs()<0.001);
  let before=e.project.clone();let undo=e.undo.len();
  let drag=|ctx:&Context,e:&mut Editor,f:&mut eframe::Frame,from:Pos2,to:Pos2|{
   frame(ctx,e,f,size,vec![egui::Event::PointerMoved(from),egui::Event::PointerButton{pos:from,button:egui::PointerButton::Primary,pressed:true,modifiers:egui::Modifiers::NONE}]);
   frame(ctx,e,f,size,vec![egui::Event::PointerMoved(to)]);
   frame(ctx,e,f,size,vec![egui::Event::PointerButton{pos:to,button:egui::PointerButton::Primary,pressed:false,modifiers:egui::Modifiers::NONE}]);
  };
  drag(&ctx,&mut e,&mut f,point(0.5),point(0.8));
  assert_eq!(e.undo.len(),undo+1);assert_eq!(e.selected_keys.len(),3);
  let a=e.current_animation().unwrap();for k in &e.selected_keys{assert!((a.timeline_key_time(*k).unwrap()-0.8).abs()<0.001);}
  assert_eq!(a.events[0].time,0.5);
  let after=e.project.clone();
  drag(&ctx,&mut e,&mut f,point(0.8),point(1.));
  assert_eq!(e.project,after,"collision must not partially move advanced or bone keys");
  assert_eq!(e.undo.len(),undo+1);
  e.undo();assert_eq!(e.project,before);e.redo();assert_eq!(e.project,after);
 }
 #[test]fn grouped_selection_additive_toggle_keeps_distinct_times(){
  let (_,mut e,_)=test_editor();let root=e.project.scene.bones[0].id.clone();let slot=e.project.scene.slots[0].id.clone();let aid=e.anim.clone().unwrap();
  assert!(e.edit(false,|p|{let a=p.scene.animation_mut(&aid).unwrap();a.set_key(&root,Property::X,0.5,2.)?;a.set_key(&root,Property::Rotation,0.5,0.1)?;a.set_color(&slot,0.5,[1.,0.,0.,1.])?;Ok(())}));
  let a=e.current_animation().unwrap();let mut group=Vec::new();
  for (i,t) in a.tracks.iter().enumerate(){for (j,k) in t.keys.iter().enumerate(){if k.time==0.5{group.push(TimelineKey{track:TimelineTrack::Bone(i),key:j});}}}
  group.push(TimelineKey{track:TimelineTrack::Advanced(AdvancedTrackRef{property:AdvancedProperty::Color,track:0}),key:0});
  let first=TimelineKey{track:TimelineTrack::Bone(0),key:0};
  e.timeline_select(first,Selection::Bone(root.clone()),false);
  e.timeline_select_group(&group,Selection::Bone(root.clone()),true);assert_eq!(e.selected_keys.len(),4);
  e.timeline_select_group(&group,Selection::Bone(root),true);assert_eq!(e.selected_keys,vec![first]);assert_eq!(e.key.unwrap().key,0);
 }
 #[test]fn actual_inspector_width_drag_and_settings_shortcut(){
  let (ctx,mut e,mut f)=test_editor();let size=vec2(1360.,850.);let bounds=frame(&ctx,&mut e,&mut f,size,vec![]);
  let original=e.project.clone();let from=pos2(bounds.right()-264.+3.,200.);let to=from-vec2(80.,0.);
  frame(&ctx,&mut e,&mut f,size,vec![egui::Event::PointerMoved(from),egui::Event::PointerButton{pos:from,button:egui::PointerButton::Primary,pressed:true,modifiers:egui::Modifiers::NONE}]);
  frame(&ctx,&mut e,&mut f,size,vec![egui::Event::PointerMoved(to)]);
  frame(&ctx,&mut e,&mut f,size,vec![egui::Event::PointerButton{pos:to,button:egui::PointerButton::Primary,pressed:false,modifiers:egui::Modifiers::NONE}]);
  assert!((e.inspector_width-344.).abs()<2., "actual Properties splitter drag: {}",e.inspector_width);
  assert_eq!(e.project,original);assert_eq!(e.preferences.value.inspector_width,e.inspector_width);
  let ctrl=egui::Modifiers{ctrl:true,..Default::default()};
  frame(&ctx,&mut e,&mut f,size,vec![egui::Event::Key{key:egui::Key::Comma,physical_key:None,pressed:true,repeat:false,modifiers:ctrl}]);
  assert!(matches!(e.dialog,Some(Dialog::Settings)));
  frame(&ctx,&mut e,&mut f,vec2(820.,560.),vec![]);
  assert!((e.inspector_width-344.).abs()<2.,"compact clamp must preserve requested width");
  frame(&ctx,&mut e,&mut f,size,vec![egui::Event::Key{key:egui::Key::Escape,physical_key:None,pressed:true,repeat:false,modifiers:egui::Modifiers::NONE}]);
  assert!(e.dialog.is_none());assert_eq!(e.project,original);
 }
 #[test]fn actual_overlapping_event_chooser_edits_and_deletes_only_chosen_event(){
  let (ctx,mut e,mut f)=test_editor();let size=vec2(1360.,850.);let aid=e.anim.clone().unwrap();
  assert!(e.edit(false,|p|{let a=p.scene.animation_mut(&aid).unwrap();a.events=vec![
   Event{time:0.5,name:"First marker".into(),value:"one".into()},
   Event{time:0.5,name:"Second marker".into(),value:"two".into()},
   Event{time:0.5000002,name:"Near marker".into(),value:"three".into()},
  ];Ok(())}));
  e.set_mode(Mode::Animate);let bounds=frame(&ctx,&mut e,&mut f,size,vec![]);
  let left=bounds.left()+7.+197.+12.;let right=bounds.right()-7.-14.;
  let x=left+(right-left)*0.25;let y=bounds.bottom()-220.+4.+34.+3.+23.+12.+24.;
  click(&ctx,&mut e,&mut f,size,pos2(x,y));frame(&ctx,&mut e,&mut f,size,vec![]);
  // The real anchored list flips above this near-bottom event marker.
  click(&ctx,&mut e,&mut f,size,pos2(x+72.,y-68.));
  assert_eq!(e.selection,Selection::Event(1),"same-time #2 must be independently selectable");
  let before=e.project.clone();
  assert!(e.edit(false,|p|{p.scene.animation_mut(&aid).unwrap().events[1].name="Second edited".into();Ok(())}));
  assert_eq!(e.current_animation().unwrap().events[0].name,"First marker");
  click(&ctx,&mut e,&mut f,size,pos2(x,y));frame(&ctx,&mut e,&mut f,size,vec![]);
  click(&ctx,&mut e,&mut f,size,pos2(x+72.,y-99.));
  assert_eq!(e.selection,Selection::Event(0));e.delete();
  let a=e.current_animation().unwrap();assert_eq!(a.events.iter().map(|v|v.name.as_str()).collect::<Vec<_>>(),vec!["Second edited","Near marker"]);
  assert_eq!(e.project.scene.bones,before.scene.bones);assert_eq!(a.tracks,before.scene.animation(&aid).unwrap().tracks);
 }
 #[test]fn setup_key_selection_delete_does_not_delete_the_rig(){
  let (_,mut e,_)=test_editor();let root=e.project.scene.bones[0].id.clone();
  let key=TimelineKey{track:TimelineTrack::Bone(0),key:0};
  e.timeline_select_group(&[key],Selection::Bone(root),false);
  let before=e.project.clone();e.delete();assert_eq!(e.project,before);assert!(e.bad);
 }
 #[test]fn preview_loop_wraps_inside_range_and_leaves_clip_untouched(){
  let (ctx,mut e,_)=test_editor();let aid=e.anim.clone().unwrap();e.set_mode(Mode::Animate);
  assert!(e.edit(false,|p|{let a=p.scene.animation_mut(&aid).unwrap();a.events.push(Event{time:0.1,name:"outside".into(),value:String::new()});a.events.push(Event{time:0.5,name:"in-range".into(),value:String::new()});Ok(())}));
  let project=e.project.clone();e.timeline_view.range_set(&aid,2.,0.5,true,30);e.timeline_view.range_set(&aid,2.,1.5,false,30);
  e.set_time(1.4);e.playing=true;e.frame_time=Instant::now()-Duration::from_millis(250);e.tick(&ctx);
  assert!(e.time>=0.5&&e.time<1.5);assert!(e.status.contains("in-range"));assert_eq!(e.project,project);
  e.say("",false);e.set_time(0.1);e.frame_time=Instant::now()-Duration::from_millis(100);e.tick(&ctx);assert!(e.status.contains("in-range"),"initial range entry fires the exact start marker");assert_eq!(e.project,project);
 }
 #[test]fn slow_playback_and_retiming_keep_to_their_part(){
  let (ctx,mut e,_)=test_editor();let aid=e.anim.clone().unwrap();e.set_mode(Mode::Animate);let root=e.project.scene.bones[0].id.clone();
  assert!(e.edit(false,|p|{let a=p.scene.animation_mut(&aid).unwrap();a.tracks.clear();for (t,v) in [(0.,0.),(0.4,1.),(1.,-1.),(1.6,0.)]{a.set_key(&root,Property::Rotation,t,v)?;}Ok(())}));let project=e.project.clone();
  e.rate=0.25;e.set_time(0.);e.playing=true;e.frame_time=Instant::now()-Duration::from_millis(400);e.tick(&ctx);e.playing=false;
  assert!((0.09..0.16).contains(&e.time),"{}",e.time);assert_eq!(e.project,project,"only the view is slower");
  // All of it longer: one step back restores it, and the playhead stays at the same pose.
  let d=e.duration();e.set_time(d*0.5);e.stretch_animation(d*1.5);assert!((e.duration()-d*1.5).abs()<1e-4&&(e.time-d*0.75).abs()<1e-4);
  e.undo();assert_eq!(e.project,project);
  // Cutting off keys is refused in words, and leaves everything as it is.
  let last=e.current_animation().unwrap().tracks.iter().flat_map(|t|&t.keys).map(|k|k.time).fold(0.,f32::max);assert!(last>0.1);
  e.set_duration(last*0.5);assert!(e.bad);assert_eq!(e.project,project);
  // Pulling the end of chosen keys.
  let n=e.project.scene.animation(&aid).unwrap().tracks[0].keys.len();let keys:Vec<_>=(0..n).map(|key|TimelineKey{track:TimelineTrack::Bone(0),key}).collect();
  let first=e.current_animation().unwrap().tracks[0].keys[0].time;
  e.begin_gesture();for by in [0.9,0.7,0.5]{e.reshape(|p|p.scene.animation_mut(&aid).unwrap().stretch_keys(&keys,first,by).map(|_|()));}e.finish_gesture();
  let (a,b)=(&project.scene.animation(&aid).unwrap().tracks[0].keys,&e.current_animation().unwrap().tracks[0].keys);
  for (a,b) in a.iter().zip(b){assert!((first+(a.time-first)*0.5-b.time).abs()<1e-4);}
  e.undo();assert_eq!(e.project,project,"one step");
 }
 #[test]fn preview_and_shared_history_budgets_are_bounded(){
  let (_,mut e,_)=test_editor();
  assert_eq!(preview_dimensions(8192,4096,0.5,2048),[2048,1024]);
  let mut s=e.snapshot();s.deep_bytes=HISTORY_BYTES/2+1;
  e.undo.push_back(s.clone());e.undo.push_back(s.clone());e.trim_history();assert_eq!(e.undo.len(),1);
  e.park_practice();e.replace(Project::empty("Reference",Canvas::default()),None,None);
  e.undo.push_back(s);e.trim_history();assert!(e.undo.is_empty(),"parked and reference history share one budget");assert_eq!(e.reference_return.as_ref().unwrap().undo.len(),1);
 }
}

#[cfg(test)]
#[path="artist_ui_tests.rs"]
mod artist_ui_tests;

#[cfg(test)]mod pip_tests{
 use super::*;use super::hardening_tests::test_editor;use super::course::{pip::{self,Session},pip_plan::{Ask,LESSONS}};
 #[test]fn every_lesson_with_pip_can_be_walked_through(){
  let (_,mut e,_)=test_editor();
  for k in 0..LESSONS.len(){
   e.replace(pip::start(k).unwrap(),None,None);if !e.project.scene.animations.is_empty(){e.set_mode(Mode::Animate);}
   assert!(!pip::fits(&e,0));let mut s=Session::new(&e,k);let plan=LESSONS[k].steps;
   for (i,st) in plan.iter().enumerate(){
    s.update(&e);assert!(!s.done&&s.step==i,"{} waits at step {} and not at {}",LESSONS[k].id,s.step+1,i+1);
    match st.ask{
     Ask::Play(c)=>{e.go_to(c,0.);e.playing=true;for n in 1..80{s.update(&e);if s.done||s.step!=i{break}let d=e.duration();e.time=(n as f32*0.05)%d;}e.playing=false;}
     Ask::Scrub(c,a,b)=>{e.go_to(c,0.);s.update(&e);assert!(s.step==i);e.set_time((a+b)/2.);}
     Ask::Pull=>{let id=e.project.scene.bones.iter().find(|b|b.name=="Lower arm near").unwrap().id.clone();e.begin_gesture();let mut t=e.bone_transform(&id).unwrap();t.rotation+=0.4;e.set_bone_transform(&id,t,&[Property::Rotation]);e.finish_gesture();}
     Ask::Undo=>e.undo(),Ask::Setup=>e.set_mode(Mode::Setup),
     Ask::Save=>{e.path=Some("/tmp/pip.ply".into());e.saved_revision=e.revision;}
     Ask::Godot=>e.sent_epoch+=1,Ask::Script=>s.confirmed=true,
     ask=>assert!(e.edit(true,|p|pip::solve(p,ask)),"{}",e.status),
    }
   }
   s.update(&e);assert!(s.done,"{}: {:?}",LESSONS[k].id,s.note);
   // What was made here is what the next lesson goes on with.
   if k>=1&&k+1<LESSONS.len(){assert!(pip::fits(&e,k+1),"{} does not lead on",LESSONS[k].id);}
   if k>=1&&k+1<LESSONS.len(){assert!(!pip::fits(&e,k),"{} is not known as done",LESSONS[k].id);}
  }
 }
 #[test]fn a_step_that_is_undone_comes_back(){
  let (_,mut e,_)=test_editor();e.replace(pip::start(4).unwrap(),None,None);e.set_mode(Mode::Animate);let mut s=Session::new(&e,4);
  for st in &LESSONS[4].steps[..3]{let ask=st.ask;assert!(e.edit(true,|p|pip::solve(p,ask)));s.update(&e);}
  assert_eq!(s.step,3);e.undo();s.update(&e);assert_eq!(s.step,2);assert!(s.note.is_some()&&s.at.is_some());
  // The same legs pasted again are noticed.
  for st in &LESSONS[4].steps[2..4]{let ask=st.ask;assert!(e.edit(true,|p|pip::solve(p,ask)));}
  assert!(e.edit(true,|p|pip::solve(p,Ask::Paste("Walk",0.,0.4,false))));s.update(&e);assert_eq!(s.step,4);assert!(s.note.as_deref().is_some_and(|n|n.contains("Shift")));
 }
}

#[cfg(test)]
#[path="artist_course_ui_tests.rs"]
mod artist_course_ui_tests;

/// The word for a template's bone in the language on screen.
fn bone_word(name:&str)->String{
 let word=|n:&str|ply::templates::NAMES.iter().find(|x|**x==n).map_or(n.to_owned(),|n|tr(n).to_owned());
 if super::i18n::vi(){for (end,side) in [(" L",tr("left side")),(" R",tr("right side"))]{if let Some(n)=name.strip_suffix(end){return format!("{} {side}",word(n));}}}
 word(name)
}
