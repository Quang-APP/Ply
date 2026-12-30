//! Lesson checks for the real advanced editor. No editor writes, no timer,
//! no per-frame fixture generation, and no validation based only on a click.
//! Structural checks inspect the small relevant scope; the visible pose must
//! have been evaluated before a gate advances.
use super::super::editor::{Editor,Mode,Tree};
use ply::{model::{Animation,Id,Property,Runtime},mixing::{MixMode,MixPreset,MixSource}};
use glam::Vec2;

pub fn is_advanced(id:&str)->bool{matches!(id,"skin"|"reuse"|"swap"|"transition"|"layer"|"additive"|"skinset"|"path"|"closedpath"|"clip"|"transform")}
#[derive(Default)]
pub struct Advanced{
 phase:u8,texture_count:usize,attachment:Option<(Id,String)>,tip:Option<Vec2>,polygon:Vec<[f32;2]>,revision:u64,
}
fn close(v:f32,target:f32,tol:f32)->bool{(v-target).abs()<=tol}
fn active_pose(e:&Editor,bone:&str)->Option<Vec2>{e.rig.by_id.get(bone).and_then(|&i|e.pose.world.get(i)).map(|m|m.translation)}
fn path_tip(p:&Runtime)->Option<&str>{p.path_constraints.iter().find(|c|matches!(c.id.as_str(),"path-main"|"vine-path"))?.followers.last().map(|f|f.bone.as_str())}
fn polygon_area(p:&[[f32;2]])->f32{if p.len()<3{return 0.}p.iter().zip(p.iter().cycle().skip(1)).map(|(a,b)|a[0]*b[1]-a[1]*b[0]).sum::<f32>().abs()*0.5}
fn named_attachment<'a>(p:&'a Runtime,name:&str)->Option<&'a str>{p.attachments.iter().find(|a|a.name==name).map(|a|a.id.as_str())}
fn swap_phase(p:&Runtime,a:&Animation)->u8{
 if a.name=="Wink practice"{
  let Some(slot)=p.slots.iter().find(|s|s.name=="L_eye-closed")else{return 0};
  let Some(closed)=named_attachment(p,"L_eye-closed")else{return 0};
  let Some(tr)=a.attachment_tracks.iter().find(|t|t.slot==slot.id)else{return 0};
  let key=|time,value:Option<&str>|tr.keys.iter().any(|k|close(k.time,time,0.055)&&k.value.as_deref()==value);
  return if !key(0.,None){0}else if !key(0.5,Some(closed)){1}else if !key(0.7,None){2}else{3}
 }
 if a.name!="Blink practice"{return 0}
 let (Some(base),Some(blink))=(named_attachment(p,"Helmet"),named_attachment(p,"Helmet blink"))else{return 0};
 let Some(slot)=p.slots.iter().find(|s|s.name=="Helmet")else{return 0};
 let Some(tr)=a.attachment_tracks.iter().find(|t|t.slot==slot.id)else{return 0};
 let key=|time,attachment:&str|tr.keys.iter().any(|k|close(k.time,time,0.055)&&k.value.as_deref()==Some(attachment));
 if !key(0.,base){0}else if !key(0.5,blink){1}else if !key(0.7,base){2}else{3}
}
fn transition_ready(p:&Runtime,m:&MixPreset)->bool{
 m.name=="Transition practice"&&m.layers.len()==2&&m.layers[1].mode==MixMode::Override&&
 p.animations.iter().find(|a|matches!(a.name.as_str(),"Wave"|"jump")).is_some_and(|a|m.layers[1].references(&a.id))&&
 close(m.layers[1].start,1.,0.02)&&close(m.layers[1].fade_in,0.5,0.06)&&m.layers[1].gain(1.25,m.duration)>0.1&&m.layers[1].gain(1.25,m.duration)<0.9
}
fn layer_ready(p:&Runtime,m:&MixPreset)->bool{
 m.name=="Layer practice"&&m.layers.len()==2&&m.layers[1].mode==MixMode::Override&&
 p.animations.iter().find(|a|matches!(a.name.as_str(),"Wave"|"Arm gesture practice")).is_some_and(|a|m.layers[1].references(&a.id))&&
 p.animations.iter().find(|a|matches!(a.name.as_str(),"Walk"|"run")).is_some_and(|a|m.layers[0].references(&a.id))&&
 p.bones.iter().find(|b|matches!(b.name.as_str(),"Arm.R"|"upper-back-arm")).is_some_and(|b|m.layers[1].mask.as_ref().is_some_and(|ids|ids.len()==1&&ids[0]==b.id))&&close(m.layers[1].weight,0.5,0.055)
}
fn additive_ready(m:&MixPreset)->bool{
 m.name=="Direction practice"&&(m.layers.len()==2&&!matches!(&m.layers[1].source,MixSource::Directional{points,..} if points.iter().any(|p|p.animation=="anim-center"))||m.layers.len()==3&&
 m.layers[0].references("anim-idle")&&m.layers[2].references("anim-blink")&&
 matches!(&m.layers[1].source,MixSource::Directional{points,..} if points.len()==5&&["anim-center","anim-left","anim-right","anim-up","anim-down"].iter().all(|id|points.iter().any(|p|p.animation==*id))))&&m.layers[1].mode==MixMode::Additive&&close(m.layers[1].weight,0.5,0.055)&&
 matches!(&m.layers[1].source,MixSource::Directional{points,x,y} if points.len()>=2&&x.abs().max(y.abs())>=0.3)
}
fn clip_changed(p:&Runtime,old:&[[f32;2]])->bool{
 p.clipping.iter().find(|c|c.id=="inspection-clip").is_some_and(|c|c.start_slot=="scan-sheet"&&c.end_slot=="scan-sheet"&&c.polygon.len()==old.len()&&
 c.polygon.iter().zip(old).any(|(a,b)|Vec2::from_array(*a).distance(Vec2::from_array(*b))>=8.)&&polygon_area(&c.polygon)<polygon_area(old)*0.99)
}
fn transform_ready(p:&Runtime)->bool{p.transform_constraints.iter().find(|c|c.id=="link-rotation").is_some_and(|c|
 (c.bone=="rotor-secondary"&&c.target=="rotor-primary"&&close(c.rotate_mix,0.5,0.06)&&close(c.offset.rotation,45f32.to_radians(),3f32.to_radians()))||
 (c.bone=="b92"&&c.target=="b91"&&close(c.rotate_mix,1.,0.02)&&close(c.offset.rotation,0.,0.02)&&close(c.translate_mix,0.,0.02)&&close(c.scale_mix,0.,0.02))
)}
fn linked_pose_matches(e:&Editor)->bool{
 let p=&e.project.scene;let Some(c)=p.transform_constraints.iter().find(|c|c.id=="link-rotation")else{return false};
 let (Some(rest),Some(&target),Some(&driven))=(p.bone(&c.bone).map(|b|b.rest.rotation),e.rig.by_id.get(&c.target),e.rig.by_id.get(&c.bone))else{return false};
 if c.bone=="b92"&&c.target=="b91"{
  let (Some(a),Some(b))=(e.pose.local.get(target),e.pose.local.get(driven))else{return false};
  return ((a.rotation-b.rotation+std::f32::consts::PI).rem_euclid(std::f32::consts::TAU)-std::f32::consts::PI).abs()<0.024
 }
 let heading=|i:usize|e.pose.world.get(i).map(|m|m.matrix2.x_axis.y.atan2(m.matrix2.x_axis.x));
 let (Some(target),Some(actual))=(heading(target),heading(driven))else{return false};
 let predicted=ply::model::angle_mix(rest,target+c.offset.rotation,c.rotate_mix);
 ((actual-predicted+std::f32::consts::PI).rem_euclid(std::f32::consts::TAU)-std::f32::consts::PI).abs()<0.02
}
fn driver_key(p:&Runtime,a:&Animation,end:bool)->bool{let (time,value)=if end{(a.duration,1.12)}else{(0.,0.12)};matches!(a.id.as_str(),"sort-cycle"|"orbit")&&p.path_constraints.iter().find(|c|matches!(c.id.as_str(),"carrier-loop"|"coin-orbit")).and_then(|c|c.driver.as_ref()).is_some_and(|driver|a.tracks.iter().any(|t|t.bone==*driver&&t.property==Property::X&&t.keys.iter().any(|k|close(k.time,time,0.04)&&close(k.value,value,0.015))))}

fn driver_loop(p:&Runtime,a:&Animation)->bool{if !driver_key(p,a,false)||!driver_key(p,a,true){return false}let Some(driver)=p.path_constraints.iter().find(|c|matches!(c.id.as_str(),"carrier-loop"|"coin-orbit")).and_then(|c|c.driver.as_ref())else{return false};let Some(t)=a.tracks.iter().find(|t|t.bone==*driver&&t.property==Property::X)else{return false};let (Some(first),Some(last))=(t.keys.first(),t.keys.last())else{return false};close(last.value-first.value,1.,0.002)}

impl Advanced{
 pub fn new(e:&Editor,id:&str)->Self{
  if !is_advanced(id){return Self::default()}
  let p=&e.project.scene;let (_,revision,_)=e.course_stamp();
  // Course starts immediately after replace(), before the next frame has
  // evaluated the new pose. Evaluate rest only once on this explicit launch.
  let baseline_bone=match id{"path"=>path_tip(p),"closedpath"|"reuse"=>Some(if p.path_constraints.iter().any(|c|c.id=="coin-orbit"){"coin-1"}else{"carrier-00"}),_=>None};
  let tip=baseline_bone.and_then(|b|e.rig.by_id.get(b)).and_then(|&i|e.rig.evaluate(p,None,0.,false).world.get(i).map(|m|m.translation));
  let polygon=if id=="clip"{p.clipping.iter().find(|c|c.id=="inspection-clip").map(|c|c.polygon.clone()).unwrap_or_default()}else{Vec::new()};
  Self{texture_count:e.project.textures.len(),tip,polygon,revision,..Default::default()}
 }
 pub fn phase(&self)->u8{self.phase}
 pub fn update(&mut self,e:&Editor,id:&str)->bool{
  if e.pose_dirty{return false}
  let p=&e.project.scene;let (_,rev,_)=e.course_stamp();
  let edited=rev!=self.revision;
  match id{
   "skin"=>{
    if let Some(skin)=p.skins.iter().find(|s|s.id=="full-skins/girl-spring-dress"){
     return e.mode==Mode::Setup&&e.skin.as_deref()==Some(skin.id.as_str())&&
       skin.slots.iter().filter(|(slot,a)|e.slot_attachment(slot).as_deref()==Some(a.as_str())).count()>=5
    }
    let Some(skin)=p.skins.iter().find(|s|s.name=="Ocean helmet")else{return false};
    e.skin.as_deref()==Some(skin.id.as_str())&&!skin.slots.is_empty()&&skin.slots.iter().all(|(slot,a)|e.slot_attachment(slot).as_deref()==Some(a.as_str()))
   }
   "reuse"=>{
    if self.phase==0&&e.tree==Tree::Assets{
     if let Some(a)=e.selected_attachment().and_then(|id|p.attachment(&id)){
      if a.name.starts_with("Specimen carrier")||a.name.starts_with("coin-"){
       if let Some((first,tex))=&self.attachment{if first!=&a.id&&tex==&a.texture{self.phase=1;}}else{self.attachment=Some((a.id.clone(),a.texture.clone()));}
      }
     }
    }
    self.phase>=1&&e.mode==Mode::Animate&&e.current_animation().is_some_and(|a|
    (a.id=="sort-cycle"&&e.time>=3.&&self.tip.zip(active_pose(e,"carrier-00")).is_some_and(|(x,y)|x.distance(y)>30.))||
    (a.id=="orbit"&&e.time>=1.&&e.time<=3.&&self.tip.zip(active_pose(e,"coin-1")).is_some_and(|(x,y)|x.distance(y)>30.)))&&e.project.textures.len()==self.texture_count
   }
   "swap"=>{
    self.phase=e.current_animation().filter(|_|e.mode==Mode::Animate).map_or(0,|a|swap_phase(p,a));
    edited&&self.phase==3&&(!p.animations.iter().any(|a|a.name=="Wink practice")||e.time>=0.65&&p.slots.iter().find(|s|s.name=="L_eye-closed").is_some_and(|s|e.slot_attachment(&s.id).is_none()))
   }
   "transition"=>{
    let Some(m)=e.selected_mix().filter(|_|e.mix_open&&e.mode==Mode::Animate)else{self.phase=0;return false};
    if !transition_ready(p,m){self.phase=0;return false}
    if self.phase==0{self.phase=1;}
    if self.phase==1&&close(e.time,1.25,0.09){self.phase=2;}
    edited&&self.phase==2&&e.time>=1.52&&e.time<=m.duration
   }
   "layer"=>{
    let ready=e.selected_mix().filter(|_|e.mix_open&&e.mode==Mode::Animate).is_some_and(|m|layer_ready(p,m));
    self.phase=u8::from(ready);
    edited&&ready&&e.time>=0.45&&e.time<=2.35
   }
   "additive"=>{
    let ready=e.selected_mix().filter(|_|e.mix_open&&e.mode==Mode::Animate).is_some_and(additive_ready);
    self.phase=u8::from(ready);
    edited&&ready&&e.time>=if p.animations.iter().any(|a|a.id=="anim-center"){0.5}else{0.3}
   }
   "skinset"=>{
    if let Some(set)=p.skin_sets.iter().find(|s|s.name=="Amber traveler"){
     if e.mode!=Mode::Setup||e.skin.as_deref()!=Some(set.id.as_str())||set.skins.len()<6{return false}
     let mappings=ply::mixing::skin_mappings(p,Some(&set.id));
     return mappings.iter().filter(|(slot,a)|e.slot_attachment(slot).as_deref()==Some(a.as_str())).count()>=5&&
      ["clothes/hoodie-orange","hair/short-red","legs/pants-green"].iter().all(|name|set.skins.iter().any(|s|s==name))
    }
    let Some(set)=p.skin_sets.iter().find(|s|s.name=="Travel gear")else{return false};
    if e.skin.as_deref()!=Some(set.id.as_str())||set.skins.len()!=2{return false}
    let good=["Ocean helmet","Moss chestplate"].iter().all(|name|p.skins.iter().any(|s|s.name==*name&&set.skins.contains(&s.id)&&s.slots.iter().all(|(slot,a)|e.slot_attachment(slot).as_deref()==Some(a.as_str()))));
    edited&&good
   }
   "path"=>{
    if !edited{self.phase=0;return false}
    if e.mode==Mode::Setup{
     if let (Some(initial),Some(now))=(self.tip,path_tip(p).and_then(|b|active_pose(e,b))){self.phase=u8::from(now.distance(initial)>=if p.path_constraints.iter().any(|c|c.id=="vine-path"){8.}else{20.});}
    }
    self.phase>=1&&e.mode==Mode::Animate&&e.current_animation().is_some_and(|a|matches!(a.id.as_str(),"current"|"sway"))&&e.time>=0.5
   }
   "closedpath"=>{
    let Some(a)=e.current_animation().filter(|_|e.mode==Mode::Animate)else{return false};
    if !edited||!driver_key(p,a,false){self.phase=0;return false}
    if self.phase==0&&close(e.time,0.,0.04)&&self.tip.zip(active_pose(e,if a.id=="orbit"{"coin-1"}else{"carrier-00"})).is_some_and(|(x,y)|x.distance(y)>if a.id=="orbit"{30.}else{70.}){self.phase=1;}
    if self.phase>=1&&driver_loop(p,a){self.phase=2;}else if self.phase==2{self.phase=1;}
    self.phase==2&&e.time>=a.duration*0.75&&e.time<a.duration-0.08
   }
   "clip"=>{
    if let Some(c)=p.clipping.iter().find(|c|c.id=="clip:903"){
     self.phase=u8::from(edited&&c.start_slot=="slot:901"&&c.end_slot=="s15"&&p.clipping.iter().any(|c|c.id=="clip:902"&&c.start_slot=="s11"&&c.end_slot=="s12"));
     return self.phase==1&&e.mode==Mode::Animate&&e.current_animation().is_some_and(|a|a.id=="animation:904")&&close(e.time,1.,0.12)&&
       ["a11","a14"].iter().all(|id|e.draw.items.iter().find(|d|p.attachments[d.attachment].id==*id).is_some_and(|d|{let(v,_,j)=d.render_geometry();!v.is_empty()&&!j.is_empty()&&v!=d.positions.as_slice()}))
    }
    edited&&e.mode==Mode::Setup&&clip_changed(p,&self.polygon)&&e.draw.items.iter().find(|d|p.attachments[d.attachment].id=="a-scan-sheet").is_some_and(|d|{
     let (v,_,j)=d.render_geometry();!v.is_empty()&&!j.is_empty()&&v!=d.positions.as_slice()
    })
   }
   "transform"=>{
    self.phase=u8::from(edited&&transform_ready(p));
    self.phase==1&&e.mode==Mode::Animate&&e.current_animation().is_some_and(|a|a.id=="sort-cycle"&&!a.tracks.iter().any(|t|t.bone=="rotor-secondary"&&t.property==Property::Rotation)||a.id=="practice-live-link"&&a.tracks.len()==1&&a.tracks[0].bone=="b91"&&!a.tracks.iter().any(|t|t.bone=="b92"))&&e.time>=0.5&&linked_pose_matches(e)
   }
   _=>false
  }
 }
}

#[cfg(test)]mod tests{
 use super::*;use crate::ui::course::practice::Exercise;
 #[cfg(feature="private-course-art")]
 #[test]fn artist_mix_and_wink_have_exact_gates(){
  let p=Exercise::OwlSwap.project().unwrap().scene;let slot=p.slots.iter().find(|s|s.name=="L_eye-closed").unwrap().id.clone();let closed=named_attachment(&p,"L_eye-closed").unwrap().to_owned();let mut a=p.animations[0].clone();
  assert_eq!(swap_phase(&p,&a),1);a.set_attachment(&slot,0.3,Some(closed.clone())).unwrap();assert_eq!(swap_phase(&p,&a),1);
  a.set_attachment(&slot,0.5,Some(closed)).unwrap();assert_eq!(swap_phase(&p,&a),2);a.set_attachment(&slot,0.7,None).unwrap();assert_eq!(swap_phase(&p,&a),3);
  let p=Exercise::OwlMix.project().unwrap().scene;let mut m=p.mixes[0].clone();assert!(!additive_ready(&m));m.layers[1].mode=MixMode::Additive;m.layers[1].weight=0.5;assert!(!additive_ready(&m));
  if let MixSource::Directional{x,..}=&mut m.layers[1].source{*x=0.7;}assert!(additive_ready(&m));m.layers.pop();assert!(!additive_ready(&m));
 }
 #[cfg(feature="private-course-art")]
 #[test]fn restored_artist_gates_reject_wrong_controls_and_accept_target_edits(){
  let p=Exercise::AlienMix.project().unwrap().scene;
  let mut m=p.mixes[0].clone();assert!(!transition_ready(&p,&m));m.layers[1].fade_in=0.5;assert!(transition_ready(&p,&m));m.layers[1].start=0.;assert!(!transition_ready(&p,&m));
  let mut m=p.mixes[1].clone();assert!(!layer_ready(&p,&m));m.layers[1].weight=0.5;m.layers[1].mask=Some(vec!["b24".into()]);assert!(layer_ready(&p,&m));m.layers[1].mask=Some(vec!["b25".into()]);assert!(!layer_ready(&p,&m));
  let p=Exercise::Coin.project().unwrap().scene;let mut a=p.animations[0].clone();assert!(!driver_key(&p,&a,false));a.set_key("orbit-driver",Property::X,0.,0.12).unwrap();assert!(driver_key(&p,&a,false));assert!(!driver_loop(&p,&a));a.set_key("orbit-driver",Property::X,4.,1.12).unwrap();assert!(driver_loop(&p,&a));a.set_key("orbit-driver",Property::X,4.,1.2).unwrap();assert!(!driver_loop(&p,&a));
  let mut p=Exercise::WindmillLink.project().unwrap().scene;assert!(!transform_ready(&p));p.transform_constraints[0].rotate_mix=1.;assert!(transform_ready(&p));
  let rig=p.validate().unwrap();let pose=rig.evaluate(&p,Some(&p.animations[0]),1.767,false);let a=pose.local[rig.by_id["b91"]].rotation;let b=pose.local[rig.by_id["b92"]].rotation;assert!(((a-b+std::f32::consts::PI).rem_euclid(std::f32::consts::TAU)-std::f32::consts::PI).abs()<0.024);
  let mut p=Exercise::Vine.project().unwrap().scene;let rig=p.validate().unwrap();let before=rig.evaluate(&p,None,0.,false);let i=rig.by_id[path_tip(&p).unwrap()];
  p.path_constraints[0].points[10]=p.path_constraints[0].points[10].moved(&rig,&before,Vec2::new(40.,0.)).unwrap();
  let rig=p.validate().unwrap();let after=rig.evaluate(&p,None,0.,false);
  assert!(after.world[i].translation.distance(before.world[i].translation)>=8.,"point drag must move actual follower");
  let mut p=Exercise::OwlClip.project().unwrap().scene;
  let check=|p:&Runtime,clipped:bool|{
   let r=p.validate().unwrap();let q=r.evaluate(p,Some(&p.animations[0]),1.,false);let mut d=ply::model::DrawList::new(p,&r,None);d.deform(p,&q);
   for (id,should_clip) in [("a11",true),("a14",clipped)]{
    let item=d.items.iter().find(|d|p.attachments[d.attachment].id==id).unwrap();let(v,_,j)=item.render_geometry();assert!(!v.is_empty()&&!j.is_empty());assert_eq!(v!=item.positions.as_slice(),should_clip,"{id}");
   }
   // Clipping must not hide unrelated body/feather artwork.
   let body=d.items.iter().find(|d|p.attachments[d.attachment].name=="body").unwrap();assert!(!body.clipped.active);
  };
  check(&p,false);p.clipping[1].end_slot="s15".into();check(&p,true);
 }
 #[test]fn advanced_checks_reject_wrong_controls(){
  let p=Exercise::CourierLab.project().unwrap().scene;
  let base=named_attachment(&p,"Helmet").unwrap().to_owned();let blink=named_attachment(&p,"Helmet blink").unwrap().to_owned();let slot=p.slots.iter().find(|s|s.name=="Helmet").unwrap().id.clone();let clip=p.animations.iter().find(|a|a.name=="Blink practice").unwrap().clone();
  assert_eq!(swap_phase(&p,&clip),0);let mut a=clip;a.set_attachment(&slot,0.,Some(base.clone())).unwrap();assert_eq!(swap_phase(&p,&a),1);
  a.set_attachment(&slot,1.3,Some(blink.clone())).unwrap();assert_eq!(swap_phase(&p,&a),1);a.set_attachment(&slot,0.5,Some(blink)).unwrap();assert_eq!(swap_phase(&p,&a),2);a.set_attachment(&slot,0.7,Some(base)).unwrap();assert_eq!(swap_phase(&p,&a),3);
  let mut m=p.mixes[0].clone();assert!(!transition_ready(&p,&m));m.layers[1].fade_in=0.5;assert!(transition_ready(&p,&m));m.layers[1].start=0.;assert!(!transition_ready(&p,&m));
  let mut m=p.mixes[1].clone();m.layers[1].weight=0.5;assert!(!layer_ready(&p,&m));m.layers[1].mask=Some(vec![p.bones.iter().find(|b|b.name=="Arm.R").unwrap().id.clone()]);assert!(layer_ready(&p,&m));
  let mut m=p.mixes[2].clone();m.layers[1].mode=MixMode::Additive;m.layers[1].weight=0.5;assert!(!additive_ready(&m));if let MixSource::Directional{x,..}=&mut m.layers[1].source{*x=0.7;}assert!(additive_ready(&m));
  let mut p=Exercise::Lumen.project().unwrap().scene;let old=p.clipping[0].polygon.clone();assert!(!clip_changed(&p,&old));p.clipping[0].polygon[0][1]-=20.;assert!(!clip_changed(&p,&old));p.clipping[0].polygon[0][1]+=40.;assert!(clip_changed(&p,&old));
  assert!(!transform_ready(&p));p.transform_constraints[0].rotate_mix=0.5;assert!(!transform_ready(&p));p.transform_constraints[0].offset.rotation=45f32.to_radians();assert!(transform_ready(&p));
  let mut a=p.animations[0].clone();assert!(!driver_key(&p,&a,false));a.set_key("transport",Property::X,0.,0.12).unwrap();assert!(driver_key(&p,&a,false));assert!(!driver_key(&p,&a,true));a.set_key("transport",Property::X,6.,1.12).unwrap();assert!(driver_loop(&p,&a));a.set_key("transport",Property::X,6.,1.13).unwrap();assert!(!driver_loop(&p,&a));
 }
}
