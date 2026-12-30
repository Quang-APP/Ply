//! Pinned Lucide SVG paths, rasterized as real curves at the display's physical
//! pixel size. One bounded texture cache per egui Context; no per-frame
//! rasterization, scaling, or layout changes during interaction.
use super::icons::PATHS;
use egui::{Color32,Id,Painter,Pos2,Rect,Response,TextureHandle,TextureOptions,vec2};
use std::collections::{HashMap,VecDeque};
use tiny_skia as sk;

#[derive(Clone,Copy,PartialEq,Eq,Hash,Debug)]
pub struct Icon(pub u16);
#[derive(Clone,Copy)]
pub enum Cmd{M(f32,f32),L(f32,f32),Q(f32,f32,f32,f32),C(f32,f32,f32,f32,f32,f32),Z,S,F}

const MAX_TEXTURES:usize=512;
const MAX_PIXELS:usize=1024*1024;
#[derive(Clone,Default)]
struct TextureCache{items:HashMap<(Icon,u32),TextureHandle>,order:VecDeque<(Icon,u32)>,pixels:usize}
impl TextureCache{
 fn insert(&mut self,key:(Icon,u32),texture:TextureHandle){
  if self.items.contains_key(&key){return}
  let cost=(key.1*key.1)as usize;
  while self.items.len()>=MAX_TEXTURES || self.pixels+cost>MAX_PIXELS{
   let Some(old)=self.order.pop_front()else{break};
   if self.items.remove(&old).is_some(){self.pixels-=(old.1*old.1)as usize;}
  }
  self.pixels+=cost;self.order.push_back(key);self.items.insert(key,texture);
 }
}
fn stroke_px(scale:f32)->f32{(scale*2.).max(1.35)}
fn raster(icon:Icon,px:u32)->sk::Pixmap{
 let mut pix=sk::Pixmap::new(px,px).expect("bounded icon texture");
 let scale=px as f32/24.;let mut b=sk::PathBuilder::new();
 let mut paint=sk::Paint{anti_alias:true,..Default::default()};paint.set_color_rgba8(255,255,255,255);
 let stroke=sk::Stroke{width:stroke_px(scale),line_cap:sk::LineCap::Round,line_join:sk::LineJoin::Round,..Default::default()};
 for c in PATHS[icon.0 as usize]{match *c{
  Cmd::M(x,y)=>b.move_to(x*scale,y*scale),Cmd::L(x,y)=>b.line_to(x*scale,y*scale),
  Cmd::Q(x1,y1,x,y)=>b.quad_to(x1*scale,y1*scale,x*scale,y*scale),
  Cmd::C(x1,y1,x2,y2,x,y)=>b.cubic_to(x1*scale,y1*scale,x2*scale,y2*scale,x*scale,y*scale),
  Cmd::Z=>b.close(),
  Cmd::S|Cmd::F=>{if let Some(path)=std::mem::replace(&mut b,sk::PathBuilder::new()).finish(){
   if matches!(c,Cmd::F){pix.fill_path(&path,&paint,sk::FillRule::Winding,sk::Transform::identity(),None);}
   pix.stroke_path(&path,&paint,&stroke,sk::Transform::identity(),None);
  }},
 }}
 pix
}
impl Icon{
 pub fn paint(self,p:&Painter,at:Pos2,size:f32,_on:bool,color:Color32){
  let k=p.pixels_per_point();let px=(size*k).round().clamp(12.,112.)as u32;let key=(self,px);let ctx=p.ctx();let id=Id::new("ply-lucide-textures-v1");
  let cached=ctx.data_mut(|d|d.get_temp_mut_or_default::<TextureCache>(id).items.get(&key).cloned());
  let tex=cached.unwrap_or_else(||{
   let pix=raster(self,px);let pixels=pix.pixels().iter().map(|p|Color32::from_white_alpha(p.alpha())).collect();
   let texture=ctx.load_texture(format!("ply-lucide-{}-{px}",self.0),egui::ColorImage::new([px as usize,px as usize],pixels),TextureOptions::LINEAR);
   ctx.data_mut(|d|d.get_temp_mut_or_default::<TextureCache>(id).insert(key,texture.clone()));texture
  });
  let side=px as f32/k;let min=at-vec2(side,side)*0.5;
  let min=egui::pos2((min.x*k).round()/k,(min.y*k).round()/k);
  p.image(tex.id(),Rect::from_min_size(min,vec2(side,side)),Rect::from_min_max(egui::pos2(0.,0.),egui::pos2(1.,1.)),color);
 }
}

const DURATION:f64=0.12;
#[derive(Clone,Copy)]
struct Tween{from:f32,to:f32,start:f64}
impl Tween{
 fn new(on:bool,now:f64)->Self{let v=if on{1.}else{0.};Self{from:v,to:v,start:now}}
 fn value(self,now:f64)->f32{
  if self.from==self.to{return self.to}
  let t=((now-self.start)/DURATION).clamp(0.,1.)as f32;
  if t>=1.{self.to}else{self.from+(self.to-self.from)*(1.-(1.-t).powi(3))}
 }
 fn update(&mut self,on:bool,now:f64,calm:bool)->(f32,bool){
  let to=if on{1.}else{0.};if calm{*self=Self::new(on,now);return(to,false)}
  if to!=self.to{let from=self.value(now);*self=Self{from,to,start:now};}
  let value=self.value(now);let pending=value!=self.to;
  if !pending{self.from=self.to;}
  (value,pending)
 }
}
#[derive(Clone,Copy)]
struct Interaction{hover:Tween,press:Tween,toggle:Tween}
impl Interaction{fn new(hover:bool,press:bool,on:bool,now:f64)->Self{Self{hover:Tween::new(hover,now),press:Tween::new(press,now),toggle:Tween::new(on,now)}}}
#[derive(Default,Clone)]struct MotionCache{items:HashMap<Id,Interaction>,order:VecDeque<Id>}
#[derive(Clone,Copy,Default)]pub struct Motion{pub hover:f32,pub press:f32,pub settling:f32}
/// Animate only paint inside the existing hit target. Polarity of the glyph
/// changes atomically with the selected fill; only inset/tonal feedback eases.
/// The renderer requests frames just while a transition is in flight.
pub fn interaction(r:&Response,on:bool,calm:bool)->Motion{interaction_channels(r,on,calm,true)}
/// Rows and menu items only paint hover, so do not create press/toggle animation work.
pub fn hover(r:&Response,calm:bool)->Motion{interaction_channels(r,false,calm,false)}
fn interaction_channels(r:&Response,on:bool,calm:bool,full:bool)->Motion{
 let ctx=&r.ctx;let now=ctx.input(|i|i.time);let id=r.id;let disabled=!r.enabled();
 let hover=!disabled&&r.hovered();let press=full&&!disabled&&r.is_pointer_button_down_on();
 let (motion,pending)=ctx.data_mut(|d|{
  let c=d.get_temp_mut_or_default::<MotionCache>(Id::new("ply-icon-interactions-v1"));
  if !c.items.contains_key(&id){if c.items.len()>=512{if let Some(old)=c.order.pop_front(){c.items.remove(&old);}}c.order.push_back(id);c.items.insert(id,Interaction::new(hover,press,on,now));}
  let state=c.items.get_mut(&id).expect("interaction cached");
  let (h,a)=state.hover.update(hover,now,calm||disabled);let(p,b)=state.press.update(press,now,calm||disabled||!full);let(t,c)=state.toggle.update(on,now,calm||disabled||!full);
  (Motion{hover:h,press:p,settling:if on{1.-t}else{t}},a||b||c)
 });
 if pending{ctx.request_repaint();}motion
}

#[cfg(test)]mod tests{
 use super::*;
 #[test]fn all_pinned_icons_have_pixels_at_standard_and_high_dpi(){
  assert_eq!(PATHS.len(),122);
  for id in 0..PATHS.len(){for px in [12,16,24,48,112]{let p=raster(Icon(id as u16),px);let visible=p.pixels().iter().filter(|p|p.alpha()>64).count();assert!(visible>=4,"icon {id} at {px}");assert!(visible<(px*px)as usize,"solid icon {id}");}}
 }
 #[test]fn symmetric_transport_masks_share_optical_baseline_and_height(){
  use super::super::icons;
  for px in [16,20,24,32]{
   let mut centers=Vec::new();let mut heights=Vec::new();
   for icon in [icons::START,icons::PREV_KEY,icons::PLAY,icons::PAUSE,icons::NEXT_KEY,icons::END]{
    let pix=raster(icon,px);let mut n=0f64;let mut sy=0f64;let mut lo=px;let mut hi=0;
    for (i,p) in pix.pixels().iter().enumerate(){let a=p.alpha();if a>20{let y=(i as u32)/px;n+=a as f64;sy+=y as f64*a as f64;lo=lo.min(y);hi=hi.max(y);}}
    assert!(n>0.);centers.push(sy/n);heights.push(hi-lo+1);
   }
   let min=centers.iter().copied().fold(f64::INFINITY,f64::min);let max=centers.iter().copied().fold(f64::NEG_INFINITY,f64::max);
   assert!(max-min<=0.75,"physical mask centers at {px}: {centers:?}");
   assert!(heights.iter().max().unwrap()-heights.iter().min().unwrap()<=((px as f32/16.)*2.).ceil()as u32,"physical mask heights at {px}: {heights:?}");
  }
 }
 #[test]fn ease_is_monotone_interruptible_and_stops(){
  let mut t=Tween::new(false,0.);assert_eq!(t.update(false,1.,false),(0.,false));assert_eq!(t.update(true,2.,false),(0.,true));
  let(a,b)=t.update(true,2.06,false);assert!(b&&a>0.&&a<1.);assert_eq!(t.update(true,2.13,false),(1.,false));
  assert_eq!(t.update(false,3.,false),(1.,true));let(v,_)=t.update(false,3.03,false);let(u,b)=t.update(true,3.03,false);assert_eq!(v,u);assert!(b);assert_eq!(t.update(false,3.04,true),(0.,false));assert_eq!(t.update(false,90.,false),(0.,false));
 }
}
