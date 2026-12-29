use ply::{document::{self,FileStamp,Project,RefreshReport,Texture},model::*,sample};
use super::{canvas,icons,i18n::{self,tr},inspector,theme::*,timeline,widgets::*};
use egui::{Align,Layout,Rect,Ui,Vec2,Pos2,Context,Color32,vec2,pos2};
use std::{collections::{HashMap,HashSet,VecDeque},path::{Path,PathBuf},sync::{Arc,mpsc},time::{Instant,Duration}};
use glam::Vec2 as GVec;

#[derive(Clone,Copy,PartialEq,Eq,Debug)]pub enum Mode{Setup,Animate}
#[derive(Clone,Copy,PartialEq,Eq,Debug)]pub enum Tool{Select,Bone,Move,Rotate,Attachment,Mesh,Pan}
#[derive(Clone,PartialEq,Eq,Debug)]pub enum Selection{None,Bone(Id),Slot(Id),Attachment(Id),Skin(Id),Ik(Id),Event(usize)}
#[derive(Clone,Copy,PartialEq,Eq)]pub enum Tree{Bones,Slots,Skins,Ik,Assets}
#[derive(Clone)]struct Snapshot{project:Project,revision:u64}
#[derive(Clone,Copy,Debug)]pub struct KeySelect{pub track:usize,pub key:usize}
#[derive(Clone,Copy,Debug)]pub enum EditTarget{Bone,Attachment}
#[derive(Clone,Debug)]pub enum CanvasDrag{
 Pan{start:Pos2,pan:Vec2},Draw{start:GVec,end:GVec,parent:Option<Id>},
 Transform{kind:EditTarget,id:Id,tool:Tool,start:GVec,original:Transform,parent:glam::Affine2,pivot:GVec},
 Vertex{attachment:Id,index:usize,start:GVec,original:Vertex,bind:glam::Affine2},
}
#[derive(Clone,Debug)]pub enum TimelineDrag{Key{track:usize,key:usize,start_x:f32,start_time:f32},Curve{track:usize,key:usize,handle:usize}}
#[derive(Clone,Debug)]pub enum Pending{New,Demo,Open,OpenAt(PathBuf),Quit}
#[derive(Clone,Debug)]pub enum Dialog{Confirm(Pending),Animation,Ik,Event,FilePath,Help,RefreshResize(usize)}
enum Reply{
 Open(Result<(Project,Option<PathBuf>,Option<FileStamp>)>),
 Save(Result<(PathBuf,FileStamp,u64)>),Import(Result<(String,Texture,Option<Id>,bool)>),
 Export(Result<String>),Refresh(Result<(Project,RefreshReport,usize)>),Cancelled,
}
struct Worker{rx:mpsc::Receiver<Reply>,label:&'static str}
pub struct Camera{pub pan:Vec2,pub zoom:f32,pub fit:bool,pub auto_fit:bool,pub last_size:Vec2}
impl Default for Camera{fn default()->Self{Self{pan:Vec2::ZERO,zoom:1.,fit:true,auto_fit:true,last_size:Vec2::ZERO}}}
pub struct Editor {
 pub project:Project,pub rig:RigMap,pub pose:Pose,pub draw:DrawList,pub selection:Selection,pub tool:Tool,pub mode:Mode,
 pub camera:Camera,pub canvas_drag:Option<CanvasDrag>,pub timeline_drag:Option<TimelineDrag>,pub selected_vertex:Option<usize>,pub key:Option<KeySelect>,
 pub anim:Option<Id>,pub skin:Option<Id>,pub time:f32,pub playing:bool,pub snap:bool,pub fps:u32,pub graph:bool,pub only_selected:bool,pub onion:bool,pub show_bones:bool,pub show_grid:bool,
 pub timeline_h:f32,pub inspector_split:f32,pub tree:Tree,pub collapsed:HashSet<Id>,pub timeline_zoom:f32,pub timeline_offset:f32,pub status:String,pub bad:bool,pub dark:bool,pub vi:bool,
 pub frame_time:Instant,pub pose_dirty:bool,pub selected_link:usize,pub dialog:Option<Dialog>,pub draft_name:String,pub draft_value:String,pub draft_duration:f32,pub draft_upper:Option<Id>,pub draft_lower:Option<Id>,pub draft_target:Option<Id>,pub mesh_cols:u32,pub mesh_rows:u32,pub weight_bone:Option<Id>,pub weight_value:f32,pub path_action:u8,pub texture_dirty:bool,pub pose_epoch:u64,pub onion_cache:Option<(u64,DrawList,DrawList)>,
 pub textures:HashMap<String,(Arc<Vec<u8>>,egui::TextureHandle)>,
 path:Option<PathBuf>,stamp:Option<FileStamp>,revision:u64,next_revision:u64,saved_revision:u64,undo:VecDeque<Snapshot>,redo:Vec<Snapshot>,gesture:Option<Snapshot>,worker:Option<Worker>,after_save:Option<Pending>,quit:bool,last_title:String,
}
fn open_source(path:&Path)->Result<(Project,Option<PathBuf>,Option<FileStamp>)>{
 if path.is_dir()||path.extension().is_some_and(|s|s=="json"){Ok((document::from_smock(path)?,None,None))}
 else{let(p,s)=document::load(path)?;Ok((p,Some(path.to_owned()),Some(s)))}
}
impl Editor{
 fn new(cc:&eframe::CreationContext<'_>,open:Option<PathBuf>,dark:bool,vi:bool)->Self{
  setup(&cc.egui_ctx,dark);i18n::set_vi(vi);
  let (project,path,stamp,status,bad)=match open{
   Some(path)=>match open_source(&path){Ok((p,f,s))=>(p,f,s,String::new(),false),Err(e)=>(sample::courier().unwrap_or_else(|_|Project::empty("Untitled",Canvas::default())),None,None,e,true)},
   None=>(sample::courier().unwrap_or_else(|_|Project::empty("Untitled",Canvas::default())),None,None,String::new(),false)
  };
  let rig=project.validate().expect("valid project");let pose=rig.evaluate(&project.scene,None,0.,false);let skin=project.scene.default_skin.clone();let mut draw=DrawList::new(&project.scene,&rig,skin.as_deref());draw.deform(&project.scene,&pose);
  let selection=project.scene.bones.iter().find(|b|b.name=="Torso").or(project.scene.bones.first()).map(|b|Selection::Bone(b.id.clone())).unwrap_or(Selection::None);
  let anim=project.scene.animations.iter().find(|a|a.name=="Wave").or(project.scene.animations.first()).map(|a|a.id.clone());
  Self{project,rig,pose,draw,selection,tool:Tool::Select,mode:Mode::Setup,camera:Camera::default(),canvas_drag:None,timeline_drag:None,selected_vertex:None,key:None,anim,skin,time:0.,playing:false,snap:true,fps:30,graph:false,only_selected:false,onion:false,show_bones:true,show_grid:true,timeline_h:220.,inspector_split:0.55,tree:Tree::Bones,collapsed:HashSet::new(),timeline_zoom:1.,timeline_offset:0.,status,bad,dark,vi,frame_time:Instant::now(),pose_dirty:false,selected_link:0,dialog:None,draft_name:String::new(),draft_value:String::new(),draft_duration:2.,draft_upper:None,draft_lower:None,draft_target:None,mesh_cols:5,mesh_rows:4,weight_bone:None,weight_value:0.5,path_action:0,texture_dirty:true,pose_epoch:0,onion_cache:None,textures:HashMap::new(),path,stamp,revision:0,next_revision:1,saved_revision:0,undo:VecDeque::new(),redo:vec![],gesture:None,worker:None,after_save:None,quit:false,last_title:String::new()}
 }
 pub fn say(&mut self,s:impl Into<String>,bad:bool){self.status=s.into();self.bad=bad;}
 pub fn selected_bone(&self)->Option<Id>{
  match &self.selection{Selection::Bone(b)=>Some(b.clone()),Selection::Slot(s)=>self.project.scene.slot(s).map(|s|s.bone.clone()),Selection::Attachment(a)=>self.project.scene.attachment(a).and_then(|a|self.project.scene.slot(&a.slot)).map(|s|s.bone.clone()),_=>None}
 }
 pub fn selected_slot(&self)->Option<Id>{match &self.selection{Selection::Slot(s)=>Some(s.clone()),Selection::Attachment(a)=>self.project.scene.attachment(a).map(|a|a.slot.clone()),_=>None}}
 pub fn selected_attachment(&self)->Option<Id>{match &self.selection{Selection::Attachment(a)=>Some(a.clone()),Selection::Slot(s)=>self.project.scene.slot(s).and_then(|s|self.project.scene.attachment_for(s,self.skin.as_deref())).map(|a|a.id.clone()),_=>None}}
 pub fn set_selection(&mut self,s:Selection){if self.selection!=s{self.selection=s;self.selected_vertex=None;self.key=None;}}
 pub fn current_animation(&self)->Option<&Animation>{self.anim.as_ref().and_then(|id|self.project.scene.animation(id))}
 pub fn duration(&self)->f32{self.current_animation().map(|a|a.duration).unwrap_or(1.)}
 pub fn set_time(&mut self,t:f32){self.time=t.clamp(0.,self.duration());self.pose_dirty=true;}
 pub fn snap_time(&self,t:f32)->f32{let t=if self.snap{(t*self.fps as f32).round()/self.fps as f32}else{t};t.clamp(0.,self.duration())}
 fn snapshot(&self)->Snapshot{Snapshot{project:self.project.clone(),revision:self.revision}}
 fn push_undo(&mut self,s:Snapshot){self.undo.push_back(s);while self.undo.len()>48{self.undo.pop_front();}self.redo.clear();self.revision=self.next_revision;self.next_revision=self.next_revision.wrapping_add(1).max(1);}
 pub fn rebuild(&mut self)->Result<()>{
  self.rig=self.project.validate()?;self.draw=DrawList::new(&self.project.scene,&self.rig,self.skin.as_deref());self.pose_dirty=true;
  self.textures.retain(|name,(bytes,_)|self.project.textures.get(name).is_some_and(|t|Arc::ptr_eq(&t.png,bytes)));self.texture_dirty=true;self.onion_cache=None;Ok(())
 }
 pub fn edit<F>(&mut self,structure:bool,op:F)->bool where F:FnOnce(&mut Project)->Result<()>{
  self.finish_gesture();let before=self.snapshot();
  if let Err(e)=op(&mut self.project){self.project=before.project;self.say(e,true);return false}
  if self.project==before.project{return false}
  if structure{if let Err(e)=self.rebuild(){self.project=before.project;let _=self.rebuild();self.say(e,true);return false}}
  self.push_undo(before);self.pose_dirty=true;self.texture_dirty=true;true
 }
 pub fn begin_gesture(&mut self){if self.gesture.is_none(){self.gesture=Some(self.snapshot());}}
 pub fn finish_gesture(&mut self){
  if let Some(s)=self.gesture.take(){if self.project!=s.project{if let Err(e)=self.project.validate(){self.project=s.project;let _=self.rebuild();self.say(e,true);}else{self.push_undo(s);self.pose_dirty=true;}}}
 }
 pub fn undo(&mut self){self.finish_gesture();if let Some(s)=self.undo.pop_back(){let now=self.snapshot();self.redo.push(now);self.project=s.project;self.revision=s.revision;self.reconcile();}}
 pub fn redo(&mut self){self.finish_gesture();if let Some(s)=self.redo.pop(){let now=self.snapshot();self.undo.push_back(now);self.project=s.project;self.revision=s.revision;self.reconcile();}}
 fn reconcile(&mut self){
  if self.anim.as_ref().is_none_or(|id|self.project.scene.animation(id).is_none()){self.anim=self.project.scene.animations.first().map(|a|a.id.clone())}
  if self.skin.as_ref().is_some_and(|id|!self.project.scene.skins.iter().any(|s|s.id==*id)){self.skin=self.project.scene.default_skin.clone()}
  let valid=match &self.selection{Selection::Bone(i)=>self.project.scene.bone(i).is_some(),Selection::Slot(i)=>self.project.scene.slot(i).is_some(),Selection::Attachment(i)=>self.project.scene.attachment(i).is_some(),Selection::Skin(i)=>self.project.scene.skins.iter().any(|s|s.id==*i),Selection::Ik(i)=>self.project.scene.constraints.iter().any(|c|c.id==*i),Selection::Event(i)=>self.current_animation().is_some_and(|a|*i<a.events.len()),Selection::None=>true};
  if !valid{self.selection=Selection::None}self.key=None;self.selected_vertex=None;self.time=self.time.clamp(0.,self.duration());let _=self.rebuild();
 }
 pub fn ensure_pose(&mut self){if !self.pose_dirty{return}let a=if self.mode==Mode::Animate{self.anim.as_ref().and_then(|i|self.project.scene.animation(i))}else{None};self.rig.evaluate_into(&self.project.scene,a,self.time,false,&mut self.pose);self.draw.deform(&self.project.scene,&self.pose);self.pose_dirty=false;self.pose_epoch=self.pose_epoch.wrapping_add(1);}
 pub fn bone_transform(&self,id:&str)->Option<Transform>{let i=*self.rig.by_id.get(id)?;Some(if self.mode==Mode::Animate{self.pose.local[i]}else{self.project.scene.bones[i].rest})}
 /// Set a local transform. Animate writes scalar keys at the playhead, Setup edits rest.
 pub fn set_bone_transform(&mut self,id:&str,t:Transform,properties:&[Property]){
  if !t.valid(){return}let Some(i)=self.rig.by_id.get(id).copied()else{return};
  if self.mode==Mode::Setup{self.project.scene.bones[i].rest=t}
  else if let Some(aid)=self.anim.clone(){let time=self.time;let a=self.project.scene.animation_mut(&aid).unwrap();for &property in properties{let _=a.set_key(id,property,time,t.get(property));}}
  self.pose_dirty=true;
 }
 pub fn key_pose(&mut self){if self.mode!=Mode::Animate{return}let Some(id)=self.selected_bone()else{return};let Some(t)=self.bone_transform(&id)else{return};if self.anim.is_none(){return}self.begin_gesture();self.set_bone_transform(&id,t,&Property::ALL);self.finish_gesture();}
 pub fn set_mode(&mut self,m:Mode){if self.mode!=m{self.finish_gesture();self.mode=m;self.playing=false;self.pose_dirty=true;self.key=None;if m==Mode::Animate&&self.anim.is_none(){self.dialog=Some(Dialog::Animation);self.draft_name="Animation".into();self.draft_duration=2.;}}}
 pub fn set_skin(&mut self,id:Option<Id>){self.skin=id;self.draw=DrawList::new(&self.project.scene,&self.rig,self.skin.as_deref());self.pose_dirty=true;self.texture_dirty=true;self.onion_cache=None;}
 fn dirty(&self)->bool{self.revision!=self.saved_revision||self.gesture.as_ref().is_some_and(|g|g.project!=self.project)}
 pub fn busy(&self)->bool{self.worker.is_some()}
 fn perform_pending(&mut self,ctx:&Context,a:Pending){
  self.playing=false;self.finish_gesture();
  if self.dirty(){self.dialog=Some(Dialog::Confirm(a));return}
  self.do_pending(ctx,a)
 }
 fn do_pending(&mut self,ctx:&Context,a:Pending){match a{
  Pending::New=>self.replace(Project::empty("Untitled",Canvas::default()),None,None),
  Pending::Demo=>match sample::courier(){Ok(p)=>self.replace(p,None,None),Err(e)=>self.say(e,true)},
  Pending::Open=>self.worker(ctx,"Open project",||{
    let Some(path)=rfd::FileDialog::new().add_filter("Ply / Smock",&["ply","json"]).pick_file()else{return Reply::Cancelled};
    Reply::Open(open_source(&path))
  }),
  Pending::OpenAt(path)=>self.worker(ctx,"Open project",move||Reply::Open(open_source(&path))),
  Pending::Quit=>{self.quit=true;ctx.send_viewport_cmd(egui::ViewportCommand::Close);}
 }}
 fn replace(&mut self,p:Project,path:Option<PathBuf>,stamp:Option<FileStamp>){
  self.project=p;self.path=path;self.stamp=stamp;self.revision=0;self.saved_revision=0;self.next_revision=1;self.undo.clear();self.redo.clear();self.gesture=None;self.camera.fit=true;self.textures.clear();self.mode=Mode::Setup;self.time=0.;self.playing=false;self.skin=self.project.scene.default_skin.clone();self.anim=self.project.scene.animations.first().map(|a|a.id.clone());self.selection=self.project.scene.bones.first().map(|b|Selection::Bone(b.id.clone())).unwrap_or(Selection::None);self.reconcile();self.say("",false);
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
   Reply::Open(Ok((p,path,stamp)))=>self.replace(p,path,stamp),
   Reply::Save(Ok((path,stamp,rev)))=>{self.path=Some(path);self.stamp=Some(stamp);self.saved_revision=rev;self.say(tr("Project saved"),false);if let Some(p)=self.after_save.take(){self.do_pending(ctx,p)}},
   Reply::Import(Ok((name,t,bone_or_slot,alt)))=>{
    if alt{let Some(slot)=bone_or_slot else{return};let mut result=None;if self.edit(true,|p|{result=Some(p.add_alternate(&slot,name,t)?);Ok(())}){if let Some(a)=result{self.set_selection(Selection::Attachment(a));}}}
    else{let bone=bone_or_slot.or_else(||self.project.scene.bones.first().map(|b|b.id.clone()));if let Some(bone)=bone{let (w,h)=(t.width as f32,t.height as f32);let m=self.rig.by_id.get(&bone).map(|&i|self.pose.world[i]).unwrap_or(glam::Affine2::IDENTITY);
       let center=if m.translation.length()<0.001{GVec::new(self.project.scene.canvas.width as f32*0.5,self.project.scene.canvas.height as f32*0.5)}else{m.translation};
       let tr=Transform::from_affine(m.inverse()*glam::Affine2::from_translation(center-GVec::new(w*0.5,h*0.5))).unwrap_or(Transform::at(-w*0.5,-h*0.5,0.));let mut result=None;if self.edit(true,|p|{result=Some(p.add_image(name,&bone,t,tr,true)?);Ok(())}) {if let Some((s,_))=result{self.set_selection(Selection::Slot(s));self.tree=Tree::Slots;}}}}
   },
   Reply::Export(Ok(s))=>self.say(s,false),
   Reply::Refresh(Ok((p,r,i)))=>{let info=format!("{} {} · {} {}{}",r.updated,tr("updated"),r.added,tr("added"),if r.missing.is_empty(){String::new()}else{format!(" · {} {}",r.missing.len(),tr("missing; retained"))});self.edit(true,|old|{*old=p;Ok(())});let mut detail=info;if !r.resized.is_empty(){detail.push_str(&format!(" · {}: {}",tr("Resized textures"),r.resized.join(", ")));self.selected_link=i;}if !r.moved.is_empty(){detail.push_str(&format!(" · {}: {}",tr("Crop origin changed; rig anchor retained"),r.moved.join(", ")));}self.say(detail,!r.resized.is_empty()||!r.missing.is_empty()||!r.moved.is_empty());},
   Reply::Open(Err(e))|Reply::Import(Err(e))|Reply::Export(Err(e))|Reply::Refresh(Err(e))|Reply::Save(Err(e))=>{self.after_save=None;self.say(e,true)}
  }}
 }
 pub fn save(&mut self,ctx:&Context,as_new:bool){
  self.finish_gesture();let p=self.project.clone();let path=self.path.clone();let stamp=self.stamp;let rev=self.revision;
  self.worker(ctx,"Save project",move||{
   let file=if !as_new{path.clone()}else{None};let file=match file{Some(f)=>f,None=>{let Some(f)=rfd::FileDialog::new().set_file_name(format!("{}.ply",safe_name(&p.name))).add_filter("Ply project",&["ply"]).save_file()else{return Reply::Cancelled};if f.extension().is_none(){f.with_extension("ply")}else{f}}};
   let expected=if path.as_ref()==Some(&file){stamp}else{None};let out=document::save(&file,&p,expected).map(|s|(file,s,rev));Reply::Save(out)
  })
 }
 pub fn save_to_path(&mut self,ctx:&Context,mut file:PathBuf){
  if file.extension().is_none(){file=file.with_extension("ply")}let p=self.project.clone();let rev=self.revision;
  let expected=if self.path.as_ref()==Some(&file){self.stamp}else{None};
  self.worker(ctx,"Save project",move||Reply::Save(document::save(&file,&p,expected).map(|s|(file,s,rev))));
 }
 pub fn export_to_path(&mut self,ctx:&Context,dest:PathBuf,kind:u8){
  let p=self.project.clone();let anim=self.anim.clone();let fps=self.fps;let skin=self.skin.clone();
  if kind==2&&anim.is_none(){self.say(tr("Choose an animation first"),true);return}
  self.worker(ctx,"Export",move||Reply::Export(match kind{0=>document::export_runtime(&dest,&p).map(|p|format!("Exported {}",p.display())),1=>document::export_atlas(&dest,&p).map(|_|format!("Exported {}",dest.display())),_=>document::export_sequence(&dest,&p,anim.as_deref().unwrap(),fps,skin.as_deref()).map(|n|format!("Exported {n} frames to {}",dest.display()))}));
 }
 pub fn import_image(&mut self,ctx:&Context,alt:bool){
  let selected=if alt{self.selected_slot()}else{self.selected_bone()};
  if alt&&selected.is_none(){self.say(tr("Select a slot first"),true);return}
  self.worker(ctx,"Import image",move||{
   let Some(path)=rfd::FileDialog::new().add_filter("Images",&["png","jpg","jpeg"]).pick_file()else{return Reply::Cancelled};
   let name=path.file_stem().and_then(|s|s.to_str()).unwrap_or("Image").to_owned();
   Reply::Import(Texture::from_file(&path).map(|t|(name,t,selected,alt)))
  });
 }
 pub fn export(&mut self,ctx:&Context,kind:u8){
  let p=self.project.clone();let anim=self.anim.clone();let fps=self.fps;let skin=self.skin.clone();
  if kind==2&&anim.is_none(){self.say(tr("Choose an animation first"),true);return}
  self.worker(ctx,"Export",move||{
   let Some(folder)=rfd::FileDialog::new().pick_folder()else{return Reply::Cancelled};
   let suffix=match kind{0=>"runtime",1=>"atlas",_=>"sequence"};let base=format!("{}-{suffix}",safe_name(&p.name));let mut dest=folder.join(&base);for i in 2..1000{if !dest.exists(){break}dest=folder.join(format!("{base}-{i}"))}
   let result=match kind{0=>document::export_runtime(&dest,&p).map(|p|format!("Exported {}",p.display())),1=>document::export_atlas(&dest,&p).map(|_|format!("Exported {}",dest.display())),_=>document::export_sequence(&dest,&p,anim.as_deref().unwrap(),fps,skin.as_deref()).map(|n|format!("Exported {n} frames to {}",dest.display()))};Reply::Export(result)
  });
 }
 pub fn refresh_link(&mut self,ctx:&Context,i:usize,resize:bool){
  let mut p=self.project.clone();self.worker(ctx,"Refresh Smock link",move||Reply::Refresh(document::refresh_smock(&mut p,i,resize).map(|r|(p,r,i))))
 }
 pub fn open_smock(&mut self,i:usize){
  let Some(src)=self.project.links.get(i).and_then(|l|l.source_project.clone())else{self.say(tr("No Smock source linked"),true);return};
  if !src.is_file(){self.say(format!("{}: {}",tr("Smock source missing"),src.display()),true);return}
  let exe=if cfg!(windows){"smock.exe"}else{"smock"};let mut candidates=vec![];
  if let Some(paths)=std::env::var_os("PATH"){candidates.extend(std::env::split_paths(&paths).filter(|p|p.is_absolute()).map(|p|p.join(exe)));}
  if let Some(h)=std::env::var_os("HOME"){candidates.push(PathBuf::from(h).join(".local/bin").join(exe))}
  if let Some(h)=std::env::var_os("LOCALAPPDATA"){candidates.push(PathBuf::from(h).join("Programs/Smock").join(exe))}
  if let Some(p)=candidates.into_iter().find(|p|p.is_file()){match std::process::Command::new(p).arg(&src).spawn(){Ok(mut child)=>{let _=std::thread::spawn(move||{let _=child.wait();});self.say(tr("Opened in Smock"),false)},Err(e)=>self.say(format!("{e} · {}",src.display()),true)}}else{self.say(format!("{}: {}",tr("Smock not found"),src.display()),true)}
 }
 pub fn delete(&mut self){
  let selected=self.selection.clone();
  if self.mode==Mode::Animate{if let Some(k)=self.key.take(){if let Some(id)=self.anim.clone(){self.edit(false,|p|{let a=p.scene.animation_mut(&id).ok_or("No animation")?;let t=a.tracks.get_mut(k.track).ok_or("No track")?;if k.key<t.keys.len(){t.keys.remove(k.key);}Ok(())});return}}}
  match selected{
   Selection::Bone(id)=>{if self.edit(true,|p|p.delete_bone(&id)){self.selection=Selection::None}}
   Selection::Slot(id)=>{if self.edit(true,|p|p.delete_slot(&id)){self.selection=Selection::None}}
   Selection::Ik(id)=>{self.edit(true,|p|{p.scene.constraints.retain(|c|c.id!=id);Ok(())});self.selection=Selection::None;}
   Selection::Skin(id)=>{self.edit(true,|p|{p.scene.skins.retain(|s|s.id!=id);if p.scene.default_skin.as_deref()==Some(&id){p.scene.default_skin=None;}Ok(())});self.skin=self.project.scene.default_skin.clone();self.reconcile();}
   Selection::Event(i)=>{if let Some(aid)=self.anim.clone(){self.edit(false,|p|{let a=p.scene.animation_mut(&aid).ok_or("No animation")?;if i<a.events.len(){a.events.remove(i);}Ok(())});self.selection=Selection::None}}
   _=>{}
  }
 }
 fn keys(&mut self,ctx:&Context){
  if self.dialog.is_some()||ctx.egui_wants_keyboard_input()||self.busy(){return}
  let key=|k|ctx.input(|i|i.key_pressed(k));let mods=ctx.input(|i|i.modifiers);
  if mods.command&&key(egui::Key::Z){if mods.shift{self.redo()}else{self.undo()}}else if mods.command&&key(egui::Key::Y){self.redo()}
  if mods.command&&key(egui::Key::S){self.save(ctx,mods.shift)}
  if mods.command&&key(egui::Key::O){self.perform_pending(ctx,Pending::Open)}
  if mods.command&&key(egui::Key::N){self.perform_pending(ctx,Pending::New)}
  if !mods.command{
   if key(egui::Key::Space)&&self.mode==Mode::Animate&&self.anim.is_some(){self.playing=!self.playing;self.frame_time=Instant::now();}
   for (k,t) in [(egui::Key::V,Tool::Select),(egui::Key::B,Tool::Bone),(egui::Key::G,Tool::Move),(egui::Key::R,Tool::Rotate),(egui::Key::A,Tool::Attachment),(egui::Key::M,Tool::Mesh),(egui::Key::H,Tool::Pan)]{if key(k){self.tool=t}}
   if key(egui::Key::F){self.camera.fit=true}
   if key(egui::Key::K){self.key_pose()}
   if key(egui::Key::Delete){self.delete()}
   if key(egui::Key::F1){self.dialog=Some(Dialog::Help)}
   if key(egui::Key::F11){let full=ctx.input(|i|i.viewport().fullscreen.unwrap_or(false));ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(!full));}
  }
 }
 fn tick(&mut self,ctx:&Context){
  if self.playing&&self.mode==Mode::Animate{
   let dt=self.frame_time.elapsed().as_secs_f32().min(0.1);self.frame_time=Instant::now();let prev=self.time;
   if let Some(a)=self.current_animation(){let duration=a.duration;let looping=a.looping;let mut next=prev+dt;
    if next>duration{if looping{next=next.rem_euclid(duration)}else{next=duration;self.playing=false;}}
    let event=self.current_animation().and_then(|a|crossed_events(a,prev,next,looping).last().map(|e|format!("{} · {}",e.name,e.value)));self.time=next;self.pose_dirty=true;if let Some(e)=event{self.say(e,false)}
   }else{self.playing=false}ctx.request_repaint_after(Duration::from_millis(16));
  }else{self.frame_time=Instant::now()}
  self.ensure_pose();
 }
 fn prepare_textures(&mut self,ctx:&Context){
  if !std::mem::take(&mut self.texture_dirty){return}
  let names:Vec<_>=self.draw.items.iter().filter(|d|self.project.scene.slots[d.slot].visible).map(|d|self.project.scene.attachments[d.attachment].texture.clone()).collect();
  for n in names{let Some(t)=self.project.textures.get(&n)else{continue};if self.textures.get(&n).is_some_and(|(b,_)|Arc::ptr_eq(b,&t.png)){continue}
   match t.decode(){Ok(img)=>{let h=ctx.load_texture(&n,egui::ColorImage::from_rgba_unmultiplied([img.width()as usize,img.height()as usize],img.as_raw()),egui::TextureOptions::LINEAR);self.textures.insert(n,(t.png.clone(),h));},Err(e)=>self.say(e,true)}
  }
 }
 fn header(&mut self,ui:&mut Ui,ctx:&Context){
  let t=theme();ui.horizontal(|ui|{
   let menu=icon(ui,icons::MENU,false,34.,tr("File menu"),"");
   popup(&menu,310.,|ui|{
    for (label,key,ico,action) in [(tr("New project"),"Ctrl+N",icons::NEW,Pending::New),(tr("Open project or Smock manifest"),"Ctrl+O",icons::FOLDER,Pending::Open),(tr("Open sample"),"",icons::FIGURE,Pending::Demo)]{
      if menu_row(ui,label,key,Some(ico)).clicked(){ui.close();self.perform_pending(ctx,action);}
    }
    rule(ui);
    if menu_row(ui,tr("Save project"),"Ctrl+S",Some(icons::SAVE)).clicked(){ui.close();self.save(ctx,false)}
    if menu_row(ui,tr("Save As"),"Ctrl+Shift+S",Some(icons::COPY)).clicked(){ui.close();self.save(ctx,true)}
    if menu_row(ui,tr("Import image"),"",Some(icons::IMAGE)).clicked(){ui.close();self.import_image(ctx,false)}
    rule(ui);for (label,kind)in [(tr("Export runtime"),0),(tr("Export texture atlas"),1),(tr("Export animation sequence"),2)]{if menu_row(ui,label,"",Some(icons::EXPORT)).clicked(){ui.close();self.export(ctx,kind)}}
    rule(ui);if menu_row(ui,tr("File path…"),"",Some(icons::FOLDER)).clicked(){ui.close();self.draft_value.clear();self.path_action=0;self.dialog=Some(Dialog::FilePath);}
    if menu_row(ui,tr("Keyboard shortcuts"),"F1",Some(icons::KEYBOARD)).clicked(){ui.close();self.dialog=Some(Dialog::Help)}
   });
   let title=format!("{}{}",self.project.name,if self.dirty(){" •"}else{""});
   let max=(ui.available_width()*0.22).clamp(75.,220.);
   let(r,drag)=ui.allocate_exact_size(vec2(max,34.),egui::Sense::click_and_drag());
   if drag.drag_started(){ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);}
   if drag.double_clicked(){let max=ctx.input(|i|i.viewport().maximized.unwrap_or(false));ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!max));}
   ui.painter().with_clip_rect(r).text(r.left_center()+vec2(4.,0.),egui::Align2::LEFT_CENTER,title,bold(14.),t.text);
   ui.add_enabled_ui(!self.undo.is_empty(),|ui|if icon(ui,icons::UNDO,false,32.,tr("Undo"),"Ctrl+Z").clicked(){self.undo()});
   ui.add_enabled_ui(!self.redo.is_empty(),|ui|if icon(ui,icons::REDO,false,32.,tr("Redo"),"Ctrl+Shift+Z").clicked(){self.redo()});
   if icon(ui,icons::SAVE,false,30.,tr("Save project"),"Ctrl+S").clicked(){self.save(ctx,false)}
   if ui.available_width()>430.&&icon(ui,icons::IMAGE,false,30.,tr("Import image"),"").clicked(){self.import_image(ctx,false)}
   if let Some(m)=segment(ui,tr("Setup"),tr("Animate"),self.mode==Mode::Animate){self.set_mode(if m{Mode::Animate}else{Mode::Setup})}
   ui.with_layout(Layout::right_to_left(Align::Center),|ui|{
    if icon(ui,icons::X,false,32.,tr("Close"),"").clicked(){self.perform_pending(ctx,Pending::Quit)}
    let max=ctx.input(|i|i.viewport().maximized.unwrap_or(false));if icon(ui,icons::MAXIMIZE,false,29.,tr("Maximize"),"").clicked(){ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!max));}
    if icon(ui,icons::MINUS,false,27.,tr("Minimize"),"").clicked(){ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));}
    if ui.available_width()>42.&&icon(ui,if self.dark{icons::SUN}else{icons::MOON},false,28.,tr("Theme"),"").clicked(){self.dark=!self.dark;apply(ctx,self.dark)}
    if ui.available_width()>32.&&icon(ui,icons::LANGUAGES,false,28.,tr("Language"),"").clicked(){self.vi=!self.vi;i18n::set_vi(self.vi)}
   });
  });
 }
 fn rail(&mut self,ui:&mut Ui){
  let size=if ui.available_height()<360.{(ui.available_height()/11.).clamp(23.,32.)}else{36.};if size<36.{ui.spacing_mut().item_spacing.y=1.;}
  for (t,i,n,k)in [(Tool::Select,icons::POINTER,tr("Select"),"V"),(Tool::Bone,icons::BONE,tr("Draw bone"),"B"),(Tool::Move,icons::MOVE,tr("Move"),"G"),(Tool::Rotate,icons::ROTATE,tr("Rotate"),"R"),(Tool::Attachment,icons::IMAGE,tr("Attachment"),"A"),(Tool::Mesh,icons::MESH,tr("Mesh vertices"),"M"),(Tool::Pan,icons::HAND,tr("Pan"),"H")]{if icon(ui,i,self.tool==t,size,n,k).clicked(){self.tool=t}}
  rule(ui);if icon(ui,icons::FIT,false,size,tr("Fit artwork"),"F").clicked(){self.camera.fit=true}
  if icon(ui,icons::EYE,self.show_bones,size,tr("Show bones"),"").clicked(){self.show_bones=!self.show_bones}
  if icon(ui,icons::GRID,self.show_grid,size,tr("Show grid"),"").clicked(){self.show_grid=!self.show_grid}
 }
 fn dialog(&mut self,ctx:&Context){
  let Some(d)=self.dialog.clone()else{return};let mut close=false;
  let name=match d{Dialog::Confirm(_)=>tr("Unsaved changes"),Dialog::Animation=>tr("New animation"),Dialog::Ik=>tr("Two-bone IK"),Dialog::Event=>tr("New event"),Dialog::Help=>tr("Keyboard shortcuts"),Dialog::FilePath=>tr("File path…"),Dialog::RefreshResize(_)=>tr("Accept resized textures?")};
  let t=theme();
  let w=egui::Modal::new(egui::Id::unique("ply-dialog")).frame(egui::Frame::new().fill(t.panel).corner_radius(14).stroke(egui::Stroke::new(1.,t.line)).inner_margin(18).shadow(shadow())).backdrop_color(Color32::from_black_alpha(if self.dark{100}else{45}));
  let resp=w.show(ctx,|ui|{
   ui.set_width(350f32.min((ctx.content_rect().width()-72.).max(240.)));
   ui.horizontal(|ui|{ui.label(egui::RichText::new(name).font(bold(17.)).color(t.text));ui.with_layout(Layout::right_to_left(Align::Center),|ui|{if icon(ui,icons::X,false,28.,tr("Cancel"),"Esc").clicked(){close=true;}});});
   rule(ui);
   match d{
    Dialog::Confirm(a)=>{note(ui,tr("Save changes before continuing?"));ui.horizontal(|ui|{if button(ui,tr("Save"),true).clicked(){self.after_save=Some(a.clone());self.save(ctx,false);close=true}if button(ui,tr("Discard"),false).clicked(){self.do_pending(ctx,a.clone());close=true}if button(ui,tr("Cancel"),false).clicked(){close=true}});}
    Dialog::Animation=>{ui.label(tr("Name"));ui.text_edit_singleline(&mut self.draft_name);ui.horizontal(|ui|{ui.label(tr("Duration (s)"));ui.add(egui::DragValue::new(&mut self.draft_duration).range(0.01..=3600.).speed(0.1));});if button(ui,tr("Create"),true).clicked(){let name=self.draft_name.trim().to_owned();let d=self.draft_duration;let mut id=None;if self.edit(true,|p|{id=Some(p.add_animation(if name.is_empty(){"Animation"}else{&name},d)?);Ok(())}){self.anim=id;self.mode=Mode::Animate;self.time=0.;self.pose_dirty=true;close=true}}}
    Dialog::Ik=>{note(ui,tr("Select a connected upper and lower bone, and an independent target."));let mut opts=vec![(None,tr("Choose bone").to_owned())];opts.extend(self.project.scene.bones.iter().map(|b|(Some(b.id.clone()),b.name.clone())));
     for(label,id,v)in [(tr("Upper"),"ik-u",&mut self.draft_upper),(tr("Lower"),"ik-l",&mut self.draft_lower),(tr("Target"),"ik-t",&mut self.draft_target)]{ui.horizontal(|ui|{ui.label(label);combo(ui,id,v,&opts,190.);});}
     if button(ui,tr("Create IK"),true).clicked(){if let (Some(u),Some(l),Some(t))=(self.draft_upper.clone(),self.draft_lower.clone(),self.draft_target.clone()){let mut id=None;if self.edit(true,|p|{id=Some(p.add_ik(&u,&l,&t)?);Ok(())}){self.selection=Selection::Ik(id.unwrap());self.tree=Tree::Ik;close=true}}else{self.say(tr("Choose all three bones"),true)}}}
    Dialog::Event=>{ui.label(tr("Name"));ui.text_edit_singleline(&mut self.draft_name);ui.label(tr("Value"));ui.text_edit_singleline(&mut self.draft_value);if button(ui,tr("Add event"),true).clicked(){if let Some(a)=self.anim.clone(){let name=self.draft_name.trim().to_owned();let value=self.draft_value.clone();let time=self.time;if name.is_empty(){self.say(tr("Event needs a name"),true)}else if self.edit(true,|p|{let a=p.scene.animation_mut(&a).ok_or("No animation")?;a.events.push(Event{time,name,value});a.events.sort_by(|a,b|a.time.total_cmp(&b.time));Ok(())}){close=true}}}}
    Dialog::RefreshResize(i)=>{note(ui,tr("Resized images replace texture pixels but keep existing geometry and weights. Crop-origin changes retain the current rig anchor."));if button(ui,tr("Accept resized textures"),true).clicked(){self.refresh_link(ctx,i,true);close=true}}
    Dialog::FilePath=>{let choices=[(0,tr("Open project or Smock manifest").into()),(1,tr("Save As").into()),(2,tr("Export runtime").into()),(3,tr("Export texture atlas").into()),(4,tr("Export animation sequence").into())];combo(ui,"path-action",&mut self.path_action,&choices,280.);note(ui,tr("Enter a local file path or new export folder."));let r=ui.text_edit_singleline(&mut self.draft_value);if button(ui,tr("Continue"),true).clicked()||(r.lost_focus()&&ctx.input(|i|i.key_pressed(egui::Key::Enter))){let path=PathBuf::from(self.draft_value.trim());if !path.as_os_str().is_empty(){let action=self.path_action;close=true;self.dialog=None;match action{0=>{self.perform_pending(ctx,Pending::OpenAt(path));if self.dialog.is_some(){close=false;}},1=>self.save_to_path(ctx,path),k=>self.export_to_path(ctx,path,k-2)}}}}
    Dialog::Help=>{for(k,v)in [("Ctrl+N",tr("New project")),("Ctrl+O",tr("Open project or Smock manifest")),("Ctrl+S",tr("Save project")),("Ctrl+Z",tr("Undo")),("Ctrl+Shift+Z",tr("Redo")),("V / B / G / R",tr("Select / Bone / Move / Rotate")),("A / M / H",tr("Attachment / Mesh / Pan")),("F",tr("Fit canvas")),("K",tr("Key pose")),("Space",tr("Play / pause")),("Delete",tr("Delete selection")),("F11",tr("Fullscreen"))]{ui.horizontal(|ui|{ui.label(egui::RichText::new(k).font(bold(12.)).color(theme().dim));ui.label(v);});}}
   }
   if self.bad&&!self.status.is_empty(){ui.label(egui::RichText::new(&self.status).color(theme().bad).size(12.));}
  });
  if close||resp.should_close(){self.dialog=None}
 }
}
fn safe_name(s:&str)->String{let n=s.chars().map(|c|if c.is_alphanumeric()||c=='-'||c=='_'{c}else{'-'}).take(64).collect::<String>();if n.is_empty(){"ply".into()}else{n}}
impl eframe::App for Editor{
 fn ui(&mut self,ui:&mut Ui,_:&mut eframe::Frame){
  let ctx=ui.ctx().clone();self.poll(&ctx);if ctx.input(|i|i.viewport().close_requested())&&!self.quit{ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);if self.busy(){self.say(tr("Wait for the active file operation to finish."),true);}else{self.perform_pending(&ctx,Pending::Quit);}}
  self.keys(&ctx);self.tick(&ctx);self.prepare_textures(&ctx);
  let full=ui.max_rect();ui.painter().rect_filled(full,0.,theme().table);
  let h=full.height();let w=full.width();let top=44.;let rail=46.;let side=264f32.min((w*0.36).max(210.));let th=self.timeline_h.min(if h<720.&&self.timeline_h==220.{h*0.32}else{self.timeline_h}).clamp(138.,(h-180.).max(138.));let main_bottom=full.bottom()-th-5.;
  let head=Rect::from_min_max(full.min,pos2(full.right(),full.top()+top));
  let body=Rect::from_min_max(pos2(full.left()+rail,head.bottom()),pos2(full.right()-side,main_bottom));
  let tools=Rect::from_min_max(pos2(full.left(),head.bottom()),pos2(full.left()+rail,main_bottom));
  let right=Rect::from_min_max(pos2(body.right(),body.top()),pos2(full.right(),body.bottom()));
  let timeline=Rect::from_min_max(pos2(full.left(),main_bottom+5.),full.max);
  let t=theme();for r in [head,tools,right,timeline]{ui.painter().rect_filled(r,0.,t.panel);}
  ui.painter().line_segment([pos2(full.left(),head.bottom()),pos2(full.right(),head.bottom())],egui::Stroke::new(1.,t.line));
  ui.painter().line_segment([pos2(body.right(),body.top()),pos2(body.right(),body.bottom())],egui::Stroke::new(1.,t.line));
  let busy=self.busy();
  {let mut child=child(ui,"header",head.shrink2(vec2(7.,4.)));if busy{child.disable();}self.header(&mut child,&ctx);}
  {let mut child=child(ui,"rail",tools.shrink2(vec2(5.,7.)));if busy{child.disable();}self.rail(&mut child);}
  {let mut child=child(ui,"canvas",body);if busy{child.disable();}canvas::show(self,&mut child,body);}
  {let mut child=child(ui,"inspector",right.shrink2(vec2(10.,7.)));if busy{child.disable();}inspector::show(self,&mut child,right.shrink2(vec2(10.,7.)),&ctx);}
  let grip=Rect::from_min_max(pos2(full.left(),main_bottom),pos2(full.right(),main_bottom+5.));
  let r=ui.interact(grip,egui::Id::unique("timeline-divider"),egui::Sense::drag());ui.painter().rect_filled(grip,0.,if r.hovered(){t.hover}else{t.line});
  if r.dragged(){self.timeline_h=(self.timeline_h-r.drag_delta().y).clamp(138.,(h-180.).max(138.));ctx.request_repaint();}if r.double_clicked(){self.timeline_h=220.;}
  {let mut child=child(ui,"timeline",timeline.shrink2(vec2(7.,4.)));if busy{child.disable();}timeline::show(self,&mut child,timeline.shrink2(vec2(7.,4.)),&ctx);}
  if ctx.input(|i|i.pointer.any_released())&&self.canvas_drag.is_none()&&self.timeline_drag.is_none(){self.finish_gesture();}
  if let Some(w)=&self.worker{let label=tr(w.label);ui.painter().text(pos2(full.right()-side-12.,head.bottom()+12.),egui::Align2::RIGHT_TOP,label,font(12.),t.dim);}
  self.dialog(&ctx);
  let title=format!("{}{} – Ply",self.project.name,if self.dirty(){" •"}else{""});if title!=self.last_title{ctx.send_viewport_cmd(egui::ViewportCommand::Title(title.clone()));self.last_title=title;}
 }
}
pub fn run(open:Option<PathBuf>,dark:bool,vi:bool)->Result<()>{
 let v=egui::ViewportBuilder::default().with_app_id("ply").with_title("Ply").with_inner_size([1360.,850.]).with_min_inner_size([820.,560.]).with_decorations(false).with_drag_and_drop(true);
 let o=eframe::NativeOptions{viewport:v,renderer:eframe::Renderer::Glow,multisampling:0,persist_window:false,centered:true,..Default::default()};
 eframe::run_native("Ply",o,Box::new(move|cc|Ok(Box::new(Editor::new(cc,open,dark,vi))))).map_err(|e|e.to_string())
}
