//! Native rig and animation model. No windowing or GPU dependency.
use glam::{Affine2, Mat2, Vec2};
use std::sync::Arc;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, HashSet};

pub const RUNTIME_SCHEMA: &str = "ply.runtime";
pub const VERSION: u32 = 1;
pub const ADVANCED_VERSION: u32 = 2;
pub use crate::mixing::COMPOSITION_VERSION;
pub const CONSTRAINT_VERSION:u32=COMPOSITION_VERSION;
/// Source-faithful imported rig inheritance, curves and ordered IK.
pub const IMPORTED_VERSION:u32=4;
pub type Result<T> = std::result::Result<T, String>;
pub type Id = String;
pub const MAX_BONES: usize = 4096;
pub const MAX_ASSETS: usize = 4096;
pub const MAX_VERTICES: usize = 200_000;
pub const MAX_DEFORM_OFFSETS:usize=MAX_VERTICES*16;
pub const MAX_KEYS: usize = 500_000;
pub const MAX_DIM: u32 = 8192;
pub(crate) const EPS: f32 = 1e-4;

fn one() -> f32 { 1.0 }
fn yes() -> bool { true }
fn white() -> [f32;4] { [1.0;4] }
pub(crate) fn default_curve() -> [f32;4] { [0.25,0.1,0.25,1.0] }
fn finite(x: f32) -> bool { x.is_finite() && x.abs() <= 1.0e7 }
fn near(x: f32,y: f32) -> bool { (x-y).abs() <= EPS.max(EPS*x.abs().max(y.abs())) }

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Canvas { pub width: u32, pub height: u32 }
impl Default for Canvas { fn default() -> Self { Self{width:768,height:768} } }

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Transform {
    #[serde(default)] pub x: f32, #[serde(default)] pub y: f32,
    #[serde(default)] pub rotation: f32,
    #[serde(default="one")] pub scale_x: f32, #[serde(default="one")] pub scale_y: f32,
}
impl Default for Transform { fn default()->Self { Self{x:0.,y:0.,rotation:0.,scale_x:1.,scale_y:1.} } }
impl Transform {
    pub fn at(x:f32,y:f32,rotation:f32)->Self { Self{x,y,rotation,..Default::default()} }
    pub fn affine(self)->Affine2 { Affine2::from_scale_angle_translation(Vec2::new(self.scale_x,self.scale_y),self.rotation,Vec2::new(self.x,self.y)) }
    pub fn valid(self)->bool { [self.x,self.y,self.rotation,self.scale_x,self.scale_y].into_iter().all(finite) && self.scale_x.abs()>=EPS && self.scale_y.abs()>=EPS }
    /// TRS decomposition, refusing a reparent operation that would discard shear.
    pub fn from_affine(m:Affine2)->Result<Self> {
        let x=m.matrix2.x_axis; let y=m.matrix2.y_axis; let sx=x.length();
        if !m.is_finite() || sx<EPS { return Err("Singular transform".into()); }
        let sy=m.matrix2.determinant()/sx;
        if sy.abs()<EPS || x.dot(y).abs()>EPS*(x.length()*y.length()).max(1.) {return Err("Reparenting would introduce shear; keep the current parent or adjust its scale.".into())}
        let t=Self{x:m.translation.x,y:m.translation.y,rotation:x.y.atan2(x.x),scale_x:sx,scale_y:sy}; if t.valid(){Ok(t)}else{Err("Invalid transform".into())}
    }
    pub fn get(self,p:Property)->f32 {match p{Property::X=>self.x,Property::Y=>self.y,Property::Rotation=>self.rotation,Property::ScaleX=>self.scale_x,Property::ScaleY=>self.scale_y}}
    pub fn set(&mut self,p:Property,v:f32) {
        let v=if finite(v){v}else{self.get(p)};
        match p{Property::X=>self.x=v,Property::Y=>self.y=v,Property::Rotation=>self.rotation=v,Property::ScaleX=>self.scale_x=scale_safe(v),Property::ScaleY=>self.scale_y=scale_safe(v)}
    }
}
fn scale_safe(x:f32)->f32 { if x.abs()<EPS { if x<0.{-EPS}else{EPS} } else { x } }

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Bone { pub id:Id, pub name:String, #[serde(default)] pub parent:Option<Id>, #[serde(default)] pub rest:Transform, pub length:f32 }
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Slot {
    pub id:Id, pub name:String, pub bone:Id,
    #[serde(default)] pub attachment:Option<Id>,
    #[serde(default="yes")] pub visible:bool,
    #[serde(default="white")] pub color:[f32;4],
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Attachment {
    pub id:Id, pub name:String, pub slot:Id, pub texture:String,
    pub width:u32, pub height:u32, #[serde(default)] pub transform:Transform,
    #[serde(default)] pub mesh:Option<Mesh>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Mesh { pub vertices:Vec<Vertex>, pub triangles:Vec<u32> }
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Vertex {
    pub x:f32, pub y:f32, pub u:f32, pub v:f32,
    #[serde(default)] pub weights:Vec<Weight>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Weight { pub bone:Id, pub weight:f32, pub x:f32, pub y:f32 }
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Skin { pub id:Id, pub name:String, #[serde(default)] pub slots:BTreeMap<Id,Id> }
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Ik {
    pub id:Id, pub name:String, pub upper:Id, pub lower:Id, pub target:Id,
    #[serde(default="one")] pub mix:f32, pub bend:i8,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all="snake_case")]
pub enum Property { X,Y,Rotation,ScaleX,ScaleY }
impl Property {
    pub const ALL:[Self;5]=[Self::X,Self::Y,Self::Rotation,Self::ScaleX,Self::ScaleY];
    pub fn label(self)->&'static str{match self{Self::X=>"X",Self::Y=>"Y",Self::Rotation=>"Rotation",Self::ScaleX=>"Scale X",Self::ScaleY=>"Scale Y"}}
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all="snake_case")]
pub enum Interpolation {#[default] Linear,Step,Bezier}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Key { pub time:f32,pub value:f32,#[serde(default)]pub interpolation:Interpolation,#[serde(default="default_curve",skip_serializing_if="curve_default")]pub curve:[f32;4] }
fn curve_default(v:&[f32;4])->bool{*v==default_curve()}
impl Key { pub fn new(time:f32,value:f32)->Self{Self{time,value,interpolation:Interpolation::Linear,curve:default_curve()}} }
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Track { pub bone:Id,pub property:Property,#[serde(default)]pub keys:Vec<Key> }
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Event {pub time:f32,pub name:String,#[serde(default)] pub value:String}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Animation {
    pub id:Id,pub name:String,pub duration:f32,
    #[serde(rename="loop",default="yes")]pub looping:bool,
    #[serde(default)]pub tracks:Vec<Track>,#[serde(default)]pub events:Vec<Event>,
    #[serde(default,skip_serializing_if="Vec::is_empty")]pub visibility_tracks:Vec<SlotTrack<bool>>,
    #[serde(default,skip_serializing_if="Vec::is_empty")]pub color_tracks:Vec<ColorTrack>,
    #[serde(default,skip_serializing_if="Vec::is_empty")]pub attachment_tracks:Vec<SlotTrack<Option<Id>>>,
    #[serde(default,skip_serializing_if="Vec::is_empty")]pub draw_order_keys:Vec<Timed<Vec<Id>>>,
    #[serde(default,skip_serializing_if="Vec::is_empty")]pub deform_tracks:Vec<DeformTrack>,
}
/// Discrete key samples hold nearest first/last, and the preceding value between keys.
#[derive(Clone,Debug,PartialEq,Serialize,Deserialize)]
pub struct Timed<T>{pub time:f32,pub value:T}
#[derive(Clone,Debug,PartialEq,Serialize,Deserialize)]
pub struct SlotTrack<T>{pub slot:Id,pub keys:Vec<Timed<T>>}
#[derive(Clone,Debug,PartialEq,Serialize,Deserialize)]
pub struct ColorKey{pub time:f32,pub value:[f32;4],#[serde(default)]pub interpolation:Interpolation,#[serde(default="default_curve",skip_serializing_if="curve_default")]pub curve:[f32;4]}
#[derive(Clone,Debug,PartialEq,Serialize,Deserialize)]
pub struct ColorTrack{pub slot:Id,pub keys:Vec<ColorKey>}
fn key_time(time:f32,duration:f32)->Result<()>{if !finite(time)||time<0.||time>duration{Err("Key is outside the animation range.".into())}else{Ok(())}}
fn key_index<T>(keys:&[T],time:f32,get:impl Fn(&T)->f32)->Option<usize>{if keys.is_empty(){return None}let time=if time.is_finite(){time}else{0.};Some(keys.partition_point(|k|get(k)<=time).saturating_sub(1))}
pub(crate) fn sample_discrete_compat<T>(keys:&[Timed<T>],time:f32,imported:bool)->Option<&T>{if imported&&keys.first().is_some_and(|k|time<k.time){None}else{sample_discrete(keys,time)}}
pub fn sample_discrete<T>(keys:&[Timed<T>],time:f32)->Option<&T>{key_index(keys,time,|k|k.time).map(|i|&keys[i].value)}
fn insert_discrete<T>(keys:&mut Vec<Timed<T>>,time:f32,value:T){
 let p=keys.partition_point(|k|k.time<time);if p<keys.len()&&(keys[p].time-time).abs()<EPS{keys[p].value=value}
 else if p>0&&(keys[p-1].time-time).abs()<EPS{keys[p-1].value=value}else{keys.insert(p,Timed{time,value})}
}
impl ColorTrack{
 pub fn sample(&self,time:f32)->Option<[f32;4]>{self.sample_compat(time,false)}
 pub fn sample_compat(&self,time:f32,imported:bool)->Option<[f32;4]>{if imported&&self.keys.first().is_some_and(|k|time<k.time){return None}let i=key_index(&self.keys,time,|k|k.time)?;let a=&self.keys[i];let Some(b)=self.keys.get(i+1)else{return Some(a.value)};if time<=a.time||!time.is_finite(){return Some(a.value)}let u=((time-a.time)/(b.time-a.time)).clamp(0.,1.);let u=match a.interpolation{Interpolation::Linear=>u,Interpolation::Step=>0.,Interpolation::Bezier=>if imported{crate::fidelity::curve_sample(a.curve,u)}else{bezier(a.curve,u)}};Some(std::array::from_fn(|i|a.value[i]+(b.value[i]-a.value[i])*u))}
}
pub fn valid_color(c:[f32;4])->bool{c.iter().all(|v|v.is_finite()&&(0.0..=1.0).contains(v))}
/// Dense attachment-local offsets; Arc preserves cheap undo snapshots and
/// allows in-place updates to a single vertex during a drag.
#[derive(Clone,Debug,PartialEq,Serialize,Deserialize)]
pub struct DeformKey{pub time:f32,pub value:Arc<Vec<[f32;2]>>,#[serde(default)]pub interpolation:Interpolation,#[serde(default="default_curve",skip_serializing_if="curve_default")]pub curve:[f32;4]}
#[derive(Clone,Debug,PartialEq,Serialize,Deserialize)]
pub struct DeformTrack{pub attachment:Id,pub keys:Vec<DeformKey>}
impl DeformTrack{
 pub fn sample_into(&self,time:f32,out:&mut Vec<Vec2>){self.sample_into_compat(time,out,false)}
 pub fn sample_into_compat(&self,time:f32,out:&mut Vec<Vec2>,imported:bool){
  out.clear();if imported&&self.keys.first().is_some_and(|k|time<k.time){return}let Some(i)=key_index(&self.keys,time,|k|k.time)else{return};let a=&self.keys[i];let next=self.keys.get(i+1);
  if let Some(b)=next.filter(|b|time>a.time&&b.value.len()==a.value.len()&&time.is_finite()){
   let u=((time-a.time)/(b.time-a.time)).clamp(0.,1.);let u=match a.interpolation{Interpolation::Linear=>u,Interpolation::Step=>0.,Interpolation::Bezier=>if imported{crate::fidelity::curve_sample(a.curve,u)}else{bezier(a.curve,u)}};
   out.extend(a.value.iter().zip(b.value.iter()).map(|(a,b)|Vec2::from_array(*a).lerp(Vec2::from_array(*b),u)));
  }else{out.extend(a.value.iter().map(|v|Vec2::from_array(*v)))}
 }
}
#[derive(Clone,Copy,Debug,PartialEq,Eq,Hash,PartialOrd,Ord)]
pub enum AdvancedProperty{Visibility,Color,Attachment,DrawOrder,Deform}
#[derive(Clone,Copy,Debug,PartialEq,Eq,Hash,PartialOrd,Ord)]
pub struct AdvancedTrackRef{pub property:AdvancedProperty,pub track:usize}
#[derive(Clone,Copy,Debug,PartialEq,Eq,Hash)]
pub struct AdvancedKeyRef{pub track:AdvancedTrackRef,pub key:usize}
impl AdvancedProperty{pub fn label(self)->&'static str{match self{Self::Visibility=>"Visibility",Self::Color=>"Tint",Self::Attachment=>"Attachment",Self::DrawOrder=>"Draw order",Self::Deform=>"Mesh deform"}}}
#[derive(Clone,Debug,PartialEq)]
pub enum AdvancedValue{Visibility(bool),Color(ColorKey),Attachment(Option<Id>),DrawOrder(Vec<Id>),Deform(DeformKey)}
#[derive(Clone,Copy,Debug,PartialEq,Eq,Hash,PartialOrd,Ord)]
pub enum TimelineTrack{Bone(usize),Advanced(AdvancedTrackRef)}
#[derive(Clone,Copy,Debug,PartialEq,Eq,Hash,PartialOrd,Ord)]
pub struct TimelineKey{pub track:TimelineTrack,pub key:usize}
fn move_timed<T>(keys:&mut Vec<T>,index:usize,time:f32,get:impl Fn(&T)->f32,set:impl Fn(&mut T,f32))->Result<usize>{
 if index>=keys.len(){return Err("Missing key".into())}
 if keys.iter().enumerate().any(|(i,k)|i!=index&&(get(k)-time).abs()<EPS){return Err("Another key already occupies this time.".into())}
 let mut key=keys.remove(index);set(&mut key,time);let i=keys.partition_point(|k|get(k)<time);keys.insert(i,key);Ok(i)
}
impl Animation {
    pub fn new(id:Id,name:String,duration:f32)->Self{Self{id,name,duration,looping:true,tracks:vec![],events:vec![],visibility_tracks:vec![],color_tracks:vec![],attachment_tracks:vec![],draw_order_keys:vec![],deform_tracks:vec![]}}
    pub fn advanced(&self)->bool{!self.visibility_tracks.is_empty()||!self.color_tracks.is_empty()||!self.attachment_tracks.is_empty()||!self.draw_order_keys.is_empty()||!self.deform_tracks.is_empty()}
    pub fn set_visibility(&mut self,slot:&str,time:f32,value:bool)->Result<()>{key_time(time,self.duration)?;let tr=if let Some(i)=self.visibility_tracks.iter().position(|t|t.slot==slot){&mut self.visibility_tracks[i]}else{self.visibility_tracks.push(SlotTrack{slot:slot.into(),keys:vec![]});self.visibility_tracks.last_mut().unwrap()};insert_discrete(&mut tr.keys,time,value);Ok(())}
    pub fn set_attachment(&mut self,slot:&str,time:f32,value:Option<Id>)->Result<()>{key_time(time,self.duration)?;let tr=if let Some(i)=self.attachment_tracks.iter().position(|t|t.slot==slot){&mut self.attachment_tracks[i]}else{self.attachment_tracks.push(SlotTrack{slot:slot.into(),keys:vec![]});self.attachment_tracks.last_mut().unwrap()};insert_discrete(&mut tr.keys,time,value);Ok(())}
    pub fn set_color(&mut self,slot:&str,time:f32,value:[f32;4])->Result<()>{key_time(time,self.duration)?;if !valid_color(value){return Err("Invalid slot color.".into())}let tr=if let Some(i)=self.color_tracks.iter().position(|t|t.slot==slot){&mut self.color_tracks[i]}else{self.color_tracks.push(ColorTrack{slot:slot.into(),keys:vec![]});self.color_tracks.last_mut().unwrap()};let p=tr.keys.partition_point(|k|k.time<time);if p<tr.keys.len()&&(tr.keys[p].time-time).abs()<EPS{tr.keys[p].value=value}else if p>0&&(tr.keys[p-1].time-time).abs()<EPS{tr.keys[p-1].value=value}else{tr.keys.insert(p,ColorKey{time,value,interpolation:Interpolation::Linear,curve:default_curve()})}Ok(())}
    pub fn set_draw_order(&mut self,time:f32,value:Vec<Id>)->Result<()>{key_time(time,self.duration)?;insert_discrete(&mut self.draw_order_keys,time,value);Ok(())}

    pub fn set_deform(&mut self,attachment:&str,time:f32,value:Vec<[f32;2]>)->Result<usize>{
     key_time(time,self.duration)?;if value.len()>MAX_VERTICES||value.iter().flatten().any(|x|!finite(*x)){return Err("Invalid mesh deform offsets.".into())}
     let tr=if let Some(i)=self.deform_tracks.iter().position(|t|t.attachment==attachment){&mut self.deform_tracks[i]}else{self.deform_tracks.push(DeformTrack{attachment:attachment.into(),keys:vec![]});self.deform_tracks.last_mut().unwrap()};
     let p=tr.keys.partition_point(|k|k.time<time);let i=if p<tr.keys.len()&&(tr.keys[p].time-time).abs()<EPS{tr.keys[p].value=Arc::new(value);p}else if p>0&&(tr.keys[p-1].time-time).abs()<EPS{tr.keys[p-1].value=Arc::new(value);p-1}else{tr.keys.insert(p,DeformKey{time,value:Arc::new(value),interpolation:Interpolation::Linear,curve:default_curve()});p};Ok(i)
    }
    pub fn advanced_tracks(&self)->impl Iterator<Item=AdvancedTrackRef>+'_{
     [(AdvancedProperty::Visibility,self.visibility_tracks.len()),(AdvancedProperty::Color,self.color_tracks.len()),(AdvancedProperty::Attachment,self.attachment_tracks.len()),(AdvancedProperty::DrawOrder,usize::from(!self.draw_order_keys.is_empty())),(AdvancedProperty::Deform,self.deform_tracks.len())].into_iter().flat_map(|(property,n)|(0..n).map(move|track|AdvancedTrackRef{property,track}))
    }
    pub fn advanced_slot(&self,t:AdvancedTrackRef)->Option<&str>{match t.property{AdvancedProperty::Visibility=>self.visibility_tracks.get(t.track).map(|v|v.slot.as_str()),AdvancedProperty::Color=>self.color_tracks.get(t.track).map(|v|v.slot.as_str()),AdvancedProperty::Attachment=>self.attachment_tracks.get(t.track).map(|v|v.slot.as_str()),AdvancedProperty::DrawOrder|AdvancedProperty::Deform=>None}}
    pub fn advanced_attachment(&self,t:AdvancedTrackRef)->Option<&str>{if t.property==AdvancedProperty::Deform{self.deform_tracks.get(t.track).map(|t|t.attachment.as_str())}else{None}}
    pub fn advanced_key_count(&self,t:AdvancedTrackRef)->usize{match t.property{AdvancedProperty::Visibility=>self.visibility_tracks.get(t.track).map_or(0,|v|v.keys.len()),AdvancedProperty::Color=>self.color_tracks.get(t.track).map_or(0,|v|v.keys.len()),AdvancedProperty::Attachment=>self.attachment_tracks.get(t.track).map_or(0,|v|v.keys.len()),AdvancedProperty::DrawOrder=>self.draw_order_keys.len(),AdvancedProperty::Deform=>self.deform_tracks.get(t.track).map_or(0,|v|v.keys.len())}}
    pub fn advanced_key_time(&self,k:AdvancedKeyRef)->Option<f32>{let i=k.track.track;let j=k.key;match k.track.property{AdvancedProperty::Visibility=>self.visibility_tracks.get(i)?.keys.get(j).map(|v|v.time),AdvancedProperty::Color=>self.color_tracks.get(i)?.keys.get(j).map(|v|v.time),AdvancedProperty::Attachment=>self.attachment_tracks.get(i)?.keys.get(j).map(|v|v.time),AdvancedProperty::DrawOrder=>self.draw_order_keys.get(j).map(|v|v.time),AdvancedProperty::Deform=>self.deform_tracks.get(i)?.keys.get(j).map(|v|v.time)}}
    pub fn advanced_key_value(&self,k:AdvancedKeyRef)->Option<AdvancedValue>{let i=k.track.track;let j=k.key;Some(match k.track.property{AdvancedProperty::Visibility=>AdvancedValue::Visibility(self.visibility_tracks.get(i)?.keys.get(j)?.value),AdvancedProperty::Color=>AdvancedValue::Color(self.color_tracks.get(i)?.keys.get(j)?.clone()),AdvancedProperty::Attachment=>AdvancedValue::Attachment(self.attachment_tracks.get(i)?.keys.get(j)?.value.clone()),AdvancedProperty::DrawOrder=>AdvancedValue::DrawOrder(self.draw_order_keys.get(j)?.value.clone()),AdvancedProperty::Deform=>AdvancedValue::Deform(self.deform_tracks.get(i)?.keys.get(j)?.clone())})}
    pub fn move_advanced_key(&mut self,k:AdvancedKeyRef,time:f32)->Result<usize>{
     key_time(time,self.duration)?;let i=k.track.track;let j=k.key;
     match k.track.property{AdvancedProperty::Visibility=>move_timed(&mut self.visibility_tracks.get_mut(i).ok_or("Missing track")?.keys,j,time,|v|v.time,|v,t|v.time=t),AdvancedProperty::Color=>move_timed(&mut self.color_tracks.get_mut(i).ok_or("Missing track")?.keys,j,time,|v|v.time,|v,t|v.time=t),AdvancedProperty::Attachment=>move_timed(&mut self.attachment_tracks.get_mut(i).ok_or("Missing track")?.keys,j,time,|v|v.time,|v,t|v.time=t),AdvancedProperty::DrawOrder=>move_timed(&mut self.draw_order_keys,j,time,|v|v.time,|v,t|v.time=t),AdvancedProperty::Deform=>move_timed(&mut self.deform_tracks.get_mut(i).ok_or("Missing track")?.keys,j,time,|v|v.time,|v,t|v.time=t)}
    }
    pub fn remove_advanced_key(&mut self,k:AdvancedKeyRef)->Result<()>{
     let i=k.track.track;let j=k.key;if j>=self.advanced_key_count(k.track){return Err("Missing key".into())}
     match k.track.property{AdvancedProperty::Visibility=>{self.visibility_tracks[i].keys.remove(j);if self.visibility_tracks[i].keys.is_empty(){self.visibility_tracks.remove(i);}},AdvancedProperty::Color=>{self.color_tracks[i].keys.remove(j);if self.color_tracks[i].keys.is_empty(){self.color_tracks.remove(i);}},AdvancedProperty::Attachment=>{self.attachment_tracks[i].keys.remove(j);if self.attachment_tracks[i].keys.is_empty(){self.attachment_tracks.remove(i);}},AdvancedProperty::DrawOrder=>{self.draw_order_keys.remove(j);},AdvancedProperty::Deform=>{self.deform_tracks[i].keys.remove(j);if self.deform_tracks[i].keys.is_empty(){self.deform_tracks.remove(i);}}}Ok(())
    }
    pub fn timeline_key_count(&self,t:TimelineTrack)->usize{match t{TimelineTrack::Bone(i)=>self.tracks.get(i).map_or(0,|t|t.keys.len()),TimelineTrack::Advanced(t)=>self.advanced_key_count(t)}}
    pub fn timeline_key_time(&self,k:TimelineKey)->Option<f32>{match k.track{TimelineTrack::Bone(i)=>self.tracks.get(i)?.keys.get(k.key).map(|k|k.time),TimelineTrack::Advanced(t)=>self.advanced_key_time(AdvancedKeyRef{track:t,key:k.key})}}
    /// All-or-nothing group retime. Collision and bounds checks run for every
    /// touched track before any key is changed. Selection indices are remapped.
    pub fn move_keys(&mut self,selection:&[TimelineKey],delta:f32)->Result<Vec<TimelineKey>>{
     if !finite(delta){return Err("Invalid key movement.".into())}
     self.retime_keys(selection,&|t|t+delta)
    }
    /// Pulls chosen keys apart or pushes them together: `anchor` stays, everything else gets `by` times as far from it.
    pub fn stretch_keys(&mut self,selection:&[TimelineKey],anchor:f32,by:f32)->Result<Vec<TimelineKey>>{
     if !finite(anchor)||!finite(by)||by<=0.{return Err("Invalid key movement.".into())}
     let end=self.duration;self.retime_keys(selection,&|t|{let n=anchor+(t-anchor)*by;if n>end&&n<end+EPS{end}else if n<0.&&n> -EPS{0.}else{n}})
    }
    fn retime_keys(&mut self,selection:&[TimelineKey],to:&dyn Fn(f32)->f32)->Result<Vec<TimelineKey>>{
     let mut groups:BTreeMap<TimelineTrack,HashSet<usize>>=BTreeMap::new();for k in selection{if self.timeline_key_time(*k).is_none(){return Err("Missing key".into())}groups.entry(k.track).or_default().insert(k.key);}
     let mut mapping=HashMap::new();
     for (&track,selected) in &groups{
      let n=self.timeline_key_count(track);let mut times=Vec::with_capacity(n);
      for i in 0..n{let old=self.timeline_key_time(TimelineKey{track,key:i}).ok_or("Missing key")?;let t=if selected.contains(&i){to(old)}else{old};key_time(t,self.duration)?;times.push((i,t));}
      times.sort_by(|a,b|a.1.total_cmp(&b.1));
      if times.windows(2).any(|p|(p[1].1-p[0].1).abs()<EPS){return Err("Selected keys would collide with another key.".into())}
      for (i,(old,_)) in times.into_iter().enumerate(){if selected.contains(&old){mapping.insert(TimelineKey{track,key:old},TimelineKey{track,key:i});}}
     }
     fn apply<T>(keys:&mut [T],selected:&HashSet<usize>,to:&dyn Fn(f32)->f32,get:impl Fn(&T)->f32,set:impl Fn(&mut T,f32)){for &i in selected{let t=get(&keys[i]);set(&mut keys[i],to(t))}keys.sort_by(|a,b|get(a).total_cmp(&get(b)));}
     for (track,selected) in groups{match track{
      TimelineTrack::Bone(i)=>apply(&mut self.tracks[i].keys,&selected,to,|k|k.time,|k,t|k.time=t),
      TimelineTrack::Advanced(t)=>match t.property{
       AdvancedProperty::Visibility=>apply(&mut self.visibility_tracks[t.track].keys,&selected,to,|k|k.time,|k,t|k.time=t),
       AdvancedProperty::Color=>apply(&mut self.color_tracks[t.track].keys,&selected,to,|k|k.time,|k,t|k.time=t),
       AdvancedProperty::Attachment=>apply(&mut self.attachment_tracks[t.track].keys,&selected,to,|k|k.time,|k,t|k.time=t),
       AdvancedProperty::DrawOrder=>apply(&mut self.draw_order_keys,&selected,to,|k|k.time,|k,t|k.time=t),
       AdvancedProperty::Deform=>apply(&mut self.deform_tracks[t.track].keys,&selected,to,|k|k.time,|k,t|k.time=t),
      }
     }}
     Ok(selection.iter().filter_map(|k|mapping.get(k).copied()).collect())
    }
    pub fn remove_keys(&mut self,selection:&[TimelineKey])->Result<()>{
     let mut groups:BTreeMap<TimelineTrack,HashSet<usize>>=BTreeMap::new();for k in selection{if self.timeline_key_time(*k).is_none(){return Err("Missing key".into())}groups.entry(k.track).or_default().insert(k.key);}
     fn remove<T>(keys:&mut Vec<T>,selected:&HashSet<usize>){let mut i=0;keys.retain(|_|{let keep=!selected.contains(&i);i+=1;keep});}
     for (track,selected) in groups.into_iter().rev(){match track{
      TimelineTrack::Bone(i)=>{remove(&mut self.tracks[i].keys,&selected);if self.tracks[i].keys.is_empty(){self.tracks.remove(i);}},
      TimelineTrack::Advanced(t)=>match t.property{
       AdvancedProperty::Visibility=>{remove(&mut self.visibility_tracks[t.track].keys,&selected);if self.visibility_tracks[t.track].keys.is_empty(){self.visibility_tracks.remove(t.track);}},
       AdvancedProperty::Color=>{remove(&mut self.color_tracks[t.track].keys,&selected);if self.color_tracks[t.track].keys.is_empty(){self.color_tracks.remove(t.track);}},
       AdvancedProperty::Attachment=>{remove(&mut self.attachment_tracks[t.track].keys,&selected);if self.attachment_tracks[t.track].keys.is_empty(){self.attachment_tracks.remove(t.track);}},
       AdvancedProperty::DrawOrder=>remove(&mut self.draw_order_keys,&selected),
       AdvancedProperty::Deform=>{remove(&mut self.deform_tracks[t.track].keys,&selected);if self.deform_tracks[t.track].keys.is_empty(){self.deform_tracks.remove(t.track);}},
      }
     }}Ok(())
    }
    pub fn track(&self,bone:&str,p:Property)->Option<&Track>{self.tracks.iter().find(|t|t.bone==bone&&t.property==p)}
    pub fn set_key(&mut self,bone:&str,property:Property,time:f32,value:f32)->Result<()>{
        if !finite(time)||!finite(value)||time<0.||time>self.duration{return Err("Key is outside the animation range.".into())}
        if !self.tracks.iter().any(|t|t.bone==bone&&t.property==property){self.tracks.push(Track{bone:bone.into(),property,keys:vec![]});}
        let tr=self.tracks.iter_mut().find(|t|t.bone==bone&&t.property==property).unwrap();
        tr.set_key(time,value);Ok(())
    }
    /// Authoring-only helper: preserve the rest pose before a first mid-clip key.
    /// Existing imported sparse-track sampling semantics are deliberately unchanged.
    pub fn author_key(&mut self,bone:&str,property:Property,time:f32,value:f32,rest:f32)->Result<()>{
        key_time(time,self.duration)?;if !finite(value)||!finite(rest){return Err("Invalid key value.".into())}
        if time>EPS&&self.track(bone,property).is_none_or(|t|t.keys.is_empty()){self.set_key(bone,property,0.,rest)?;}
        self.set_key(bone,property,time,value)
    }
    pub fn move_key(&mut self,track:usize,key:usize,time:f32)->Result<usize>{
        if !finite(time)||time<0.||time>self.duration{return Err("Key is outside the animation range.".into())}
        let t=self.tracks.get_mut(track).ok_or("Missing track")?;
        if key>=t.keys.len(){return Err("Missing key".into())}
        if t.keys.iter().enumerate().any(|(i,x)|i!=key&&(x.time-time).abs()<EPS){return Err("Another key already occupies this time.".into())}
        let mut k=t.keys.remove(key);k.time=time;
        let i=t.keys.partition_point(|x|x.time<time);t.keys.insert(i,k);Ok(i)
    }
    /// Makes the whole animation slower or faster: every key and event keeps its share of the time.
    pub fn stretch(&mut self,duration:f32)->Result<()>{
        if !finite(duration)||!(0.01..=3600.).contains(&duration){return Err("Animation duration must be 0.01–3600 seconds.".into())}
        let (old,by)=(self.duration,duration/self.duration);
        // The last moment stays the last moment, whatever rounding does.
        let to=|t:f32|if t>=old{duration}else{(t*by).clamp(0.,duration)};
        fn apply<T>(keys:&mut [T],to:&dyn Fn(f32)->f32,get:impl Fn(&T)->f32,set:impl Fn(&mut T,f32))->bool{
            let mut prev=f32::NEG_INFINITY;let mut ok=true;for k in keys{let t=to(get(k));ok&=t-prev>=EPS;prev=t;set(k,t);}ok
        }
        let mut n=self.clone();let mut ok=true;
        for t in &mut n.tracks{ok&=apply(&mut t.keys,&to,|k|k.time,|k,t|k.time=t);}
        for t in &mut n.visibility_tracks{ok&=apply(&mut t.keys,&to,|k|k.time,|k,t|k.time=t);}
        for t in &mut n.color_tracks{ok&=apply(&mut t.keys,&to,|k|k.time,|k,t|k.time=t);}
        for t in &mut n.attachment_tracks{ok&=apply(&mut t.keys,&to,|k|k.time,|k,t|k.time=t);}
        for t in &mut n.deform_tracks{ok&=apply(&mut t.keys,&to,|k|k.time,|k,t|k.time=t);}
        ok&=apply(&mut n.draw_order_keys,&to,|k|k.time,|k,t|k.time=t);
        if !ok{return Err("That is so short that keys would fall on one another.".into())}
        for e in &mut n.events{e.time=to(e.time);}
        n.duration=duration;*self=n;Ok(())
    }
    pub fn duration_set(&mut self,duration:f32)->Result<()>{
        if !finite(duration)||!(0.01..=3600.).contains(&duration){return Err("Animation duration must be 0.01–3600 seconds.".into())}
        if self.tracks.iter().flat_map(|t|&t.keys).any(|k|k.time>duration)||self.events.iter().any(|e|e.time>duration)||self.visibility_tracks.iter().flat_map(|t|&t.keys).any(|k|k.time>duration)||self.color_tracks.iter().flat_map(|t|&t.keys).any(|k|k.time>duration)||self.attachment_tracks.iter().flat_map(|t|&t.keys).any(|k|k.time>duration)||self.draw_order_keys.iter().any(|k|k.time>duration)||self.deform_tracks.iter().flat_map(|t|&t.keys).any(|k|k.time>duration){return Err("Move or delete keys and events beyond the new duration first.".into())}
        self.duration=duration;Ok(())
    }
}
impl Track {
    pub fn set_key(&mut self,time:f32,value:f32) {
        if let Some(k)=self.keys.iter_mut().find(|k|(k.time-time).abs()<EPS){k.value=value;return;}
        let i=self.keys.partition_point(|k|k.time<time);self.keys.insert(i,Key::new(time,value));
    }
    pub fn sample(&self,t:f32)->Option<f32>{self.sample_compat(t,false)}
    pub fn sample_compat(&self,t:f32,imported:bool)->Option<f32>{
        let t=if t.is_finite(){t}else{0.};let first=self.keys.first()?;if imported&&t<first.time{return None}if t<=first.time{return Some(first.value)}
        let last=self.keys.last()?;if t>=last.time{return Some(last.value)}
        let right=self.keys.partition_point(|k|k.time<=t);let a=&self.keys[right-1];let b=&self.keys[right];
        let mut u=((t-a.time)/(b.time-a.time)).clamp(0.,1.);
        u=match a.interpolation{Interpolation::Linear=>u,Interpolation::Step=>0.,Interpolation::Bezier=>if imported{crate::fidelity::curve_sample(a.curve,u)}else{bezier(a.curve,u)}};
        Some(a.value+(b.value-a.value)*u)
    }
}
/// Invert the time component of cubic Bezier; deterministic 16-iteration bisection.
pub fn bezier(c:[f32;4],x:f32)->f32{
    fn cubic(a:f32,b:f32,t:f32)->f32{let s=1.-t;3.*s*s*t*a+3.*s*t*t*b+t*t*t}
    if x<=0.{return 0.}if x>=1.{return 1.}
    let mut lo=0.;let mut hi=1.;
    for _ in 0..16{let m=(lo+hi)*0.5;if cubic(c[0],c[2],m)<x{lo=m}else{hi=m}}
    cubic(c[1],c[3],(lo+hi)*0.5)
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Runtime {
    pub schema:String,pub version:u32,pub canvas:Canvas,
    #[serde(default)]pub bones:Vec<Bone>,#[serde(default)]pub slots:Vec<Slot>,
    #[serde(default)]pub attachments:Vec<Attachment>,#[serde(default)]pub skins:Vec<Skin>,
    #[serde(default)]pub default_skin:Option<Id>,#[serde(default)]pub animations:Vec<Animation>,
    #[serde(default)]pub constraints:Vec<Ik>,
    #[serde(default,skip_serializing_if="Vec::is_empty")]pub live_ik:Vec<crate::constraints::LiveIk>,
    #[serde(default,skip_serializing_if="Vec::is_empty")]pub transform_constraints:Vec<crate::constraints::TransformConstraint>,
    #[serde(default,skip_serializing_if="Vec::is_empty")]pub path_constraints:Vec<crate::constraints::PathConstraint>,
    #[serde(default,skip_serializing_if="Vec::is_empty")]pub clipping:Vec<crate::clipping::ClipWindow>,
    #[serde(default,skip_serializing_if="Vec::is_empty")] pub mixes:Vec<crate::mixing::MixPreset>,
    #[serde(default,skip_serializing_if="Vec::is_empty")] pub skin_sets:Vec<crate::mixing::SkinSet>,
    #[serde(default,skip_serializing_if="Option::is_none")] pub default_skin_set:Option<Id>,
    #[serde(default,skip_serializing_if="Vec::is_empty")] pub sway:Vec<crate::sway::Sway>,
    #[serde(default,skip_serializing_if="Option::is_none")] pub imported_rig:Option<crate::fidelity::ImportedRig>,
}
impl Runtime {
    pub fn empty(canvas:Canvas)->Self{Self{schema:RUNTIME_SCHEMA.into(),version:VERSION,canvas,bones:vec![],slots:vec![],attachments:vec![],skins:vec![],default_skin:None,animations:vec![],constraints:vec![],live_ik:vec![],transform_constraints:vec![],path_constraints:vec![],clipping:vec![],mixes:vec![],skin_sets:vec![],default_skin_set:None,sway:vec![],imported_rig:None}}
    pub fn bone(&self,id:&str)->Option<&Bone>{self.bones.iter().find(|b|b.id==id)}
    pub fn slot(&self,id:&str)->Option<&Slot>{self.slots.iter().find(|b|b.id==id)}
    pub fn attachment(&self,id:&str)->Option<&Attachment>{self.attachments.iter().find(|a|a.id==id)}
    pub fn animation(&self,id:&str)->Option<&Animation>{self.animations.iter().find(|a|a.id==id)}
    pub fn animation_mut(&mut self,id:&str)->Option<&mut Animation>{self.animations.iter_mut().find(|a|a.id==id)}
    pub fn attachment_for(&self,slot:&Slot,skin:Option<&str>)->Option<&Attachment>{
        let mappings=crate::mixing::skin_mappings(self,skin);
        let id=mappings.get(&slot.id).or(slot.attachment.as_ref())?;
        self.attachment(id)
    }
    pub fn advanced(&self)->bool{self.animations.iter().any(Animation::advanced)}
    pub fn composition(&self)->bool{!self.mixes.is_empty()||!self.skin_sets.is_empty()||self.default_skin_set.is_some()}
    pub fn requires_v3(&self)->bool{!self.live_ik.is_empty()||!self.transform_constraints.is_empty()||!self.path_constraints.is_empty()||!self.clipping.is_empty()||self.composition()}
    pub fn synchronize_version(&mut self){self.version=if self.imported_rig.is_some(){IMPORTED_VERSION}else if self.requires_v3(){CONSTRAINT_VERSION}else if self.advanced(){ADVANCED_VERSION}else{VERSION}}
    pub fn validate(&self)->Result<RigMap>{
        if self.schema!=RUNTIME_SCHEMA||!matches!(self.version,VERSION|ADVANCED_VERSION|COMPOSITION_VERSION|IMPORTED_VERSION){return Err("Unsupported Ply runtime version.".into())}
        if self.imported_rig.is_some()&&self.version<IMPORTED_VERSION{return Err("Imported rig compatibility requires Ply runtime v4.".into())}
        if self.requires_v3()&&self.version<CONSTRAINT_VERSION{return Err("Live constraints, clipping and composition require Ply v3.".into())}
        if self.advanced()&&self.version<ADVANCED_VERSION{return Err("Advanced animation tracks require Ply runtime v2.".into())}
        if self.canvas.width==0||self.canvas.height==0||self.canvas.width>MAX_DIM||self.canvas.height>MAX_DIM{return Err("Invalid canvas dimensions.".into())}
        if self.bones.len()>MAX_BONES||self.slots.len()>MAX_ASSETS||self.attachments.len()>MAX_ASSETS||self.skins.len()>MAX_ASSETS||self.animations.len()>1024||self.constraints.len()>MAX_BONES{return Err("Rig exceeds supported size.".into())}
        let mut rig=RigMap::new(&self.bones)?;if let Some(imported)=&self.imported_rig{imported.validate(self,&rig)?;rig.inherit=self.bones.iter().map(|b|imported.inherit.get(&b.id).copied().unwrap_or_default()).collect();let locals=self.bones.iter().map(|b|b.rest).collect::<Vec<_>>();let mut world=vec![Affine2::IDENTITY;locals.len()];rig.fk(&locals,&mut world);rig.bind_world=world;rig.prepare_imported_subtrees(imported);}
        let mut slots=HashMap::new();
        for s in &self.slots{
            id_ok(&s.id)?;if slots.insert(s.id.as_str(),s).is_some(){return Err(format!("Duplicate slot {}",s.id))}
            if !rig.by_id.contains_key(&s.bone)||s.color.iter().any(|x|!x.is_finite()||!(0.0..=1.0).contains(x)){return Err(format!("Invalid slot {}",s.name))}
        }
        let mut attachments=HashMap::new();let mut vertices=0usize;
        for a in &self.attachments{
            id_ok(&a.id)?;if attachments.insert(a.id.as_str(),a).is_some(){return Err(format!("Duplicate attachment {}",a.id))}
            if !slots.contains_key(a.slot.as_str())||!relative_png(&a.texture)||a.width==0||a.height==0||a.width>MAX_DIM||a.height>MAX_DIM||!a.transform.valid(){return Err(format!("Invalid attachment {}",a.name))}
            if let Some(m)=&a.mesh{
                vertices=vertices.checked_add(m.vertices.len()).ok_or("Mesh limit")?;
                if vertices>MAX_VERTICES||m.vertices.len()<3||m.triangles.is_empty()||m.triangles.len()%3!=0||m.triangles.len()>MAX_VERTICES*6||m.triangles.iter().any(|i|*i as usize>=m.vertices.len()){return Err(format!("Invalid mesh {}",a.name))}
                for v in &m.vertices{
                    if ![v.x,v.y,v.u,v.v].into_iter().all(finite)||!(0.0..=1.0).contains(&v.u)||!(0.0..=1.0).contains(&v.v)||v.weights.len()>16{return Err("Invalid mesh vertex".into())}
                    let mut sum=0.;let mut unique=HashSet::new();
                    for w in &v.weights{
                        if !rig.by_id.contains_key(&w.bone)||!finite(w.x)||!finite(w.y)||!w.weight.is_finite()||w.weight<0.||!unique.insert(&w.bone){return Err("Invalid mesh weight".into())}sum+=w.weight;
                    }
                    if !v.weights.is_empty()&&(sum-1.).abs()>0.002{return Err("Mesh weights must sum to one.".into())}
                }
            }
        }
        for s in &self.slots{if let Some(a)=&s.attachment{if attachments.get(a.as_str()).is_none_or(|a|a.slot!=s.id){return Err(format!("Slot attachment does not belong to {}",s.name))}}}
        let mut skin_ids=HashSet::new();
        for s in &self.skins{
            id_ok(&s.id)?;if !skin_ids.insert(s.id.as_str()){return Err("Duplicate skin ID".into())}
            for (slot,att) in &s.slots{if !slots.contains_key(slot.as_str())||attachments.get(att.as_str()).is_none_or(|a|a.slot!=*slot){return Err("Invalid skin mapping".into())}}
        }
        if self.default_skin.as_ref().is_some_and(|s|!skin_ids.contains(s.as_str())){return Err("Missing default skin".into())}
        let mut anim_ids=HashSet::new();let mut keys=0usize;let mut draw_order_entries=0usize;let mut deform_offsets=0usize;
        for a in &self.animations{
            id_ok(&a.id)?;if !anim_ids.insert(a.id.as_str())||!finite(a.duration)||!(0.01..=3600.).contains(&a.duration){return Err("Invalid animation".into())}
            let mut tracks=HashSet::new();
            for tr in &a.tracks{
                if !rig.by_id.contains_key(&tr.bone)||!tracks.insert((&tr.bone,tr.property)){return Err("Invalid or duplicate track".into())}
                keys=keys.checked_add(tr.keys.len()).ok_or("Key limit")?;if keys>MAX_KEYS{return Err("Too many keyframes.".into())}
                let mut prev=-1.;for k in &tr.keys{
                    if !finite(k.time)||!finite(k.value)||k.time<0.||k.time>a.duration||k.time<=prev||!crate::fidelity::valid_curve(k.curve,self.imported_rig.is_some()){return Err("Invalid keyframe".into())}
                    prev=k.time;
                }
            }
            fn validate_times<T>(keys:&[T],duration:f32,get:impl Fn(&T)->f32,total:&mut usize)->Result<()>{
                *total=total.checked_add(keys.len()).ok_or("Key limit")?;
                if keys.is_empty()||*total>MAX_KEYS{return Err("Empty advanced track or too many keyframes.".into())}
                let mut prev=-1.;for k in keys{let t=get(k);key_time(t,duration)?;if t<=prev{return Err("Advanced keys must be strictly ordered.".into())}prev=t;}Ok(())
            }
            let mut seen=HashSet::new();for t in &a.visibility_tracks{if !slots.contains_key(t.slot.as_str())||!seen.insert(&t.slot){return Err("Invalid visibility track.".into())}validate_times(&t.keys,a.duration,|k|k.time,&mut keys)?;}
            seen.clear();for t in &a.color_tracks{if !slots.contains_key(t.slot.as_str())||!seen.insert(&t.slot){return Err("Invalid color track.".into())}validate_times(&t.keys,a.duration,|k|k.time,&mut keys)?;if t.keys.iter().any(|k|!valid_color(k.value)||!crate::fidelity::valid_curve(k.curve,self.imported_rig.is_some())){return Err("Invalid color key.".into())}}
            seen.clear();for t in &a.attachment_tracks{if !slots.contains_key(t.slot.as_str())||!seen.insert(&t.slot){return Err("Invalid attachment track.".into())}validate_times(&t.keys,a.duration,|k|k.time,&mut keys)?;for k in &t.keys{if k.value.as_ref().is_some_and(|id|attachments.get(id.as_str()).is_none_or(|v|v.slot!=t.slot)){return Err("Attachment key points at a different slot.".into())}}}
            if !a.draw_order_keys.is_empty(){validate_times(&a.draw_order_keys,a.duration,|k|k.time,&mut keys)?;for k in &a.draw_order_keys{draw_order_entries=draw_order_entries.checked_add(k.value.len()).ok_or("Draw order limit")?;if draw_order_entries>MAX_KEYS*4{return Err("Draw order key payload too large.".into())}let mut ids=HashSet::new();if k.value.len()!=self.slots.len()||k.value.iter().any(|id|!slots.contains_key(id.as_str())||!ids.insert(id)){return Err("Draw order key must list every slot exactly once.".into())}}}
            let mut seen=HashSet::new();for tr in &a.deform_tracks{
                let att=attachments.get(tr.attachment.as_str()).ok_or("Deform track requires an existing mesh.")?;
                let mesh=att.mesh.as_ref().ok_or("Deform track requires an existing mesh.")?;
                let slot=slots[att.slot.as_str()];let bone=rig.by_id[&slot.bone];let m=(rig.bind_world[bone]*att.transform.affine()).matrix2;
                if !m.is_finite()||m.determinant().abs()<EPS||mesh.vertices.iter().flat_map(|v|&v.weights).any(|w|{let m=rig.bind_world[rig.by_id[&w.bone]].matrix2;!m.is_finite()||m.determinant().abs()<EPS}){return Err("Mesh deform bind basis is singular.".into())}
                if !seen.insert(&tr.attachment){return Err("Duplicate mesh deform track.".into())}
                validate_times(&tr.keys,a.duration,|k|k.time,&mut keys)?;
                for key in &tr.keys{deform_offsets=deform_offsets.checked_add(key.value.len()).ok_or("Deform payload limit")?;
                 if deform_offsets>MAX_DEFORM_OFFSETS||key.value.len()!=mesh.vertices.len()||key.value.iter().flatten().any(|v|!finite(*v))||!crate::fidelity::valid_curve(key.curve,self.imported_rig.is_some()){return Err("Invalid deform key: offsets must match mesh topology and fit the payload limit.".into())}
                }
            }
            if a.events.len()>100_000||a.events.iter().any(|e|!finite(e.time)||e.time<0.||e.time>a.duration||e.name.trim().is_empty()||e.name.len()>256||e.value.len()>4096){return Err("Invalid animation event".into())}
        }
        let mut ids=HashSet::new();
        for c in &self.constraints{
            id_ok(&c.id)?;if !ids.insert(&c.id)||!c.mix.is_finite()||!(0.0..=1.0).contains(&c.mix)||!matches!(c.bend,-1|1)||!rig.ik_indices(c).is_some(){return Err(format!("Invalid IK constraint {}",c.name))}
        }
        rig.slot_by_id=self.slots.iter().enumerate().map(|(i,s)|(s.id.clone(),i)).collect();
        rig.attachment_by_id=self.attachments.iter().enumerate().map(|(i,a)|(a.id.clone(),i)).collect();
        crate::constraints::validate(self,&rig)?;crate::sway::validate(self,&rig)?;crate::clipping::validate(self,&rig)?;

        crate::mixing::validate(self,&rig)?;
        Ok(rig)
    }
}
fn id_ok(s:&str)->Result<()>{if s.is_empty()||s.len()>128||s.chars().any(char::is_control){Err("Invalid stable ID".into())}else{Ok(())}}
pub fn relative_png(p:&str)->bool{
    !p.is_empty() && p.len()<512 && p.ends_with(".png") && !p.contains(['\\',':','\0']) &&
    p.split('/').all(|x|!x.is_empty()&&x!="."&&x!=".."&&!x.chars().any(char::is_control))
}

#[derive(Clone,Debug)]
pub struct RigMap { pub by_id:HashMap<Id,usize>, pub parent:Vec<Option<usize>>, pub slot_by_id:HashMap<Id,usize>, pub attachment_by_id:HashMap<Id,usize>,pub bind_world:Vec<Affine2>,pub inherit:Vec<crate::fidelity::Inherit>, imported_subtrees:HashMap<usize,Vec<usize>> }
impl RigMap {
    pub fn new(bones:&[Bone])->Result<Self>{
        let mut by_id=HashMap::with_capacity(bones.len());let mut parent=Vec::with_capacity(bones.len());
        for (i,b) in bones.iter().enumerate(){
            id_ok(&b.id)?;if !b.rest.valid()||!finite(b.length)||b.length<0.||b.length>1e6{return Err(format!("Invalid bone {}",b.name))}
            let p=match &b.parent{Some(p)=>Some(*by_id.get(p).ok_or_else(||format!("Bone {} must follow its parent (or has a cycle).",b.name))?),None=>None};
            if by_id.insert(b.id.clone(),i).is_some(){return Err("Duplicate bone ID".into())}parent.push(p);
        }
        let mut result=Self{by_id,parent,slot_by_id:HashMap::new(),attachment_by_id:HashMap::new(),bind_world:vec![],inherit:vec![crate::fidelity::Inherit::Normal;bones.len()],imported_subtrees:HashMap::new()};let mut bind=vec![Affine2::IDENTITY;bones.len()];let locals=bones.iter().map(|b|b.rest).collect::<Vec<_>>();result.fk(&locals,&mut bind);result.bind_world=bind;Ok(result)
    }
    pub fn is_descendant(&self,mut child:usize,ancestor:usize)->bool{
        while let Some(p)=self.parent.get(child).copied().flatten(){if p==ancestor{return true}child=p;}false
    }
    pub fn ik_indices(&self,c:&Ik)->Option<(usize,usize,usize)>{
        let u=*self.by_id.get(&c.upper)?;let l=*self.by_id.get(&c.lower)?;let t=*self.by_id.get(&c.target)?;
        if self.parent.get(l).copied().flatten()!=Some(u)||t==u||t==l||self.is_descendant(t,u){return None}Some((u,l,t))
    }
    fn prepare_imported_subtrees(&mut self,r:&crate::fidelity::ImportedRig){
     // Reuse stable topological descendant sets; cap the total cached indices
     // for deeply nested or unusually large user-created rigs.
     let mut remaining=MAX_BONES*16;let mut affected=vec![false;self.parent.len()];
     for c in &r.ik{
      let u=self.by_id[&c.upper];if remaining==0{break}if self.imported_subtrees.contains_key(&u){continue}
      affected.fill(false);let mut indices=Vec::new();
      for i in u..self.parent.len(){affected[i]=i==u||self.parent[i].is_some_and(|p|affected[p]);if affected[i]{indices.push(i);}}
      if indices.len()<=remaining{remaining-=indices.len();self.imported_subtrees.insert(u,indices);}
     }
    }
    fn fk_one(&self,i:usize,l:Transform,world:&mut [Affine2]){
     world[i]=if self.inherit[i]==crate::fidelity::Inherit::Normal{self.parent[i].map(|p|world[p]).unwrap_or(Affine2::IDENTITY)*l.affine()}else{self.parent[i].map(|p|crate::fidelity::compose(world[p],l,self.inherit[i])).unwrap_or_else(||l.affine())};
    }
    pub(crate) fn fk(&self,local:&[Transform],world:&mut [Affine2]) {
     for (i,l) in local.iter().enumerate(){self.fk_one(i,*l,world);}
    }
    pub(crate) fn fk_imported_subtree(&self,upper:usize,local:&[Transform],world:&mut [Affine2]){
     if let Some(nodes)=self.imported_subtrees.get(&upper){for &i in nodes{self.fk_one(i,local[i],world);}}else{self.fk(local,world);}
    }
    pub fn evaluate(&self,r:&Runtime,animation:Option<&Animation>,time:f32,looping:bool)->Pose {
        let mut p=Pose::default();self.evaluate_into(r,animation,time,looping,&mut p);p
    }
    /// Reuse local/world buffers throughout playback. The RigMap is rebuilt only on topology edits.
    pub fn evaluate_into(&self,r:&Runtime,animation:Option<&Animation>,time:f32,looping:bool,p:&mut Pose) {
        self.reset_pose(r,p);
        self.sample_clip(r,animation,time,looping,p);
        self.apply_constraints(r,p);
    }
    pub(crate) fn reset_pose(&self,r:&Runtime,p:&mut Pose){
        p.local.clear();p.local.extend(r.bones.iter().map(|b|b.rest));
        p.world.resize(r.bones.len(),Affine2::IDENTITY);p.skipped_ik=0;
        p.slots.clear();p.slots.extend(r.slots.iter().map(|s|SlotPose{visible:s.visible,color:s.color,attachment:None}));
        p.draw_order.clear();p.draw_order.extend(0..r.slots.len());
        for i in p.active_deforms.drain(..){if let Some(d)=p.deforms.get_mut(i){d.clear();}}p.deforms.resize_with(r.attachments.len(),Vec::new);
    }
    fn sample_clip(&self,r:&Runtime,animation:Option<&Animation>,time:f32,looping:bool,p:&mut Pose){
        if let Some(a)=animation{
            let time=if time.is_finite(){time}else{0.};
            let t=if looping&&a.looping{time.rem_euclid(a.duration)}else{time.clamp(0.,a.duration)};
            for tr in &a.tracks{if let Some(&i)=self.by_id.get(&tr.bone){if let Some(v)=tr.sample_compat(t,r.imported_rig.is_some()){p.local[i].set(tr.property,v)}}}
            for tr in &a.visibility_tracks{if let Some(&i)=self.slot_by_id.get(&tr.slot){if let Some(v)=sample_discrete_compat(&tr.keys,t,r.imported_rig.is_some()){p.slots[i].visible=*v}}}
            for tr in &a.color_tracks{if let Some(&i)=self.slot_by_id.get(&tr.slot){if let Some(v)=tr.sample_compat(t,r.imported_rig.is_some()){p.slots[i].color=v}}}
            for tr in &a.attachment_tracks{if let Some(&i)=self.slot_by_id.get(&tr.slot){if let Some(v)=sample_discrete_compat(&tr.keys,t,r.imported_rig.is_some()){p.slots[i].attachment=Some(v.as_ref().and_then(|a|self.attachment_by_id.get(a).copied()))}}}
            if let Some(v)=sample_discrete_compat(&a.draw_order_keys,t,r.imported_rig.is_some()){p.draw_order.clear();p.draw_order.extend(v.iter().filter_map(|s|self.slot_by_id.get(s).copied()));}
            for tr in &a.deform_tracks{if let Some(&i)=self.attachment_by_id.get(&tr.attachment){tr.sample_into_compat(t,&mut p.deforms[i],r.imported_rig.is_some());if !p.deforms[i].is_empty(){p.active_deforms.push(i);}}}
        }
    }
    /// Resolve live constraints after any authored/layered local pose has been sampled.
    pub fn apply_constraints(&self,r:&Runtime,p:&mut Pose){
        self.fk(&p.local,&mut p.world);p.skipped_ik=0;
        for c in &r.constraints{
            if c.mix<=0.{continue}
            if !self.solve_ik(r,p,c){p.skipped_ik+=1}
        }
        if let Some(imported)=&r.imported_rig{for c in &imported.ik{if !crate::fidelity::solve(r,self,p,c){p.skipped_ik+=1;}}}
        crate::constraints::apply(r,self,p);
    }
    fn solve_ik(&self,r:&Runtime,p:&mut Pose,c:&Ik)->bool{
        let Some((u,l,t))=self.ik_indices(c)else{return false};
        let up=p.local[u];let lo=p.local[l];
        if up.scale_x<=EPS||!near(up.scale_x,up.scale_y)||lo.scale_x<=EPS||!near(lo.x,r.bones[u].length)||!near(lo.y,0.){return false}
        let len1=r.bones[u].length*up.scale_x;let len2=r.bones[l].length*up.scale_x*lo.scale_x;
        if len1<=EPS||len2<=EPS{return false}
        let parent=self.parent[u].map(|i|p.world[i]).unwrap_or(Affine2::IDENTITY);
        if parent.matrix2.determinant().abs()<EPS{return false}
        let target=parent.inverse().transform_point2(p.world[t].translation);
        let delta=target-Vec2::new(up.x,up.y);let min=(len1-len2).abs()+EPS;let max=(len1+len2-EPS).max(min);
        let d=delta.length().clamp(min,max);
        let elbow=((d*d-len1*len1-len2*len2)/(2.*len1*len2)).clamp(-1.,1.).acos()*c.bend as f32;
        let upper=delta.y.atan2(delta.x)-(len2*elbow.sin()).atan2(len1+len2*elbow.cos());
        let mix=c.mix.clamp(0.,1.);
        p.local[u].rotation=angle_mix(up.rotation,upper,mix);
        p.local[l].rotation=angle_mix(lo.rotation,elbow,mix);
        self.fk(&p.local,&mut p.world);true
    }
}
pub fn angle_mix(a:f32,b:f32,mix:f32)->f32{a+((b-a+std::f32::consts::PI).rem_euclid(std::f32::consts::TAU)-std::f32::consts::PI)*mix}

#[derive(Clone,Copy,Debug,PartialEq)]
pub struct SlotPose{pub visible:bool,pub color:[f32;4],/// None: skin/base. Some(None): explicit hide.
 pub attachment:Option<Option<usize>>}
#[derive(Clone,Debug,Default)]
pub struct Pose {pub local:Vec<Transform>,pub world:Vec<Affine2>,pub skipped_ik:usize,pub skipped_constraints:usize,pub(crate) path_scratch:Vec<crate::constraints::PathScratch>,pub slots:Vec<SlotPose>,pub draw_order:Vec<usize>,pub deforms:Vec<Vec<Vec2>>,pub(crate) active_deforms:Vec<usize>}
impl Pose {
    pub fn point(&self,rig:&RigMap,id:&str,p:Vec2)->Option<Vec2>{rig.by_id.get(id).map(|i|self.world[*i].transform_point2(p))}
    pub fn slot_transform(&self,rig:&RigMap,slot:&Slot,a:&Attachment)->Option<Affine2>{rig.by_id.get(&slot.bone).map(|i|self.world[*i]*a.transform.affine())}
    pub fn vertices(&self,rig:&RigMap,slot:&Slot,a:&Attachment)->Option<(Vec<Vec2>,Vec<Vec2>,Vec<u32>)>{
        let m=self.slot_transform(rig,slot,a)?;
        if let Some(mesh)=&a.mesh{
            let mut pos=Vec::with_capacity(mesh.vertices.len());let mut uv=Vec::with_capacity(mesh.vertices.len());
            let deform=rig.attachment_by_id.get(&a.id).and_then(|&i|self.deforms.get(i)).map(Vec::as_slice).unwrap_or_default();
            let bind=(rig.bind_world[*rig.by_id.get(&slot.bone)?]*a.transform.affine()).matrix2;
            for (i,v) in mesh.vertices.iter().enumerate(){
                let offset=deform.get(i).copied().unwrap_or_default();
                let p=if v.weights.is_empty(){m.transform_point2(Vec2::new(v.x,v.y)+offset)}else{
                    v.weights.iter().map(|w|{let j=rig.by_id[&w.bone];let d=if offset==Vec2::ZERO{Vec2::ZERO}else{rig.bind_world[j].matrix2.inverse()*bind*offset};self.world[j].transform_point2(Vec2::new(w.x,w.y)+d)*w.weight}).sum()
                };pos.push(p);uv.push(Vec2::new(v.u,v.v));
            }
            Some((pos,uv,mesh.triangles.clone()))
        }else{let w=a.width as f32;let h=a.height as f32;
            Some(([Vec2::ZERO,Vec2::new(w,0.),Vec2::new(w,h),Vec2::new(0.,h)].into_iter().map(|v|m.transform_point2(v)).collect(),vec![Vec2::ZERO,Vec2::X,Vec2::ONE,Vec2::Y],vec![0,1,2,0,2,3]))
        }
    }
}
/// Generate a regular mesh from the attachment dimensions; weights are assigned separately.
pub fn grid_mesh(width:u32,height:u32,columns:u32,rows:u32)->Result<Mesh>{
    if width==0||height==0||!(1..=32).contains(&columns)||!(1..=32).contains(&rows){return Err("Mesh grid must be 1–32 by 1–32.".into())}
    let mut vertices=Vec::with_capacity(((columns+1)*(rows+1))as usize);let mut triangles=Vec::new();
    for y in 0..=rows{for x in 0..=columns{let u=x as f32/columns as f32;let v=y as f32/rows as f32;vertices.push(Vertex{x:u*width as f32,y:v*height as f32,u,v,weights:vec![]});}}
    for y in 0..rows{for x in 0..columns{let a=y*(columns+1)+x;let b=a+1;let c=a+columns+1;triangles.extend([a,b,c+1,a,c+1,c]);}}
    Ok(Mesh{vertices,triangles})
}
/// Assign normalized weights without moving the vertex in the supplied bind pose.
pub fn bind_vertex(v:&mut Vertex,attachment_world:Affine2,rig:&RigMap,pose:&Pose,bones:&[(Id,f32)])->Result<()>{
    let pos=if v.weights.is_empty(){attachment_world.transform_point2(Vec2::new(v.x,v.y))}else{
        v.weights.iter().map(|w|pose.world[rig.by_id[&w.bone]].transform_point2(Vec2::new(w.x,w.y))*w.weight).sum()
    };
    if bones.is_empty(){let m=attachment_world;if m.matrix2.determinant().abs()<EPS{return Err("Singular attachment".into())}let p=m.inverse().transform_point2(pos);v.x=p.x;v.y=p.y;v.weights.clear();return Ok(())}
    if bones.len()>16{return Err("At most 16 weights per vertex.".into())}
    let total:f32=bones.iter().map(|(_,w)|*w).sum();if !total.is_finite()||total<=EPS{return Err("Weights must be positive.".into())}
    let mut out=vec![];let mut seen=HashSet::new();for (id,w) in bones{
        if !w.is_finite()||*w<0.||!seen.insert(id){return Err("Invalid bone weight.".into())}
        if *w==0.{continue}let i=*rig.by_id.get(id).ok_or("Unknown bone")?;let m=pose.world[i];if m.matrix2.determinant().abs()<EPS{return Err("Singular bind transform.".into())}
        let p=m.inverse().transform_point2(pos);out.push(Weight{bone:id.clone(),weight:*w/total,x:p.x,y:p.y});
    }
    v.weights=out;Ok(())
}

pub fn crossed_events<'a>(a:&'a Animation,from:f32,to:f32,wrap:bool)->Vec<&'a Event>{
    // Events at t=0 fire on loop wrap, not on ordinary forward scrub.
    let mut out:Vec<_>=a.events.iter().filter(|e| if wrap&&to<from{e.time>from||e.time<=to}else{e.time>from&&e.time<=to}).collect();
    out.sort_by(|a,b|{let aa=wrap&&to<from&&a.time<=to;let bb=wrap&&to<from&&b.time<=to;aa.cmp(&bb).then(a.time.total_cmp(&b.time))});out
}

/// Compiled attachment/weight and slot resolution. All alternate geometry is
/// prepared once. Switching attachments or draw order moves cached geometry,
/// and the steady-state frame only deforms the active item buffers.
#[derive(Clone,Debug)]
pub struct PreparedDraw {
    pub slot:usize,pub attachment:usize,pub bone:usize,pub visible:bool,pub color:[f32;4],
    pub uv:Vec<Vec2>,pub indices:Vec<u32>,
    bind:Vec<Vec2>, weights:Vec<Vec<(usize,f32,Vec2,Mat2)>>,
    pub positions:Vec<Vec2>,
    pub clipped:crate::clipping::ClipGeometry,
}
impl PreparedDraw{
 fn compile(r:&Runtime,rig:&RigMap,si:usize,ai:usize,rest:&[Affine2],inv:&[Mat2])->Option<Self>{
  let a=r.attachments.get(ai)?;let s=r.slots.get(si)?;let bone=*rig.by_id.get(&s.bone)?;
  let attachment_bind=(rest[bone]*a.transform.affine()).matrix2;
  let (bind,uv,indices,weights)=if let Some(m)=&a.mesh{
   (m.vertices.iter().map(|v|Vec2::new(v.x,v.y)).collect::<Vec<_>>(),m.vertices.iter().map(|v|Vec2::new(v.u,v.v)).collect::<Vec<_>>(),m.triangles.clone(),
    m.vertices.iter().map(|v|v.weights.iter().filter_map(|w|rig.by_id.get(&w.bone).map(|&i|(i,w.weight,Vec2::new(w.x,w.y),inv[i]*attachment_bind))).collect::<Vec<_>>()).collect::<Vec<_>>())
  }else{
   let w=a.width as f32;let h=a.height as f32;(vec![Vec2::ZERO,Vec2::new(w,0.),Vec2::new(w,h),Vec2::new(0.,h)],vec![Vec2::ZERO,Vec2::X,Vec2::ONE,Vec2::Y],vec![0,1,2,0,2,3],vec![vec![];4])
  };let positions=vec![Vec2::ZERO;bind.len()];Some(Self{slot:si,attachment:ai,bone,visible:s.visible,color:s.color,uv,indices,bind,weights,positions,clipped:Default::default()})
 }
 pub fn render_geometry(&self)->(&[Vec2],&[Vec2],&[u32]){self.clipped.geometry(&self.positions,&self.uv,&self.indices)}
 /// Selected attachment preview, including hidden or alternate assets.
 /// Prepare only this attachment instead of cloning all scene draw buffers.
 pub fn isolated(r:&Runtime,rig:&RigMap,pose:&Pose,id:&str)->Option<Self>{
  let ai=*rig.attachment_by_id.get(id)?;let si=*rig.slot_by_id.get(&r.attachments[ai].slot)?;
  let rest=&rig.bind_world;let inv:Vec<_>=rest.iter().map(|m|m.matrix2.inverse()).collect();
  let mut d=Self::compile(r,rig,si,ai,rest,&inv)?;d.visible=true;d.color=[1.;4];d.update_positions(r,pose);Some(d)
 }
 pub fn update_positions(&mut self,r:&Runtime,pose:&Pose){
  let m=pose.world[self.bone]*r.attachments[self.attachment].transform.affine();
  let deform=pose.deforms.get(self.attachment).map(Vec::as_slice).unwrap_or_default();
  if deform.is_empty(){
   for i in 0..self.bind.len(){self.positions[i]=if self.weights[i].is_empty(){m.transform_point2(self.bind[i])}else{self.weights[i].iter().map(|(b,w,p,_)|pose.world[*b].transform_point2(*p)* *w).sum()};}
  }else{
   for i in 0..self.bind.len(){let offset=deform.get(i).copied().unwrap_or_default();self.positions[i]=if self.weights[i].is_empty(){m.transform_point2(self.bind[i]+offset)}else{self.weights[i].iter().map(|(b,w,p,basis)|pose.world[*b].transform_point2(*p+*basis*offset)* *w).sum()};}
  }
 }
 /// Linear mapping from attachment-local deform offset to world displacement.
 pub fn deform_basis(&self,r:&Runtime,pose:&Pose,index:usize)->Option<Mat2>{
  let ws=self.weights.get(index)?;let m=if ws.is_empty(){(pose.world[self.bone]*r.attachments[self.attachment].transform.affine()).matrix2}else{ws.iter().fold(Mat2::ZERO,|acc,(i,w,_,basis)|acc+pose.world[*i].matrix2 * *basis * *w)};
  if !m.is_finite()||m.determinant().abs()<EPS{None}else{Some(m)}
 }
}
#[derive(Clone,Debug,Default)]
pub struct DrawList {pub items:Vec<PreparedDraw>,base:Vec<Option<usize>>,cache:Vec<Option<PreparedDraw>>,desired:Vec<usize>,clips:Vec<crate::clipping::PreparedClip>,ranks:Vec<usize>}
impl DrawList {
    pub fn new(r:&Runtime,rig:&RigMap,skin:Option<&str>)->Self{
        let by_attachment:HashMap<_,_>=r.attachments.iter().enumerate().map(|(i,a)|(a.id.as_str(),i)).collect();
        let by_slot:HashMap<_,_>=r.slots.iter().enumerate().map(|(i,s)|(s.id.as_str(),i)).collect();
        let mappings=crate::mixing::skin_mappings(r,skin);
        let base:Vec<_>=r.slots.iter().map(|s|mappings.get(&s.id).or(s.attachment.as_ref()).and_then(|id|by_attachment.get(id.as_str()).copied())).collect();
        let mut cache=vec![None;r.attachments.len()];
        let mut rest=vec![Affine2::IDENTITY;r.bones.len()];let locals=r.bones.iter().map(|b|b.rest).collect::<Vec<_>>();rig.fk(&locals,&mut rest);let inv:Vec<_>=rest.iter().map(|m|m.matrix2.inverse()).collect();
        for (ai,a) in r.attachments.iter().enumerate(){
         let Some(&si)=by_slot.get(a.slot.as_str())else{continue};cache[ai]=PreparedDraw::compile(r,rig,si,ai,&rest,&inv);
        }
        let mut items=Vec::with_capacity(r.slots.len());
        for &i in base.iter().flatten(){if let Some(d)=cache[i].take(){items.push(d)}}
        Self{items,base,cache,desired:Vec::with_capacity(r.slots.len()),clips:r.clipping.iter().filter_map(|c|crate::clipping::PreparedClip::new(c,rig)).collect(),ranks:vec![0;r.slots.len()]}
    }
    pub fn rebuild_clips(&mut self,r:&Runtime,rig:&RigMap){self.clips=r.clipping.iter().filter_map(|c|crate::clipping::PreparedClip::new(c,rig)).collect();}
    /// Returns whether active draw membership or visibility changed. The UI can
    /// use this to lazily upload newly visible textures, not on each frame.
    pub fn deform(&mut self,r:&Runtime,pose:&Pose)->bool{
        self.desired.clear();
        for &si in &pose.draw_order{
            let ai=pose.slots[si].attachment.unwrap_or(self.base[si]);
            if let Some(ai)=ai{self.desired.push(ai)}
        }
        let mut changed=self.items.len()!=self.desired.len()||self.items.iter().zip(&self.desired).any(|(d,i)|d.attachment!=*i);
        if changed{
            for d in self.items.drain(..){let i=d.attachment;self.cache[i]=Some(d);}
            for &i in &self.desired{if let Some(d)=self.cache[i].take(){self.items.push(d)}}
        }
        if !self.clips.is_empty(){for (rank,&si) in pose.draw_order.iter().enumerate(){self.ranks[si]=rank;}for c in &mut self.clips{c.update(pose);}}
        for d in &mut self.items{
            let s=pose.slots[d.slot];changed|=s.visible!=d.visible;d.visible=s.visible;d.color=s.color;
            d.update_positions(r,pose);
            d.clipped.active=false;
            if d.visible{if let Some(c)=self.clips.iter().rev().find(|c|c.covers(&self.ranks,d.slot)){crate::clipping::clip_geometry(&d.positions,&d.uv,&d.indices,c,&mut d.clipped);}}
        }
        changed
    }
}
