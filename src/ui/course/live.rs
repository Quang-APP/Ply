//! Lightweight, read-only observation of actual editor state. Structural
//! fingerprints are recomputed only after a committed edit; playback/scrub
//! checks inspect only the current playhead. No project clone or idle timer.
use super::super::editor::{Editor,Mode,Tree,Tool};
use ply::model::{Property,Id,Runtime,Animation,Mesh,Interpolation};
use std::{collections::{BTreeMap,BTreeSet},hash::{Hash,Hasher,DefaultHasher}};

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Focus { Canvas, Inspector, Timeline, Header }
pub fn focus(id:&str)->Focus{if id=="artist-contact"{return Focus::Inspector}if super::packed::exercise(id).is_some(){return Focus::Timeline}match id{
 "parts"|"bind"|"skin"|"mesh"|"weights"|"smock"|"swap"|"skinset"|"path"|"clip"|"transform"|"reuse"|"closedpath"|"smock-refresh"|"mesh-create"|"mesh-outline"|"weight-paint"|"skin-create"|"path-clip-create"|"slot-motion"=>Focus::Inspector,
 "walk"|"keys"|"curve"|"timing"|"idle"|"flight"|"event"|"deform"|"transition"|"layer"|"additive"|"sheet-edit"|"sheet-focus"|"mix-create"=>Focus::Timeline,
 "export"|"outputs"|"workspace-preferences"|"image-import"=>Focus::Header,_=>Focus::Canvas,
}}
fn hash_f(h:&mut DefaultHasher,v:f32){v.to_bits().hash(h)}
fn signature(e:&Editor,id:&str)->u64{signature_scene(&e.project.scene,id)}
fn signature_scene(p:&Runtime,id:&str)->u64{
 let mut h=DefaultHasher::new();
 match id{
  "parts"=>{let specific=p.slots.iter().any(|s|s.name=="front-thigh");for s in p.slots.iter().filter(|s|!specific||s.name=="front-thigh"){s.id.hash(&mut h);s.visible.hash(&mut h)}},
  "skin"=>{for s in &p.skins{s.id.hash(&mut h);s.slots.hash(&mut h)}}
  "fk" if p.bones.iter().any(|b|b.name=="upper-back-arm")=>{if let Some(b)=p.bones.iter().find(|b|b.name=="upper-back-arm"){b.id.hash(&mut h);hash_f(&mut h,b.rest.rotation);}},
  "fk"|"ik"=>{for b in &p.bones{if id=="fk"||p.constraints.iter().any(|c|c.target==b.id){b.id.hash(&mut h);if id=="fk"{hash_f(&mut h,b.rest.rotation)}else{hash_f(&mut h,b.rest.x);hash_f(&mut h,b.rest.y);}}}for a in &p.animations{for t in &a.tracks{if (id=="fk"&&t.property==Property::Rotation)||(id=="ik"&&matches!(t.property,Property::X|Property::Y)&&p.constraints.iter().any(|c|c.target==t.bone)){t.bone.hash(&mut h);t.property.hash(&mut h);for k in &t.keys{hash_f(&mut h,k.time);hash_f(&mut h,k.value)}}}}}
  "keys"|"idle"|"curve"|"timing"=>for a in &p.animations{a.id.hash(&mut h);for t in &a.tracks{t.bone.hash(&mut h);t.property.hash(&mut h);for k in &t.keys{if id!="curve"{hash_f(&mut h,k.time)}if matches!(id,"keys"|"idle"){hash_f(&mut h,k.value)}if id=="curve"{(k.interpolation as u8).hash(&mut h);for v in k.curve{hash_f(&mut h,v)}}}}},
  _=>{}
 }
 h.finish()
}
fn count(e:&Editor,id:&str)->usize{let p=&e.project.scene;match id{
 "pivot"|"parent"=>p.bones.len(),
 "mesh"=>p.attachments.iter().filter(|a|a.mesh.is_some()).count(),
 "event"=>p.animations.iter().map(|a|a.events.len()).sum(),
 "curve"|"timing"=>p.animations.iter().flat_map(|a|&a.tracks).map(|t|t.keys.len()).sum(),_=>0
}}
fn loop_matches(e:&Editor)->bool{e.current_animation().is_some_and(loop_matches_animation)}
fn loop_matches_animation(a:&Animation)->bool{
 a.looping&&!a.tracks.is_empty()&&a.tracks.iter().any(|t|t.keys.first().is_some_and(|first|t.keys.len()>=3&&t.keys[1..t.keys.len()-1].iter().any(|middle|(middle.value-first.value).abs()>0.002)))&&a.tracks.iter().all(|t|{
  let (Some(first),Some(last))=(t.keys.first(),t.keys.last())else{return true};
  if t.keys.len()==1{return true}
  first.time.abs()<0.04&&(last.time-a.duration).abs()<0.04&&(last.value-first.value).abs()<0.002
 })
}
// The legacy lesson ID "flight" is retained for saved Learn progress.
// The current exercise observes a non-looping mechanical action in three
// sequential beats; evidence cannot be assembled from different clips.
#[derive(Default)]
struct ActionProgress{clip:Option<Id>,phase:u8}
fn marker(a:&Animation,name:&str)->Option<f32>{
 a.events.iter().find(|e|e.name.eq_ignore_ascii_case(name)).map(|e|e.time)
}
fn reach_action(a:&Animation)->bool{
 a.name=="Reach action"&&!a.looping&&marker(a,"contact").is_some()&&marker(a,"recover").is_some()
}
impl ActionProgress{
 fn alien_update(&mut self,a:Option<&Animation>,time:f32){
  let Some(a)=a.filter(|a|a.id=="anim-jump"&&!a.looping)else{self.clip=None;self.phase=0;return};
  if self.clip.as_ref()!=Some(&a.id){self.clip=Some(a.id.clone());self.phase=0;}
  match self.phase{0 if time<=0.12=>self.phase=1,1 if (time-0.33).abs()<=0.055=>self.phase=2,2 if time>=0.60=>self.phase=3,_=>{}}
 }
 fn update(&mut self,a:Option<&Animation>,time:f32,mechanical:bool){
  let Some(a)=a.filter(|a|if mechanical{reach_action(a)}else{!a.looping})else{self.clip=None;self.phase=0;return};
  if self.clip.as_ref()!=Some(&a.id){self.clip=Some(a.id.clone());self.phase=0;}
  let hit=marker(a,"contact").unwrap_or(a.duration*0.5);
  let recover=marker(a,"recover").unwrap_or(a.duration*0.85);
  let tolerance=(a.duration*0.035).clamp(0.035,0.075);
  match self.phase{
   0 if time<=hit*0.72=>self.phase=1,
   1 if (time-hit).abs()<=tolerance=>self.phase=2,
   2 if time>=recover-tolerance=>self.phase=3,_=>{}
  }
 }
}
struct EventGoal{clip:Id,time:f32,required:Option<&'static str>,baseline:BTreeSet<(String,u32,String)>}
fn event_key(ev:&ply::model::Event)->(String,u32,String){(ev.name.clone(),ev.time.to_bits(),ev.value.clone())}
impl EventGoal{
 fn new(scene:&Runtime)->Option<Self>{
  let a=scene.animations.iter().find(|a|reach_action(a))?;
  Some(Self{clip:a.id.clone(),time:marker(a,"contact")?,required:None,baseline:a.events.iter().map(event_key).collect()})
 }
 fn alien(scene:&Runtime)->Option<Self>{
  let a=scene.animation("anim-jump")?;Some(Self{clip:a.id.clone(),time:0.60,required:Some("landing_fx"),baseline:a.events.iter().map(event_key).collect()})
 }
 fn added(&self,scene:&Runtime)->bool{
  scene.animations.iter().find(|a|a.id==self.clip).is_some_and(|a|a.events.len()>self.baseline.len()&&a.events.iter().any(|ev|(ev.time-self.time).abs()<=0.05&&!self.baseline.contains(&event_key(ev))&&self.required.is_none_or(|name|ev.name==name)))
 }
}
#[derive(Clone)]
struct JointGoal { start:glam::Vec2, end:glam::Vec2, parent:Id }
impl JointGoal {
 fn matches(&self,parent:Option<&Id>,start:glam::Vec2,end:glam::Vec2)->bool{
  parent==Some(&self.parent)&&start.distance(self.start)<=22.&&end.distance(self.end)<=22.
 }
}
fn joint_goal(e:&Editor,id:&str,fixture:bool)->Option<JointGoal>{
 if !fixture||!e.project.name.starts_with("Mechanical arm"){return None}
 let (parent,start,end)=match id{
  "pivot"=>("Base",[210.,330.],[390.,240.]),
  "parent"=>("Upper arm",[390.,240.],[580.,290.]),_=>return None
 };
 let parent=e.project.scene.bones.iter().find(|b|b.name==parent)?.id.clone();
 Some(JointGoal{start:glam::Vec2::from_array(start),end:glam::Vec2::from_array(end),parent})
}
// Artist-specific gates target meaningful source parts rather than unrelated edits.
fn artist_body(p:&Runtime)->Option<&Mesh>{p.attachments.iter().find(|a|a.name=="body")?.mesh.as_ref()}
fn body_split(old:&Mesh,new:&Mesh)->bool{
 new.vertices.len()==old.vertices.len()+1&&new.triangles.len()==old.triangles.len()+6&&
 new.vertices[..old.vertices.len()]==old.vertices&&new.vertices.last().is_some_and(|v|!v.weights.is_empty()&&(v.weights.iter().map(|w|w.weight).sum::<f32>()-1.).abs()<0.001)
}
fn artist_rotation<'a>(p:&Runtime,a:&'a Animation,bone:&str)->Option<&'a ply::model::Track>{let id=&p.bones.iter().find(|b|b.name==bone)?.id;a.tracks.iter().find(|t|&t.bone==id&&t.property==Property::Rotation)}
fn artist_three_keys(p:&Runtime,a:&Animation,bone:&str)->bool{
 (a.duration-2.).abs()<0.05&&artist_rotation(p,a,bone).is_some_and(|t|{
  t.keys.len()>=3&&t.keys.iter().any(|k|k.time.abs()<0.04)&&t.keys.iter().any(|k|(k.time-1.).abs()<0.08&&(k.value-t.keys[0].value).abs()>0.02)&&t.keys.iter().any(|k|(k.time-2.).abs()<0.04)
 })
}
fn sparse_phase(p:&Runtime,a:Option<&Animation>,bone:&str,name:&str,looping:bool)->u8{
 let Some(a)=a.filter(|a|a.name==name&&(a.duration-2.).abs()<0.05) else{return 0};
 let Some(t)=artist_rotation(p,a,bone)else{return 1};
 let Some(first)=t.keys.iter().find(|k|k.time.abs()<0.04)else{return 1};
 if !t.keys.iter().any(|k|(k.time-1.).abs()<0.08&&(k.value-first.value).abs()>0.02){return 2}
 if !t.keys.iter().any(|k|(k.time-2.).abs()<0.04&&(!looping||(k.value-first.value).abs()<0.01)){return 3}
 if looping&&(!a.looping||!loop_matches_animation(a)){return 4}5
}
fn timing_ready(p:&Runtime,a:&Animation)->bool{
 let Some(t)=artist_rotation(p,a,"upper-back-arm")else{return false};
 let Some(b)=p.bones.iter().find(|b|b.name=="upper-back-arm")else{return false};
 a.name=="Arm timing practice"&&t.keys.len()==3&&t.keys[0].time.abs()<0.025&&(t.keys[2].time-2.).abs()<0.025&&
 (t.keys[1].time-1.2).abs()<0.12&&(t.keys[0].value-b.rest.rotation).abs()<0.002&&(t.keys[1].value-b.rest.rotation-0.26).abs()<0.002&&(t.keys[2].value-b.rest.rotation).abs()<0.002
}
fn artist_curve(p:&Runtime,a:&Animation)->bool{a.name=="Arm timing practice"&&artist_rotation(p,a,"upper-back-arm").is_some_and(|t|t.keys.iter().any(|k|k.interpolation==Interpolation::Bezier))}
fn deform_practice_ready(scene:&Runtime,a:&Animation,mesh_name:&str)->bool{
 if a.name!="Deform practice"||(a.duration-2.).abs()>0.02{return false}
 let Some(att)=scene.attachments.iter().find(|v|v.name==mesh_name)else{return false};
 let Some(t)=a.deform_tracks.iter().find(|t|t.attachment==att.id)else{return false};
 let zero=|v:&[f32;2]|v[0].abs()<0.001&&v[1].abs()<0.001;
 t.keys.len()==3&&t.keys[0].time.abs()<0.03&&(t.keys[1].time-1.).abs()<0.07&&(t.keys[2].time-2.).abs()<0.03&&
 t.keys[0].value.iter().all(zero)&&t.keys[2].value.iter().all(zero)&&t.keys[1].value.iter().any(|v|v[0].abs().max(v[1].abs())>0.5)
}
fn artist_weight_pair(v:&ply::model::Vertex)->bool{v.weights.len()==2&&v.weights.iter().all(|w|matches!(w.bone.as_str(),"b3"|"b4")&&w.weight>0.0001)}
pub struct Live{
 doc:u64,revision:u64,initial:u64,sig:u64,number:usize,now_number:usize,
 export:u64,bindings:BTreeMap<Id,Id>,changed_bindings:usize,known_bones:BTreeSet<Id>,goal:Option<JointGoal>,
 zoom:f32,pan:egui::Vec2,camera_moved:bool,fit_seen:bool,setup:bool,animate:bool,
 low:bool,high:bool,authored_deform:bool,changed:bool,graph:bool,weight:Option<(Id,usize,u64)>,
 strike:ActionProgress,mechanical:bool,artist:bool,mesh_goal:Option<Mesh>,event_goal:Option<EventGoal>,event_seen:bool,advanced:super::advanced::Advanced,specific_phase:u8,workshop:super::workshop::State,packed:super::packed::State,pub passed:bool,
}
impl Live {
 pub fn new(e:&Editor,id:&str,fixture:bool)->Self{
  let (doc,revision,export)=e.course_stamp();let sig=signature(e,id);let n=count(e,id);
  let mechanical=fixture&&e.project.name.starts_with("Mechanical arm ·");
  let artist=fixture&&super::practice::PRIVATE_ART&&(e.project.name.starts_with("Alien ·")||e.project.name.starts_with("Owl ·"));
  Self{doc,revision,initial:sig,sig,number:n,now_number:n,export,
   bindings:if id=="bind"{e.project.scene.slots.iter().map(|s|(s.id.clone(),s.bone.clone())).collect()}else{BTreeMap::new()},changed_bindings:0,known_bones:if matches!(id,"pivot"|"parent"){e.project.scene.bones.iter().map(|b|b.id.clone()).collect()}else{BTreeSet::new()},goal:joint_goal(e,id,fixture),
   zoom:e.camera.zoom,pan:e.camera.pan,camera_moved:false,fit_seen:false,setup:e.mode==Mode::Setup,animate:e.mode==Mode::Animate,
   low:false,high:false,authored_deform:false,changed:false,graph:false,weight:None,
   strike:ActionProgress::default(),mechanical,artist,mesh_goal:if artist&&id=="mesh"{artist_body(&e.project.scene).cloned()}else{None},
   event_goal:if id=="event"&&artist{EventGoal::alien(&e.project.scene)}else if mechanical&&id=="event"{EventGoal::new(&e.project.scene)}else{None},event_seen:false,advanced:super::advanced::Advanced::new(e,id),specific_phase:0,workshop:super::workshop::State::new(e,id),packed:super::packed::State::default(),passed:false}
 }
 #[cfg(test)]
 pub(super) fn completed_for_test()->Self{
  Self{doc:1,revision:1,initial:0,sig:1,number:0,now_number:1,export:0,bindings:BTreeMap::new(),changed_bindings:0,known_bones:BTreeSet::new(),goal:None,
   zoom:1.,pan:egui::Vec2::ZERO,camera_moved:false,fit_seen:false,setup:true,animate:false,low:false,high:false,authored_deform:false,
   changed:true,graph:false,weight:None,strike:ActionProgress::default(),mechanical:false,artist:false,mesh_goal:None,event_goal:None,event_seen:false,advanced:super::advanced::Advanced::default(),specific_phase:0,workshop:super::workshop::State::default(),packed:super::packed::State::default(),passed:true}
 }
 pub fn phase(&self,id:&str)->u8{if super::packed::exercise(id).is_some(){return self.packed.phase()}if super::workshop::is_workshop(id){return self.workshop.phase()}match id{
  "view"=>if !self.camera_moved{0}else if !self.fit_seen{1}else if !self.animate{2}else{3},
  "parts"=>u8::from(self.changed),
  "pivot"|"parent"=>u8::from(self.now_number>self.number),
  "walk"=>u8::from(self.low),
  "deform"=>if !self.low{0}else if !self.high{1}else if !self.authored_deform{2}else{3},
  "flight"=>self.strike.phase,
  "keys"|"idle"|"curve" if self.artist=>self.specific_phase,
  _=>self.advanced.phase()
 }}
 pub fn mechanical_fixture(&self)->bool{self.mechanical}
 pub fn guide(&self)->Option<(glam::Vec2,glam::Vec2)>{if self.passed{None}else{self.workshop.guide().or_else(||self.goal.as_ref().map(|g|(g.start,g.end)))}}
 pub fn rebind_doc(&mut self,e:&Editor){self.doc=e.course_stamp().0;}
 pub fn same_doc(&self,e:&Editor)->bool{self.doc==e.course_stamp().0}
 pub fn update(&mut self,e:&Editor,id:&str){
  if !self.same_doc(e)||e.canvas_drag.is_some()||e.timeline_drag.is_some()||e.course_edit_in_progress(){return}
  if super::packed::exercise(id).is_some(){self.passed=self.packed.update(e,id);return}
  if super::workshop::is_workshop(id){self.passed=self.workshop.update(e,id);return}
  if super::advanced::is_advanced(id){self.passed=self.advanced.update(e,id);return}
  let (_,rev,export)=e.course_stamp();
  if self.revision!=rev{
   self.revision=rev;self.sig=signature(e,id);self.now_number=count(e,id);
   if id=="bind"{self.changed_bindings=e.project.scene.slots.iter().filter(|s|self.bindings.get(&s.id).is_some_and(|b|b!=&s.bone)).count();}
   if self.sig!=self.initial{self.changed=true;}
   if let Some(goal)=&self.event_goal{self.event_seen=goal.added(&e.project.scene);}
  }
  self.setup|=e.mode==Mode::Setup;self.animate|=e.mode==Mode::Animate;
  if !e.camera.auto_fit&&((e.camera.zoom-self.zoom).abs()>0.015||(e.camera.pan-self.pan).length()>4.){self.camera_moved=true;}
  if self.camera_moved&&e.camera.auto_fit{self.fit_seen=true;}
  let clip=e.current_animation();let fraction=e.time/e.duration().max(0.01);
  let eligible=match id{
   "deform" if !self.artist=>clip.is_some_and(|a|a.name=="Wind"),
   "walk"=>clip.is_some_and(|a|a.name.split_whitespace().any(|n|n.eq_ignore_ascii_case("walk"))),
   _=>clip.is_some()
  };
  if e.mode==Mode::Animate&&eligible{
   if self.artist&&id=="deform"{
    if !e.pose_dirty{
     if clip.is_some_and(|a|a.id=="anim-left"){self.low=true;}
     if self.low&&clip.is_some_and(|a|a.id=="anim-right"){self.high=true;}
    }
   }else{self.low|=fraction<0.25;self.high|=fraction>0.70;}
  }
  if id=="deform"&&self.low&&self.high{
    self.authored_deform=e.current_animation().is_some_and(|a|deform_practice_ready(&e.project.scene,a,if self.artist{"body"}else{"Ribbon art"}));
   }
   if id=="flight"&&e.mode==Mode::Animate&&!e.pose_dirty{if self.artist{self.strike.alien_update(clip,e.time)}else{self.strike.update(clip,e.time,self.mechanical);}}
  self.graph=e.graph;
  if self.artist{self.specific_phase=match id{"keys"=>sparse_phase(&e.project.scene,clip,"upper-back-arm","Arm study",false),"idle"=>sparse_phase(&e.project.scene,clip,"tail-feathers","Tail idle",true),"curve"=>u8::from(clip.is_some_and(|a|artist_curve(&e.project.scene,a))),_=>self.specific_phase};}
  let selected=if matches!(id,"pivot"|"parent"){e.selected_bone().and_then(|b|e.project.scene.bone(&b))}else{None};
  self.passed=match id{
   "view"=>self.camera_moved&&self.fit_seen&&self.setup&&self.animate&&e.mode==Mode::Setup,
   "parts"=>self.changed&&self.sig==self.initial,
   "smock"=>!e.project.links.is_empty()&&e.tree==Tree::Assets,
   "pivot"|"parent"=>self.now_number>self.number&&selected.is_some_and(|b|!self.known_bones.contains(&b.id)&&b.parent.is_some()&&b.length>1.&&(id=="pivot"||b.parent.as_ref().and_then(|id|e.project.scene.bone(id)).is_some_and(|p|p.parent.is_some()))&&self.goal.as_ref().is_none_or(|g|e.mode==Mode::Setup&&e.rig.by_id.get(&b.id).and_then(|&i|e.pose.world.get(i)).is_some_and(|m|g.matches(b.parent.as_ref(),m.translation,m.transform_point2(glam::Vec2::new(b.length,0.)))))),
   "bind"=>if self.mechanical{let p=&e.project.scene;[("Upper arm plate","Upper arm"),("Forearm plate","Forearm")].iter().all(|(slot,bone)|p.slots.iter().find(|s|s.name==*slot).zip(p.bones.iter().find(|b|b.name==*bone)).is_some_and(|(s,b)|s.bone==b.id))}else{self.changed_bindings>=2},
   "fk"=>self.sig!=self.initial&&(!self.artist||e.mode==Mode::Setup),
   "ik"=>self.sig!=self.initial&&!e.pose_dirty&&e.mode==Mode::Animate&&e.project.scene.constraints.iter().any(|c|{let Some(lower)=e.project.scene.bone(&c.lower)else{return false};let (Some(&li),Some(&ti))=(e.rig.by_id.get(&c.lower),e.rig.by_id.get(&c.target))else{return false};e.pose.world[li].transform_point2(glam::Vec2::new(lower.length,0.)).distance(e.pose.world[ti].translation)<4.}),
   "walk"=>self.low&&self.high,
   "flight"=>self.strike.phase==3,
   "mesh"=>if self.artist{e.mode==Mode::Setup&&e.tool==Tool::Mesh&&e.selected_attachment().and_then(|id|e.project.scene.attachment(&id)).is_some_and(|a|a.name=="body")&&self.mesh_goal.as_ref().zip(artist_body(&e.project.scene)).is_some_and(|(old,new)|body_split(old,new))}else{self.now_number>self.number&&e.tool==Tool::Mesh},
   "weights"=>self.weight_changed(e),
   "deform"=>self.low&&self.high&&self.authored_deform&&e.mode==Mode::Animate&&!e.pose_dirty&&e.time>=1.8,
   "keys"=>self.sig!=self.initial&&clip.is_some_and(|a|if self.artist{self.specific_phase==5&&artist_three_keys(&e.project.scene,a,"upper-back-arm")}else{a.tracks.iter().any(|t|t.keys.len()>=3)}),
   "curve"=>self.sig!=self.initial&&self.now_number==self.number&&self.graph&&(!self.artist||clip.is_some_and(|a|artist_curve(&e.project.scene,a))),
   "timing"=>self.sig!=self.initial&&self.now_number==self.number&&(!self.artist||clip.is_some_and(|a|timing_ready(&e.project.scene,a))),
   "idle"=>self.sig!=self.initial&&loop_matches(e)&&(!self.artist||self.specific_phase==5&&clip.is_some_and(|a|artist_three_keys(&e.project.scene,a,"tail-feathers"))),
   "event"=>if self.mechanical||self.artist{self.event_seen}else{self.now_number>self.number},
   "export"=>export!=self.export,
   "finish"=>export!=self.export&&clip.is_some(),
   _=>false
  };
 }
 fn weight_changed(&mut self,e:&Editor)->bool{
  let Some(i)=e.selected_vertex else{self.weight=None;return false};
  let Some(id)=e.selected_attachment()else{self.weight=None;return false};
  let Some(v)=e.project.scene.attachment(&id).filter(|a|!self.artist||a.name=="body").and_then(|a|a.mesh.as_ref()).and_then(|m|m.vertices.get(i))else{self.weight=None;return false};
  if self.artist&&!artist_weight_pair(v){self.weight=None;return false}
  let mut h=DefaultHasher::new();for w in &v.weights{w.bone.hash(&mut h);hash_f(&mut h,w.weight);}let sig=h.finish();
  if let Some((old_id,old_i,old_sig))=&self.weight{if old_id==&id&&*old_i==i{return *old_sig!=sig&&!v.weights.is_empty()&&(v.weights.iter().map(|w|w.weight).sum::<f32>()-1.).abs()<0.001}}
  self.weight=Some((id,i,sig));false
 }

}

#[cfg(test)]
mod tests {
 #[test]fn sparse_authoring_phases_validate_specific_clip_and_revalidate_keys(){
  use crate::ui::course::practice::{Exercise,PRIVATE_ART};
  if !PRIVATE_ART{return}
  let mut p=Exercise::AlienKeys.project().unwrap();
  let bone=p.scene.bones.iter().find(|b|b.name=="upper-back-arm").unwrap().clone();
  let id=p.add_animation("Arm study",2.).unwrap();
  assert_eq!(sparse_phase(&p.scene,p.scene.animation(&id),"upper-back-arm","Arm study",false),1);
  p.scene.animation_mut(&id).unwrap().set_key(&bone.id,Property::Rotation,0.,bone.rest.rotation).unwrap();
  assert_eq!(sparse_phase(&p.scene,p.scene.animation(&id),"upper-back-arm","Arm study",false),2);
  p.scene.animation_mut(&id).unwrap().set_key(&bone.id,Property::Rotation,1.,bone.rest.rotation+0.2).unwrap();
  assert_eq!(sparse_phase(&p.scene,p.scene.animation(&id),"upper-back-arm","Arm study",false),3);
  p.scene.animation_mut(&id).unwrap().set_key(&bone.id,Property::Rotation,2.,bone.rest.rotation).unwrap();
  assert_eq!(sparse_phase(&p.scene,p.scene.animation(&id),"upper-back-arm","Arm study",false),5);
  p.scene.animation_mut(&id).unwrap().tracks[0].keys.remove(1);
  assert_eq!(sparse_phase(&p.scene,p.scene.animation(&id),"upper-back-arm","Arm study",false),2);
 }
 #[test]fn sparse_deform_practice_requires_midpoint_and_neutral_endpoints(){
  use crate::ui::course::practice::Exercise;
  let mut p=Exercise::RibbonDeform.project().unwrap();
  let id=p.scene.attachments.iter().find(|a|a.name=="Ribbon art").unwrap().id.clone();
  let a=p.scene.animations.iter().find(|a|a.name=="Deform practice").unwrap();let aid=a.id.clone();
  assert!(!deform_practice_ready(&p.scene,a,"Ribbon art"));
  let mut values=a.deform_tracks[0].keys[0].value.as_ref().clone();values[0]=[2.,3.];
  p.scene.animation_mut(&aid).unwrap().set_deform(&id,1.,values).unwrap();p.synchronize_version();p.validate().unwrap();
  assert!(deform_practice_ready(&p.scene,p.scene.animation(&aid).unwrap(),"Ribbon art"));
  let a=p.scene.animation_mut(&aid).unwrap();let mut wrong=a.deform_tracks[0].keys[2].value.as_ref().clone();wrong[0]=[1.,1.];a.set_deform(&id,2.,wrong).unwrap();
  assert!(!deform_practice_ready(&p.scene,p.scene.animation(&aid).unwrap(),"Ribbon art"));
 }
 #[cfg(feature="private-course-art")]
 #[test]fn owl_deform_practice_preserves_original_rig_and_art(){
  use crate::ui::course::practice::Exercise;
  let old=Exercise::Owl.project().unwrap();let p=Exercise::OwlDeform.project().unwrap();
  assert_eq!(old.textures,p.textures);assert_eq!(old.scene.bones,p.scene.bones);assert_eq!(old.scene.attachments,p.scene.attachments);assert_eq!(&p.scene.animations[..old.scene.animations.len()],&old.scene.animations);
  let a=p.scene.animations.last().unwrap();assert_eq!(a.name,"Deform practice");assert_eq!(a.deform_tracks[0].keys.len(),2);
  assert!(!deform_practice_ready(&p.scene,a,"body"));
 }

 use super::*;
 use crate::ui::course::practice::Exercise;
 use ply::model::Interpolation;
 #[cfg(feature="private-course-art")]
 #[test]fn artist_tasks_require_real_source_mesh_and_target_keys(){
  let mut p=Exercise::Owl.project().unwrap();let aid=p.scene.attachments.iter().find(|a|a.name=="body").unwrap().id.clone();
  let old=artist_body(&p.scene).unwrap().clone();
  assert!(!body_split(&old,&old));assert!(artist_weight_pair(&old.vertices[3]));assert!(!artist_weight_pair(&old.vertices[2]));
  // Actual user action: split an authored source triangle, preserve all
  // original vertices, weights and artwork. Model topology must remain valid.
  p.insert_mesh_vertex(&aid,0,[1./3.,1./3.,1./3.]).unwrap();
  assert!(body_split(&old,artist_body(&p.scene).unwrap()));p.validate().unwrap();
  let mut wrong=artist_body(&p.scene).unwrap().clone();wrong.vertices[0].x+=1.;assert!(!body_split(&old,&wrong));
  let p=Exercise::Alien.project().unwrap();let jump=p.scene.animation("anim-jump").unwrap();let mut a=ActionProgress::default();
  a.alien_update(Some(jump),0.63);assert_eq!(a.phase,0);a.alien_update(Some(jump),0.1);assert_eq!(a.phase,1);a.alien_update(Some(jump),0.63);assert_eq!(a.phase,1);a.alien_update(Some(jump),0.33);assert_eq!(a.phase,2);a.alien_update(Some(jump),0.63);assert_eq!(a.phase,3);a.alien_update(p.scene.animation("anim-hit"),0.3);assert_eq!(a.phase,0);
  let mut p=Exercise::Alien.project().unwrap();let event=EventGoal::alien(&p.scene).unwrap();
  p.scene.animation_mut("anim-jump").unwrap().events.push(ply::model::Event{time:0.6,name:"wrong".into(),value:String::new()});assert!(!event.added(&p.scene));
  p.scene.animation_mut("anim-jump").unwrap().events.push(ply::model::Event{time:0.34,name:"landing_fx".into(),value:String::new()});assert!(!event.added(&p.scene));
  p.scene.animation_mut("anim-jump").unwrap().events.push(ply::model::Event{time:0.6,name:"landing_fx".into(),value:String::new()});assert!(event.added(&p.scene));
  let mut p=Exercise::AlienTiming.project().unwrap();assert!(!timing_ready(&p.scene,&p.scene.animations[0]));assert!(!artist_curve(&p.scene,&p.scene.animations[0]));
  p.scene.animations[0].tracks[0].keys[1].time=1.2;
  assert!(timing_ready(&p.scene,&p.scene.animations[0]));
  p.scene.animations[0].tracks[0].keys[1].value+=0.1;assert!(!timing_ready(&p.scene,&p.scene.animations[0]));
  p.scene.animations[0].tracks[0].keys[0].interpolation=Interpolation::Bezier;assert!(artist_curve(&p.scene,&p.scene.animations[0]));
 }
 #[test]fn signatures_ignore_unrelated_edits(){
  let mut p=Exercise::ArmDone.project().unwrap().scene;
  let fk=signature_scene(&p,"fk");p.bones[1].rest.x+=20.;
  assert_eq!(signature_scene(&p,"fk"),fk);
  p.bones[1].rest.rotation+=0.2;assert_ne!(signature_scene(&p,"fk"),fk);
  let (curve,timing)=(signature_scene(&p,"curve"),signature_scene(&p,"timing"));
  p.animations[0].tracks[0].keys[1].value+=0.2;
  assert_eq!(signature_scene(&p,"curve"),curve);assert_eq!(signature_scene(&p,"timing"),timing);
  p.animations[0].tracks[0].keys[1].interpolation=Interpolation::Step;
  assert_ne!(signature_scene(&p,"curve"),curve);assert_eq!(signature_scene(&p,"timing"),timing);
  p.animations[0].tracks[0].keys[1].time+=0.1;assert_ne!(signature_scene(&p,"timing"),timing);
 }
 #[test]fn mechanical_beats_require_load_contact_and_recovery_on_same_clip(){
  let p=Exercise::ArmAction.project().unwrap();let a=&p.scene.animations[0];
  let mut g=ActionProgress::default();
  g.update(Some(a),1.7,true);assert_eq!(g.phase,0);
  g.update(Some(a),0.18,true);assert_eq!(g.phase,1);
  g.update(Some(a),1.7,true);assert_eq!(g.phase,1);
  g.update(Some(a),1.,true);assert_eq!(g.phase,2);
  g.update(Some(a),1.7,true);assert_eq!(g.phase,3);
  let other=Exercise::ArmDone.project().unwrap();g.update(Some(&other.scene.animations[0]),1.24,true);assert_eq!(g.phase,0);
  g.update(Some(a),1.,true);assert_eq!(g.phase,0);
 }
 #[test]fn mechanical_event_requires_new_contact_cue(){
  let mut p=Exercise::ArmAction.project().unwrap();let g=EventGoal::new(&p.scene).unwrap();
  assert!(!g.added(&p.scene));
  p.scene.animations[0].events.push(ply::model::Event{time:0.3,name:"wrong".into(),value:String::new()});
  assert!(!g.added(&p.scene));
  p.scene.animations[0].events.push(ply::model::Event{time:1.0,name:"contact_fx".into(),value:String::new()});
  assert!(g.added(&p.scene));
 }
 #[test]fn fixture_joint_rejects_wrong_parent_origin_and_tip(){
  let goal=JointGoal{start:glam::Vec2::new(210.,330.),end:glam::Vec2::new(390.,240.),parent:"base".into()};
  assert!(goal.matches(Some(&goal.parent),goal.start+glam::Vec2::new(8.,-5.),goal.end));
  assert!(!goal.matches(Some(&goal.parent),goal.start+glam::Vec2::new(55.,0.),goal.end));
  assert!(!goal.matches(Some(&goal.parent),goal.start,goal.end+glam::Vec2::new(0.,70.)));
  assert!(!goal.matches(Some(&"root".into()),goal.start,goal.end));
 }
 #[test]fn actual_target_and_loop_checks(){
  let mut p=Exercise::Courier.project().unwrap().scene;
  let id=p.constraints[0].target.clone();
  let k=signature_scene(&p,"ik");
  p.bones.iter_mut().find(|b|b.id==id).unwrap().rest.rotation+=1.;
  assert_eq!(signature_scene(&p,"ik"),k);
  p.bones.iter_mut().find(|b|b.id==id).unwrap().rest.x+=10.;
  assert_ne!(signature_scene(&p,"ik"),k);
  let mut p=Exercise::ArmDone.project().unwrap().scene;let a=&mut p.animations[0];
  assert!(loop_matches_animation(a));let mut still=a.clone();for t in &mut still.tracks{let first=t.keys[0].value;for k in &mut t.keys{k.value=first;}}assert!(!loop_matches_animation(&still));a.tracks[0].keys.last_mut().unwrap().value+=0.1;
  assert!(!loop_matches_animation(a));
 }
}
