//! Optional composition presets. Compiled masks and indices are rebuilt on editing,
//! not every frame. All blending takes place in local channels, before constraints.
use std::collections::{HashMap, HashSet};
use glam::Vec2;
use serde::{Deserialize,Serialize};
use crate::model::*;

pub const COMPOSITION_VERSION:u32=3;
pub const MAX_MIXES:usize=256;
pub const MAX_LAYERS:usize=16;
pub const MAX_POINTS:usize=8;
const EPS:f32=1e-6;
fn one()->f32{1.}
fn yes()->bool{true}
fn valid(v:f32,lo:f32,hi:f32)->bool{v.is_finite()&&(lo..=hi).contains(&v)}
fn valid_id(v:&str)->bool{!v.is_empty()&&v.len()<=128&&!v.chars().any(char::is_control)}

#[derive(Clone,Debug,PartialEq,Serialize,Deserialize)]
pub struct SkinSet{pub id:Id,pub name:String,pub skins:Vec<Id>}
#[derive(Clone,Debug,PartialEq,Serialize,Deserialize)]
pub struct MixPreset{
 pub id:Id,pub name:String,pub duration:f32,
 #[serde(rename="loop",default="yes")]pub looping:bool,
 pub layers:Vec<MixLayer>
}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq,Serialize,Deserialize)]
#[serde(rename_all="snake_case")]
pub enum MixMode{#[default]Override,Additive}
#[derive(Clone,Debug,PartialEq,Serialize,Deserialize)]
pub struct DirectionPoint{pub animation:Id,pub x:f32,pub y:f32}
#[derive(Clone,Debug,PartialEq,Serialize,Deserialize)]
#[serde(tag="type",rename_all="snake_case")]
pub enum MixSource{
 Clip{animation:Id},
 Directional{points:Vec<DirectionPoint>,#[serde(default)]x:f32,#[serde(default)]y:f32}
}
#[derive(Clone,Debug,PartialEq,Serialize,Deserialize)]
pub struct MixLayer{
 pub source:MixSource,
 #[serde(default)]pub mode:MixMode,
 #[serde(default="one")]pub weight:f32,
 /// null = all bones; [] = no bones. Roots include their descendants.
 #[serde(default)]pub mask:Option<Vec<Id>>,
 #[serde(default)]pub start:f32,
 #[serde(default)]pub end:Option<f32>,
 #[serde(default)]pub fade_in:f32,#[serde(default)]pub fade_out:f32,
 #[serde(default="one")]pub rate:f32,#[serde(default)]pub phase:f32,
}
impl MixLayer{
 pub fn clip(animation:Id)->Self{Self{source:MixSource::Clip{animation},mode:MixMode::Override,weight:1.,mask:None,start:0.,end:None,fade_in:0.,fade_out:0.,rate:1.,phase:0.}}
 pub fn gain(&self,time:f32,duration:f32)->f32{
  let end=self.end.unwrap_or(duration);
  if time<self.start||time>end{return 0.}
  let a=if self.fade_in>0.{((time-self.start)/self.fade_in).clamp(0.,1.)}else{1.};
  let b=if self.fade_out>0.{((end-time)/self.fade_out).clamp(0.,1.)}else{1.};
  self.weight*a.min(b)
 }
 pub fn references(&self,id:&str)->bool{match &self.source{MixSource::Clip{animation}=>animation==id,MixSource::Directional{points,..}=>points.iter().any(|p|p.animation==id)}}
}
impl MixPreset{
 pub fn time(&self,time:f32,looping:bool)->f32{
  let time=if time.is_finite(){time}else{0.};
  if looping&&self.looping{time.rem_euclid(self.duration)}else{time.clamp(0.,self.duration)}
 }
}
pub fn validate(r:&Runtime,rig:&RigMap)->Result<()>{
 if r.mixes.len()>MAX_MIXES||r.skin_sets.len()>MAX_ASSETS{return Err("Composition limit exceeded.".into())}
 let anim:HashSet<&str>=r.animations.iter().map(|a|a.id.as_str()).collect();
 let skins:HashSet<&str>=r.skins.iter().map(|s|s.id.as_str()).collect();
 let mut ids=HashSet::new();
 for set in &r.skin_sets{
  if !valid_id(&set.id)||skins.contains(set.id.as_str())||!ids.insert(set.id.as_str())||set.skins.len()>MAX_LAYERS{return Err("Invalid skin set.".into())}
  let mut seen=HashSet::new();
  if set.skins.iter().any(|id|!skins.contains(id.as_str())||!seen.insert(id)){return Err("Invalid or duplicate skin set component.".into())}
 }
 if r.default_skin_set.as_ref().is_some_and(|id|!ids.contains(id.as_str())){return Err("Missing default skin set.".into())}
 ids.clear();
 for m in &r.mixes{
  if !valid_id(&m.id)||anim.contains(m.id.as_str())||!ids.insert(m.id.as_str())||!valid(m.duration,0.01,3600.)||m.layers.is_empty()||m.layers.len()>MAX_LAYERS{return Err("Invalid animation mix.".into())}
  for l in &m.layers{
   let end=l.end.unwrap_or(m.duration);
   if !valid(l.weight,0.,1.)||!valid(l.start,0.,m.duration)||!valid(end,l.start,m.duration)||end<=l.start||!valid(l.fade_in,0.,end-l.start)||!valid(l.fade_out,0.,end-l.start)||!valid(l.rate,0.,8.)||!valid(l.phase,-8.,8.){return Err("Invalid layer timing or weight.".into())}
   if let Some(mask)=&l.mask{let mut seen=HashSet::new();if mask.len()>MAX_BONES||mask.iter().any(|id|!rig.by_id.contains_key(id)||!seen.insert(id)){return Err("Invalid layer bone mask.".into())}}
   match &l.source{
    MixSource::Clip{animation}=>if !anim.contains(animation.as_str()){return Err("Layer refers to missing animation.".into())},
    MixSource::Directional{points,x,y}=>{
     if points.len()<2||points.len()>MAX_POINTS||!valid(*x,-1.,1.)||!valid(*y,-1.,1.){return Err("Invalid directional blend.".into())}
     for (i,p) in points.iter().enumerate(){
      if !anim.contains(p.animation.as_str())||!valid(p.x,-1.,1.)||!valid(p.y,-1.,1.)||points[..i].iter().any(|q|(q.x-p.x).powi(2)+(q.y-p.y).powi(2)<=EPS*EPS){return Err("Invalid or duplicate directional point.".into())}
     }
    }
   }
  }
 }
 Ok(())
}
/// Exact samples at control points; otherwise normalized inverse squared
/// distance. Smooth inside/outside the sample hull; no sudden winner changes.
pub fn directional_weights(points:&[DirectionPoint],x:f32,y:f32)->[f32;MAX_POINTS]{
 let mut out=[0.;MAX_POINTS];let mut sum=0.;
 let (x,y)=(if x.is_finite(){x.clamp(-1.,1.)}else{0.},if y.is_finite(){y.clamp(-1.,1.)}else{0.});
 for (i,p) in points.iter().take(MAX_POINTS).enumerate(){let d=(p.x-x).powi(2)+(p.y-y).powi(2);if d<=EPS*EPS{out.fill(0.);out[i]=1.;return out}out[i]=1./d;sum+=out[i];}
 if sum>0.{for w in &mut out{*w/=sum;}}
 out
}
/// A single legacy skin overrides base only. Sets stack default skin first,
/// then each selected component; last mapped attachment wins.
pub fn active_skin(r:&Runtime)->Option<&str>{r.default_skin_set.as_deref().or(r.default_skin.as_deref())}
pub fn skin_mappings(r:&Runtime,choice:Option<&str>)->HashMap<Id,Id>{
 let choice=choice.or_else(||active_skin(r));let mut out=HashMap::new();
 let mut append=|id:&str|if let Some(s)=r.skins.iter().find(|s|s.id==id){out.extend(s.slots.iter().map(|(s,a)|(s.clone(),a.clone())));};
 if let Some(id)=choice{
  if let Some(set)=r.skin_sets.iter().find(|s|s.id==id){if let Some(id)=&r.default_skin{append(id);}for id in &set.skins{append(id);}}
  else{append(id);}
 }
 out
}
#[derive(Clone,Debug)]
struct CompiledLayer{
 animations:Vec<usize>,mask:Vec<bool>,slots:Vec<bool>,attachments:Vec<bool>,all:bool,
}
#[derive(Clone,Debug)]
pub struct MixPlan{layers:Vec<CompiledLayer>,id:Id,event_order:Vec<Vec<usize>>}
impl MixPlan{
 pub fn new(r:&Runtime,rig:&RigMap,mix:&MixPreset)->Result<Self>{
  // The caller validates full scene on structural editing/load. Public callers
  // may still compile a standalone preset: check its ids and mask here.
  let anim_ids:HashMap<_,_>=r.animations.iter().enumerate().map(|(i,a)|(a.id.as_str(),i)).collect();
  let mut layers=Vec::with_capacity(mix.layers.len());
  for layer in &mix.layers{
   let animations=match &layer.source{
    MixSource::Clip{animation}=>vec![*anim_ids.get(animation.as_str()).ok_or("Missing layer clip")?],
    MixSource::Directional{points,..}=>points.iter().map(|p|anim_ids.get(p.animation.as_str()).copied().ok_or_else(||"Missing blend clip".to_owned())).collect::<Result<Vec<_>>>()?
   };
   let all=layer.mask.is_none();let mut mask=vec![all;r.bones.len()];
   if let Some(roots)=&layer.mask{
    for root in roots{let i=*rig.by_id.get(root).ok_or("Unknown layer mask bone")?;mask[i]=true;}
    for i in 0..mask.len(){if let Some(p)=rig.parent[i]{mask[i]|=mask[p];}}
   }
   let slots=r.slots.iter().map(|s|mask[rig.by_id[&s.bone]]).collect::<Vec<_>>();
   let attachments=r.attachments.iter().map(|a|slots[rig.slot_by_id[&a.slot]]).collect();
   layers.push(CompiledLayer{animations,mask,slots,attachments,all});
  }
  let event_order=r.animations.iter().map(|a|{let mut ids=(0..a.events.len()).collect::<Vec<_>>();ids.sort_by(|&i,&j|a.events[i].time.total_cmp(&a.events[j].time).then(i.cmp(&j)));ids}).collect();
  Ok(Self{layers,id:mix.id.clone(),event_order})
 }
 pub fn matches(&self,id:&str)->bool{self.id==id}
 /// Last layer marker crossed in playback, with dominant-point event routing.
 /// Seek doesn't call this; looping traverses end then start.
 pub fn last_event<'a>(&self,r:&'a Runtime,mix:&MixPreset,from:f32,to:f32,wrap:bool)->Option<(usize,&'a Event)>{
  if wrap&&to<from{self.last_event_segment(r,mix,0.,to,true).or_else(||self.last_event_segment(r,mix,from,mix.duration,false))}
  else{self.last_event_segment(r,mix,from,to,false)}
 }
 fn last_event_segment<'a>(&self,r:&'a Runtime,mix:&MixPreset,from:f32,to:f32,include_from:bool)->Option<(usize,&'a Event)>{
  let mut latest:Option<(f32,usize,&Event)>=None;
  for (li,(l,c)) in mix.layers.iter().zip(&self.layers).enumerate(){
   let end=l.end.unwrap_or(mix.duration);if l.rate<=0.||l.weight<=0.||to<l.start||from>end{continue}
   let source=match &l.source{MixSource::Clip{..}=>0,MixSource::Directional{points,x,y}=>{let ws=directional_weights(points,*x,*y);(1..points.len()).fold(0,|a,b|if ws[b]>ws[a]{b}else{a})}};
   let ai=c.animations[source];let a=&r.animations[ai];let ids=&self.event_order[ai];if ids.is_empty(){continue}
   let first=(from.max(l.start)-l.start)*l.rate/mix.duration+l.phase;
   let last=(to.min(end)-l.start)*l.rate/mix.duration+l.phase;
   let lo=if a.looping{first.floor() as i32-1}else{0};let hi=if a.looping{last.floor() as i32}else{0};
   for cycle in lo..=hi{let lo=((first-cycle as f32)*a.duration).max(0.);let hi=((last-cycle as f32)*a.duration).min(a.duration);if hi<lo{continue}
    let begin=ids.partition_point(|&i|a.events[i].time<lo-EPS);let end=ids.partition_point(|&i|a.events[i].time<=hi+EPS);
    for &i in ids[begin..end].iter().rev(){let ev=&a.events[i];let t=l.start+(cycle as f32+ev.time/a.duration-l.phase)*mix.duration/l.rate;
     if t<from-EPS||t>to+EPS||(!include_from&&t<=from+EPS)||l.gain(t,mix.duration)<=0.{continue}
     if latest.is_none_or(|(old,old_layer,_)|t>old+EPS||((t-old).abs()<=EPS&&li>=old_layer)){latest=Some((t,li,ev));}break;
    }
   }
  }latest.map(|(_,i,event)|(i,event))
 }
 /// No allocations after warm-up, except resizing if topology changes.
 pub fn evaluate_into(&self,r:&Runtime,rig:&RigMap,mix:&MixPreset,time:f32,looping:bool,p:&mut Pose,scratch:&mut MixScratch){
  rig.reset_pose(r,p);let time=mix.time(time,looping);
  for (layer,compiled) in mix.layers.iter().zip(&self.layers){
   let gain=layer.gain(time,mix.duration);if gain<=0.{continue}
   scratch.begin(r);
   let mut weights=[0.;MAX_POINTS];match &layer.source{MixSource::Clip{..}=>weights[0]=1.,MixSource::Directional{points,x,y}=>weights=directional_weights(points,*x,*y)}
   for (&index,&weight) in compiled.animations.iter().zip(&weights){
    if weight<=0.{continue}
    let a=&r.animations[index];
    // Shared normalized phase keeps differently timed directional clips in step.
    let phase=(time-layer.start)*layer.rate/mix.duration+layer.phase;
    let at=if a.looping{if phase>0.&&phase.fract().abs()<EPS&&time==mix.duration{a.duration}else{phase.rem_euclid(1.)*a.duration}}else{phase.clamp(0.,1.)*a.duration};
    for tr in &a.tracks{let i=rig.by_id[&tr.bone];if compiled.mask[i]{if let Some(v)=tr.sample_compat(at,r.imported_rig.is_some()){let k=i*5+property_index(tr.property);scratch.scalar[k].add(v,weight)}}}
    for tr in &a.color_tracks{let i=rig.slot_by_id[&tr.slot];if compiled.slots[i]{if let Some(v)=tr.sample_compat(at,r.imported_rig.is_some()){for c in 0..4{scratch.color[i][c].add(v[c],weight);}}}}
    if layer.mode==MixMode::Override{
     for tr in &a.visibility_tracks{let i=rig.slot_by_id[&tr.slot];if compiled.slots[i]{if let Some(v)=sample_discrete_compat(&tr.keys,at,r.imported_rig.is_some()){scratch.visible[i].offer(*v,weight);}}}
     for tr in &a.attachment_tracks{let i=rig.slot_by_id[&tr.slot];if compiled.slots[i]{if let Some(v)=sample_discrete_compat(&tr.keys,at,r.imported_rig.is_some()){scratch.attachment[i].offer(v.as_ref().and_then(|a|rig.attachment_by_id.get(a).copied()),weight);}}}
     if compiled.all{if let Some(order)=sample_discrete_compat(&a.draw_order_keys,at,r.imported_rig.is_some()){if weight>scratch.order_weight{scratch.order.clear();scratch.order.extend(order.iter().map(|s|rig.slot_by_id[s]));scratch.order_weight=weight;}}}
    }
    for tr in &a.deform_tracks{let i=rig.attachment_by_id[&tr.attachment];if !compiled.attachments[i]{continue}tr.sample_into_compat(at,&mut scratch.sample_deform,r.imported_rig.is_some());
     if scratch.sample_deform.is_empty(){continue}
     let d=&mut scratch.deform[i];if d.weight==0.{scratch.touched.push(i);d.values.resize(scratch.sample_deform.len(),Vec2::ZERO);d.values.fill(Vec2::ZERO);}
     for (sum,v) in d.values.iter_mut().zip(&scratch.sample_deform){*sum+=*v*weight;}d.weight+=weight;
    }
   }
   for (i,a) in scratch.scalar.iter().enumerate(){if a.weight>0.{let (b,pr)=(i/5,Property::ALL[i%5]);let base=p.local[b].get(pr);let rest=r.bones[b].rest.get(pr);p.local[b].set(pr,a.apply(base,rest,gain,layer.mode));}}
   for i in 0..r.slots.len(){
    for c in 0..4{let a=scratch.color[i][c];if a.weight>0.{p.slots[i].color[c]=a.apply(p.slots[i].color[c],r.slots[i].color[c],gain,layer.mode).clamp(0.,1.);}}
    // Discrete override switches at half layer gain; highest sample wins
    // (stable first point for equal weights), additive never changes identity.
    if gain>=0.5{if let Some(v)=scratch.visible[i].value{p.slots[i].visible=v;}if let Some(v)=scratch.attachment[i].value{p.slots[i].attachment=Some(v);}}
   }
   if gain>=0.5&&scratch.order_weight>0.{p.draw_order.clone_from(&scratch.order);}
   for &i in &scratch.touched{let a=&scratch.deform[i];let d=&mut p.deforms[i];if d.is_empty(){p.active_deforms.push(i);d.resize(a.values.len(),Vec2::ZERO);}
    for (v,sum) in d.iter_mut().zip(&a.values){*v=match layer.mode{MixMode::Override=>*v*(1.-gain*a.weight)+*sum*gain,MixMode::Additive=>*v+*sum*gain};}
   }
  }
  rig.apply_constraints(r,p);
 }
}
fn property_index(p:Property)->usize{match p{Property::X=>0,Property::Y=>1,Property::Rotation=>2,Property::ScaleX=>3,Property::ScaleY=>4}}
#[derive(Clone,Copy,Debug,Default)]
struct Accum{sum:f32,weight:f32}
impl Accum{
 fn add(&mut self,v:f32,w:f32){self.sum+=v*w;self.weight+=w}
 fn apply(self,base:f32,rest:f32,gain:f32,mode:MixMode)->f32{
  match mode{MixMode::Override=>base*(1.-self.weight*gain)+self.sum*gain,MixMode::Additive=>base+(self.sum-rest*self.weight)*gain}
 }
}
#[derive(Clone,Copy,Debug)]
struct Discrete<T:Copy>{value:Option<T>,weight:f32}
impl<T:Copy> Default for Discrete<T>{fn default()->Self{Self{value:None,weight:0.}}}
impl<T:Copy> Discrete<T>{fn offer(&mut self,value:T,weight:f32){if weight>self.weight{self.value=Some(value);self.weight=weight;}}}
#[derive(Default,Debug)]
struct DeformAccum{weight:f32,values:Vec<Vec2>}
#[derive(Default,Debug)]
pub struct MixScratch{
 scalar:Vec<Accum>,color:Vec<[Accum;4]>,visible:Vec<Discrete<bool>>,attachment:Vec<Discrete<Option<usize>>>,
 order:Vec<usize>,order_weight:f32,deform:Vec<DeformAccum>,touched:Vec<usize>,sample_deform:Vec<Vec2>,
}
impl MixScratch{fn begin(&mut self,r:&Runtime){
 self.scalar.resize(r.bones.len()*5,Accum::default());self.scalar.fill(Accum::default());
 self.color.resize(r.slots.len(),[Accum::default();4]);self.color.fill([Accum::default();4]);
 self.visible.resize(r.slots.len(),Discrete::default());self.visible.fill(Discrete::default());
 self.attachment.resize(r.slots.len(),Discrete::default());self.attachment.fill(Discrete::default());
 self.order_weight=0.;self.order.clear();
 for i in self.touched.drain(..){if let Some(a)=self.deform.get_mut(i){a.weight=0.;a.values.clear();}}
 self.deform.resize_with(r.attachments.len(),DeformAccum::default);
}}
