//! Compact native vector demos. All exercise geometry lives in a clipped
//! normalized coordinate system, independent of screen size and language.
use super::{plan::{Demo,Text},super::{theme::*,widgets::*,icons}};
use egui::{Align2,Color32,Painter,Pos2,Rect,Shape,Stroke,Ui,vec2};
use ply::model::{self,Transform,Track,Property,Key,Interpolation};
use glam::Vec2 as G;
pub struct Play{pub value:f32,pub choice:usize,pub high:bool,pub passed:bool,pub playing:bool,pub began:std::time::Instant}
impl Default for Play{fn default()->Self{Self{value:0.,choice:0,high:false,passed:false,playing:false,began:std::time::Instant::now()}}}
#[derive(Clone, Copy)]
struct Palette {
    teal: Color32, gold: Color32, red: Color32,
    base: Color32, card: Color32, inset: Color32, ink: Color32,
    dim: Color32, grid: Color32, good: Color32,
}
fn palette(t: Theme) -> Palette {
    let (teal, gold, red) = if t.dark {
        ((92, 174, 164), (225, 173, 104), (236, 128, 110))
    } else {
        ((29, 117, 108), (151, 94, 25), (170, 63, 52))
    };
    let rgb = |(r,g,b)| Color32::from_rgb(r,g,b);
    Palette {
        teal: rgb(teal), gold: rgb(gold), red: rgb(red),
        base: if t.dark { t.panel } else { Color32::from_gray(250) },
        card: t.raised,
        inset: if t.dark { Color32::from_gray(52) } else { Color32::from_gray(240) },
        ink: t.text, dim: t.dim,
        grid: if t.dark { Color32::from_gray(43) } else { Color32::from_gray(229) },
        good: t.good,
    }
}
fn mix(a:Color32,b:Color32,v:f32)->Color32 {
    let f=|a:u8,b:u8| (a as f32*v+b as f32*(1.-v)).round() as u8;
    Color32::from_rgb(f(a.r(),b.r()),f(a.g(),b.g()),f(a.b(),b.b()))
}
fn q(en:&'static str,vi:&'static str)->&'static str{Text(en,vi).s()}
fn actual_fk(v:f32)->(G,G,G){let a=Transform::at(73.,128.,-0.1-v*0.8);let b=a.affine()*Transform::at(85.,0.,0.65).affine();(a.affine().translation,b.translation,b.transform_point2(G::new(72.,0.)))}
fn actual_ik(v:f32)->(G,G,G,G){
 let a=G::new(62.,145.);let target=G::new(158.+v*67.,65.+v*30.);let diff=target-a;let d=diff.length().clamp(4.,155.999);let ang=diff.y.atan2(diff.x);let first=( (84.*84.+d*d-72.*72.)/(2.*84.*d)).clamp(-1.,1.).acos();let j=a+G::from_angle(ang+first)*84.;let tip=a+G::from_angle(ang)*d;(a,j,tip,target)
}
fn sample(v:f32,choice:usize)->f32{let mut a=Key::new(0.,0.);a.interpolation=match choice{1=>Interpolation::Step,2=>Interpolation::Bezier,_=>Interpolation::Linear};a.curve=[0.35,0.,0.65,1.];Track{bone:"demo".into(),property:Property::Rotation,keys:vec![a,Key::new(1.,1.)]}.sample(v).unwrap_or(0.)}
fn loop_val(t:f32)->f32{1.-(std::f32::consts::TAU*t).cos()}
struct Art<'a>{p:&'a Painter,r:Rect,k:f32,palette:Palette}
impl Art<'_>{
 fn pt(&self,x:f32,y:f32)->Pos2{self.r.center()+vec2((x-160.)*self.k,(y-110.)*self.k)}
 fn g(&self,p:G)->Pos2{self.pt(p.x,p.y)}
 fn line(&self,a:(f32,f32),b:(f32,f32),w:f32,c:Color32){self.p.line_segment([self.pt(a.0,a.1),self.pt(b.0,b.1)],Stroke::new(w*self.k,c));}
 fn circle(&self,p:G,r:f32,c:Color32){self.p.circle_filled(self.g(p),r*self.k,c);}
 fn ring(&self,p:G,r:f32,c:Color32){self.p.circle_stroke(self.g(p),r*self.k,Stroke::new(1.8*self.k,c));}
 fn rect(&self,a:(f32,f32),b:(f32,f32),c:Color32){self.p.rect_filled(Rect::from_two_pos(self.pt(a.0,a.1),self.pt(b.0,b.1)),4.*self.k,c);}
 fn text(&self,x:f32,y:f32,s:&str,n:f32,c:Color32){self.p.text(self.pt(x,y),Align2::CENTER_CENTER,s,font((n*self.k).clamp(8.,18.)),c);}
 fn bone(&self,a:G,b:G,c:Color32){self.p.line_segment([self.g(a),self.g(b)],Stroke::new(15.*self.k,self.palette.ink));self.p.line_segment([self.g(a),self.g(b)],Stroke::new(10.*self.k,c));for x in [a,b]{self.circle(x,8.,self.palette.ink);self.ring(x,6.,c);self.circle(x,2.,self.palette.base);}}
 fn arrow(&self,x:f32,y:f32,x2:f32,y2:f32,c:Color32){self.p.arrow(self.pt(x,y),self.pt(x2,y2)-self.pt(x,y),Stroke::new(2.*self.k,c));}
 fn diamond(&self,x:f32,y:f32,c:Color32){self.p.add(Shape::convex_polygon([self.pt(x,y-7.),self.pt(x+7.,y),self.pt(x,y+7.),self.pt(x-7.,y)].to_vec(),c,Stroke::NONE));}
}
pub fn picture(p:&Painter,rect:Rect,d:Demo,value:f32,choice:usize,compact:bool){
 let p=p.with_clip_rect(rect);let colors=palette(theme());let height=if d==Demo::View&&!compact{180.}else{220.};let a=Art{p:&p,r:rect,k:(rect.width()/320.).min(rect.height()/height).max(0.01),palette:colors};
 let v=value.clamp(0.,1.);let base=colors.base;
 p.rect_filled(rect,10.,base);
 // Gentle reference grid only within the demonstration field.
 for x in (20..=300).step_by(20){a.line((x as f32,22.),(x as f32,198.),0.5,colors.grid);}
 for y in (22..=198).step_by(20){a.line((20.,y as f32),(300.,y as f32),0.5,colors.grid);}
 match d {
  Demo::Native=>{}, // Advanced exercises are intentionally taught in the native editor.
  Demo::View=>{
    // Label the real workspace regions, not fictitious app controls.
    a.rect((32.,29.),(288.,184.),colors.ink);
    a.rect((33.,30.),(287.,183.),colors.card);
    a.rect((38.,34.),(106.,51.),colors.inset);
    a.rect((109.,34.),(180.,51.),colors.base);
    a.text(72.,42.5,"Setup",11.,colors.ink);
    a.text(144.5,42.5,"Animate",11.,colors.dim);
    a.rect((38.,55.),(67.,145.),colors.base);
    a.rect((70.,55.),(215.,145.),colors.inset);
    a.rect((218.,55.),(282.,145.),colors.base);
    a.rect((38.,148.),(282.,179.),colors.base);
    for (i,ico) in [icons::BONE,icons::MOVE,icons::MESH].into_iter().enumerate(){
      ico.paint(&p,a.pt(52.5,77.+i as f32*23.),13.*a.k,false,colors.dim);
    }
    if !compact{
     a.text(142.5,65.,q("Canvas","Vùng vẽ"),10.,colors.dim);
     a.text(250.,65.,q("Bones","Xương"),10.,colors.dim);
     a.text(85.,157.,q("Timeline","Dòng thời gian"),9.,colors.dim);
    }
    for (x,y) in [(225.,81.),(234.,94.),(234.,107.)] {
      a.line((x,y),(276.,y),1.2,colors.dim);
    }
    for x in [92.,129.,164.,215.,263.]{
      a.line((x,164.),(x,176.),0.8,colors.dim);a.diamond(x,170.,colors.teal);
    }
    a.line((180.,161.),(180.,178.),1.3,colors.gold);
    let z=1.+v*0.6;let c=G::new(142.,108.);
    let p0=c+G::new(-24.,20.)*z;let j=c+G::new(0.,-19.)*z;let e=c+G::new(24.,2.)*z;
    let clip=Rect::from_two_pos(a.pt(71.,70.),a.pt(214.,144.));
    let painter=a.p.with_clip_rect(clip);let art=Art{p:&painter,r:a.r,k:a.k,palette:colors};
    art.bone(p0,j,colors.teal);art.bone(j,e,colors.gold);
  }
  Demo::Pivot=>{
    let (p,j,_)=actual_fk(v);let (_,goal,_)=actual_fk(0.7);
    a.line((p.x,p.y),(goal.x,goal.y),2.,colors.dim);
    a.bone(p,j,colors.teal);a.ring(p,15.,colors.gold);
    a.line((p.x-18.,p.y),(p.x+18.,p.y),1.2,colors.gold);
    a.line((p.x,p.y-18.),(p.x,p.y+18.),1.2,colors.gold);
    a.ring(goal,11.,colors.good);
    if !compact{a.text(p.x,170.,q("Fixed pivot","Tâm cố định"),12.,colors.ink);
     a.text(goal.x,goal.y-22.,q("Target","Mục tiêu"),12.,colors.dim);}
  }
  Demo::Parent=>{
    let (p,j,tip)=actual_fk(v);let (_,_,goal)=actual_fk(0.7);
    a.bone(p,j,colors.teal);a.bone(j,tip,colors.gold);a.ring(goal,10.,colors.good);
    a.rect((207.,34.),(291.,58.),colors.card);a.rect((225.,72.),(308.,96.),colors.card);
    a.line((221.,58.),(221.,84.),1.5,colors.dim);a.line((221.,84.),(225.,84.),1.5,colors.dim);
    a.circle(G::new(219.,46.),4.,colors.teal);a.circle(G::new(237.,84.),4.,colors.gold);
    if !compact{a.text(254.,46.,q("Parent","Cha"),11.,colors.ink);a.text(274.,84.,q("Child","Con"),11.,colors.ink);}
  }
  Demo::Bind=>{
    let a0=G::new(74.,130.);let a1=G::new(190.,88.);
    a.rect((57.,75.),(202.,144.),colors.card);
    if choice!=0 {a.rect((66.,82.),(187.,137.),colors.teal);a.rect((168.,72.),(248.,112.),colors.gold);}
    a.bone(a0,a1,colors.teal);a.ring(a1,12.,colors.gold);
    if choice!=0{a.arrow(222.,147.,196.,109.,colors.dim);}
    if !compact{a.text(143.,166.,q("Bone","Xương"),12.,colors.dim);a.text(243.,158.,q("Slot","Slot"),12.,colors.ink);}
  }
  Demo::Fk=>{let (p,j,tip)=actual_fk(v);let (_,g,g2)=actual_fk(0.7);a.bone(p,j,colors.teal);a.bone(j,tip,colors.gold);a.ring(g,7.,colors.dim);a.ring(g2,11.,colors.good);a.line((p.x,p.y),(g.x,g.y),1.,colors.dim);a.text(160.,190.,&format!("{:.0}°",(-0.1-v*0.8).to_degrees()),14.,colors.ink);}
  Demo::Ik=>{let (p,j,tip,target)=actual_ik(v);let (_,_,_,goal)=actual_ik(0.7);a.bone(p,j,colors.teal);a.bone(j,tip,colors.gold);a.ring(goal,11.,colors.good);a.ring(target,9.,colors.gold);a.line((target.x-13.,target.y),(target.x+13.,target.y),1.5,colors.gold);a.line((target.x,target.y-13.),(target.x,target.y+13.),1.5,colors.gold);a.text(160.,190.,q("Target","Mục tiêu"),13.,colors.dim);}
  Demo::Layers|Demo::Skin=>{a.rect((64.,68.),(208.,148.),colors.teal);a.circle(G::new(167.,110.),22.,colors.base);if choice!=0{a.rect((118.,91.),(255.,154.),if d==Demo::Skin{colors.red}else{colors.gold});a.ring(G::new(167.,110.),12.,colors.base);}a.ring(G::new(167.,110.),5.,colors.ink);a.text(160.,186.,if choice==0{q("Base artwork","Hình gốc")}else{q("Front / alternate","Phía trước / thay thế")},13.,colors.dim);}
  Demo::Mesh|Demo::Weights=>{let w=if d==Demo::Weights{v}else{0.5};let bend=if d==Demo::Mesh{v}else{0.75};let influence=|x:usize,y:usize|if x==4&&y==1{w}else{(1.-x as f32/6.).clamp(0.,1.)};let p=|x:usize,y:usize|{
     let dx=x as f32*38.;let rest=G::new(45.+dx,89.+y as f32*22.);
     if d==Demo::Weights{
       let pivot=G::new(140.,112.);let turned=pivot+G::from_angle(-0.63).rotate(rest-pivot);
       let bone_a=influence(x,y);
       rest*bone_a+turned*(1.-bone_a)
     }else{let curve=(dx/228.).powi(2)*bend*59.;rest-G::new(0.,curve)}
   };
   for x in 0..6{for y in 0..3{let vertices=[p(x,y),p(x+1,y),p(x+1,y+1),p(x,y+1)];a.p.add(Shape::convex_polygon(vertices.iter().map(|p|a.g(*p)).collect(),if d==Demo::Weights{mix(colors.teal,colors.gold,(influence(x,y)+influence(x+1,y)+influence(x+1,y+1)+influence(x,y+1))*0.25)}else{colors.teal.gamma_multiply(0.65)},Stroke::new(0.8*a.k,colors.base)));a.p.line_segment([a.g(vertices[0]),a.g(vertices[2])],Stroke::new(0.7*a.k,colors.base));}}
   for x in 0..7{for y in 0..4{a.circle(p(x,y),2.7,if d==Demo::Weights{mix(colors.teal,colors.gold,influence(x,y))}else{colors.ink});if d==Demo::Weights{a.ring(p(x,y),3.2,colors.ink);}}}
   if d==Demo::Weights{let a1=p(4,1);a.ring(a1,9.,colors.ink);a.rect((72.,181.),(72.+176.*w,192.),colors.teal);a.rect((72.+176.*w,181.),(248.,192.),colors.gold);if !compact{a.text(112.,207.,&format!("A {:.0}%",w*100.),12.,colors.teal);a.text(208.,207.,&format!("B {:.0}%",(1.-w)*100.),12.,colors.gold);}}
  }
  Demo::Key|Demo::Timeline|Demo::Curve|Demo::Event|Demo::Loop|Demo::Strike=>{
   let y=173.;a.line((39.,y),(281.,y),1.5,colors.dim);for i in 0..=4{let x=39.+60.5*i as f32;a.line((x,y-5.),(x,y+5.),1.,colors.dim);if !compact&&d!=Demo::Strike{a.text(x,y+19.,&format!("{:.1}",i as f32*0.25),10.,colors.dim)}}
   let x=39.+242.*v;a.line((x,y-114.),(x,y+7.),1.4,colors.gold);a.diamond(39.,y,colors.teal);a.diamond(if d==Demo::Timeline{x}else{281.},y,colors.teal);
   if d==Demo::Event{a.line((160.,y-53.),(160.,y),2.,colors.gold);a.p.add(Shape::convex_polygon(vec![a.pt(160.,y-53.),a.pt(192.,y-53.),a.pt(184.,y-40.),a.pt(160.,y-40.)],colors.gold,Stroke::NONE));}
   else if d==Demo::Curve{
     let c=if choice==2{[0.35,0.,0.65,1.]}else{[0.,0.,1.,1.]};
     let path:Vec<_>=(0..=36).map(|i|{let t0=i as f32/36.;let a0=if choice==1&&i<36{0.}else{model::bezier(c,t0)};a.pt(53.+214.*t0,146.-93.*a0)}).collect();a.p.add(Shape::line(path,Stroke::new(2.5*a.k,colors.teal)));a.circle(G::new(53.+214.*v,146.-93.*sample(v,choice)),5.,colors.gold);
   }else if d==Demo::Strike{
     // A diagram of three readable animation beats, not a second rig.
     let smooth=|t:f32|{let t=t.clamp(0.,1.);t*t*(3.-2.*t)};
     let contact=smooth(v/0.5);let recover=smooth((v-0.5)/0.5);
     let reach=contact-recover;
     let base=G::new(89.,135.);
     let elbow=base+G::from_angle(-0.95+0.50*reach)*85.;
     let tip=elbow+G::from_angle(0.40-0.56*reach)*76.;
     a.bone(base,elbow,colors.teal);a.bone(elbow,tip,colors.gold);
     a.circle(tip,6.,colors.gold);
     for (time,label) in [(0.15,q("Start","Đầu")),(0.5,q("Contact","Chạm")),(0.85,q("Recover","Hồi thế"))]{
      let x=39.+242.*time;a.diamond(x,173.,colors.teal);
      if !compact{a.text(x,199.,label,10.,colors.dim);}
     }
   }
   else{let u=if d==Demo::Loop{loop_val(v)*0.5}else{sample(v,2)};let root=G::new(112.,120.);let tip=root+G::from_angle(-1.2+u*1.5)*95.;a.bone(root,tip,colors.teal);a.circle(tip,10.,colors.gold);}
  }
  Demo::Flow=>{for (i,ico) in [icons::IMAGE,icons::BONE,icons::EXPORT].into_iter().enumerate(){let x=65.+95.*i as f32;a.rect((x-30.,83.),(x+30.,137.),if i==choice{colors.ink}else{colors.card});ico.paint(&p,a.pt(x,110.),25.*a.k,false,if i==choice{colors.base}else{colors.ink});if i<2{a.arrow(x+34.,110.,x+61.,110.,colors.teal);}}a.text(160.,186.,q("Art → Rig → Game","Hình → Rig → Game"),14.,colors.dim);}
 }
}
pub fn controls(ui:&mut Ui,d:Demo,s:&mut Play,practice:bool){
 if !practice{ui.horizontal(|ui|{if icon(ui,if s.playing{icons::PAUSE}else{icons::PLAY},s.playing,30.,q("Play demonstration","Phát minh họa"),"").clicked(){s.playing=!s.playing;s.began=std::time::Instant::now();}note(ui,q("Play or scrub to see how it works.","Phát hoặc kéo để xem cách hoạt động."));});
  if s.playing{s.value=(s.began.elapsed().as_secs_f32()/3.).rem_euclid(1.);ui.ctx().request_repaint_after(std::time::Duration::from_millis(32));}
 }else{s.playing=false;}
 match d{
  Demo::Layers|Demo::Skin|Demo::Bind=>{if button(ui,if s.choice==0{q("Show alternate / front","Hiện hình thay thế / trước")}else{q("Show base","Hiện hình gốc")},false).clicked(){s.choice=1-s.choice;if s.choice==1{s.passed=true;}}}
  Demo::Flow=>{ui.horizontal_wrapped(|ui|{for (i,label) in [q("Artwork","Hình"),q("Rig manifest","Manifest rig"),q("Runtime bundle","Gói runtime")].into_iter().enumerate(){if button(ui,label,s.choice==i).clicked(){s.choice=i;}}});}
  Demo::Curve=>{ui.horizontal_wrapped(|ui|for(i,l)in [q("Linear","Tuyến tính"),q("Step","Bước"),"Bezier"].into_iter().enumerate(){if button(ui,l,s.choice==i).clicked(){s.choice=i;}});ui.add(egui::Slider::new(&mut s.value,0.0..=1.).text(q("Time","Thời gian")).show_value(true));s.passed|=s.choice==2&&s.value>0.05&&s.value<0.35;}
  Demo::View=>{ui.horizontal_wrapped(|ui|{ui.add(egui::Slider::new(&mut s.value,0.0..=1.).text(q("Zoom","Phóng")).show_value(false));ui.label(format!("{:.0}%",100.+60.*s.value));if s.value>=5./6.{s.high=true;}if button(ui,q("Fit","Vừa khung"),false).clicked(){s.value=0.;s.passed|=s.high;}});}
  _=>{let label=match d{Demo::Fk|Demo::Pivot|Demo::Parent=>q("Angle","Góc"),Demo::Ik=>q("Target","Mục tiêu"),Demo::Mesh=>q("Bend","Độ uốn"),Demo::Weights=>q("Bone A weight","Trọng số A"),Demo::Timeline=>q("Key time","Thời điểm key"),_=>q("Playhead","Con trỏ")};
   ui.add(egui::Slider::new(&mut s.value,0.0..=1.).text(label).show_value(true));
   s.passed|=match d{Demo::Fk|Demo::Pivot|Demo::Parent=>(s.value-0.7).abs()<0.06,Demo::Ik=>(s.value-0.7).abs()<0.06,Demo::Weights=>(s.value-0.25).abs()<0.03,Demo::Timeline=>(s.value-0.7).abs()<0.04,Demo::Key|Demo::Event=>(s.value-0.5).abs()<0.05,Demo::Loop|Demo::Strike=>s.value>=0.95,Demo::Mesh=>s.value>=0.75,_=>false};
  }
 }
}
pub fn passed(d:Demo,s:&Play,lesson:&str)->bool{if d==Demo::Flow{if lesson=="smock"{s.choice==1}else{s.choice==2}}else{s.passed}}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn neutral_background_and_weight_colors() {
        for t in [DARK, LIGHT] {
            let p = palette(t);
            for c in [p.base,p.card,p.inset,p.grid] {
                assert_eq!(c.r(),c.g()); assert_eq!(c.g(),c.b());
            }
            assert_eq!(mix(p.teal,p.gold,1.),p.teal);
            assert_eq!(mix(p.teal,p.gold,0.),p.gold);
            assert_ne!(mix(p.teal,p.gold,0.25),mix(p.teal,p.gold,0.75));
        }
    }
    #[test]
    fn isolated_pivot_and_parent_preserve_lengths() {
        let (a0,b0,c0)=actual_fk(0.);
        let (a1,b1,c1)=actual_fk(0.7);
        assert_eq!(a0,a1);
        assert!((a0.distance(b0)-a1.distance(b1)).abs()<1e-4);
        assert!((b0.distance(c0)-b1.distance(c1)).abs()<1e-4);
        assert_ne!(b0,b1);assert_ne!(c0,c1);
    }
}
