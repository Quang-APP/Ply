//! How things move: short, soft, and not at all for people who asked for less. The icons themselves are in sheets.rs.
pub use super::sheets::Icon;
use egui::{Id,Response};
use std::collections::{HashMap,VecDeque};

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
  let c=d.get_temp_mut_or_default::<MotionCache>(Id::unique("ply-icon-interactions-v1"));
  if !c.items.contains_key(&id){if c.items.len()>=512{if let Some(old)=c.order.pop_front(){c.items.remove(&old);}}c.order.push_back(id);c.items.insert(id,Interaction::new(hover,press,on,now));}
  let state=c.items.get_mut(&id).expect("interaction cached");
  let (h,a)=state.hover.update(hover,now,calm||disabled);let(p,b)=state.press.update(press,now,calm||disabled||!full);let(t,c)=state.toggle.update(on,now,calm||disabled||!full);
  (Motion{hover:h,press:p,settling:if on{1.-t}else{t}},a||b||c)
 });
 if pending{ctx.request_repaint();}motion
}

#[cfg(test)]mod tests{
 use super::*;
 #[test]fn ease_is_monotone_interruptible_and_stops(){
  let mut t=Tween::new(false,0.);assert_eq!(t.update(false,1.,false),(0.,false));assert_eq!(t.update(true,2.,false),(0.,true));
  let(a,b)=t.update(true,2.06,false);assert!(b&&a>0.&&a<1.);assert_eq!(t.update(true,2.13,false),(1.,false));
  assert_eq!(t.update(false,3.,false),(1.,true));let(v,_)=t.update(false,3.03,false);let(u,b)=t.update(true,3.03,false);assert_eq!(v,u);assert!(b);assert_eq!(t.update(false,3.04,true),(0.,false));assert_eq!(t.update(false,90.,false),(0.,false));
 }
}
