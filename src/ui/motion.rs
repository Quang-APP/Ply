//! Cached Smock monoline icons. Stationary on purpose: no per-frame rasterization or layout shifts.
use super::icons::LINES;
use egui::{Color32, Painter, Pos2, Rect, TextureHandle, TextureOptions, vec2};
use glam::{Vec2,vec2 as v2};
use std::{cell::RefCell,collections::HashMap,sync::OnceLock};
use tiny_skia as sk;
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Icon(pub u16);
struct Run { p: Vec<Vec2>, closed: bool, len: f32 }
type Part = Vec<Run>;

fn lines() -> &'static Vec<Vec<Part>> {
    static L: OnceLock<Vec<Vec<Part>>> = OnceLock::new();
    L.get_or_init(|| LINES.iter().map(|i| i.iter().map(|d| parse(d)).collect()).collect())
}
fn parse(d: &str) -> Part {
    let mut out: Part = vec![];
    let mut at = 0;
    let b = d.as_bytes();
    while at < b.len() {
        let op = b[at];
        let end = b[at + 1..].iter().position(|c| c.is_ascii_uppercase()).map_or(b.len(), |n| at + 1 + n);
        let v: Vec<f32> = d[at + 1..end].split_ascii_whitespace().filter_map(|n| n.parse().ok()).collect();
        let q = |i: usize| v2(v[i * 2], v[i * 2 + 1]);
        match op {
            b'M' => out.push(Run { p: vec![q(0)], closed: false, len: 0.0 }),
            b'L' => out.last_mut().unwrap().p.push(q(0)),
            b'C' => { let r = &mut out.last_mut().unwrap().p; let a = *r.last().unwrap(); let (c, d, e) = (q(0), q(1), q(2)); let n = ((a.distance(c) + c.distance(d) + d.distance(e)) * 1.4).ceil().clamp(2.0, 24.0) as i32; for i in 1..=n { let t = i as f32 / n as f32; let s = 1.0 - t; r.push(a * s * s * s + c * 3.0 * s * s * t + d * 3.0 * s * t * t + e * t * t * t); } }
            _ => out.last_mut().unwrap().closed = true,
        }
        at = end;
    }
    for r in &mut out { r.len = r.p.windows(2).map(|w| w[0].distance(w[1])).sum::<f32>() + if r.closed { r.p[0].distance(*r.p.last().unwrap()) } else { 0.0 }; }
    out
}


thread_local!{static CACHE:RefCell<HashMap<(Icon,u32,bool),TextureHandle>>=RefCell::new(HashMap::new());}
impl Icon {
 pub fn paint(self,p:&Painter,at:Pos2,size:f32,on:bool,color:Color32){
    let k=p.pixels_per_point();let px=((size*28.0/24.0*k).round() as u32).clamp(12,112);
    let tex=CACHE.with_borrow_mut(|cache|cache.entry((self,px,on)).or_insert_with(||{
       let mut pix=sk::Pixmap::new(px,px).unwrap();let scale=px as f32/28.;
       let mut paint=sk::Paint{anti_alias:true,..Default::default()};paint.set_color_rgba8(255,255,255,255);
       for part in &lines()[self.0 as usize]{for run in part{
         let mut b=sk::PathBuilder::new();let mut points=run.p.iter();if let Some(a)=points.next(){b.move_to((a.x+2.)*scale,(a.y+2.)*scale);}for a in points{b.line_to((a.x+2.)*scale,(a.y+2.)*scale)}if run.closed{b.close()}if let Some(path)=b.finish(){pix.stroke_path(&path,&paint,&sk::Stroke{width:scale*if on{2.15}else{1.85},line_cap:sk::LineCap::Round,line_join:sk::LineJoin::Round,..Default::default()},sk::Transform::identity(),None)}
       }}
       let pixels=pix.pixels().iter().map(|p|Color32::from_white_alpha(p.alpha())).collect();
       p.ctx().load_texture(format!("ply-icon-{}-{px}-{on}",self.0),egui::ColorImage::new([px as usize,px as usize],pixels),TextureOptions::LINEAR)
    }).clone());
    let side=px as f32/k;p.image(tex.id(),Rect::from_center_size(at,vec2(side,side)),Rect::from_min_max(egui::pos2(0.,0.),egui::pos2(1.,1.)),color);
 }
}
