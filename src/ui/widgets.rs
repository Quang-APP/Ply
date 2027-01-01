use super::{motion::{self,Icon,Motion},sheets::Family,theme::*};
use egui::{Align,Align2,Color32,Id,Layout,Rect,Response,Sense,Stroke,Ui,UiBuilder,vec2,pos2};

pub fn child(ui:&mut Ui, id:impl std::hash::Hash+std::fmt::Debug, rect:Rect)->Ui{
    let mut sub=ui.new_child(UiBuilder::new().id_salt(id).max_rect(rect).layout(Layout::top_down(Align::Min)));
    sub.set_clip_rect(rect.intersect(ui.clip_rect()));sub
}
pub fn tip(r:Response,name:&str,key:&str)->Response{
    let enabled=r.enabled();r.widget_info(||egui::WidgetInfo::labeled(egui::Role::Button,enabled,name));
    let show=|ui:&mut Ui|{ui.horizontal(|ui|{ui.label(egui::RichText::new(name).font(bold(13.)));if !key.is_empty(){ui.add_space(8.);ui.label(egui::RichText::new(key).font(font(11.)).color(theme().dim).background_color(theme().raised));}});};
    if enabled{r.on_hover_ui(show)}else{r.on_disabled_hover_ui(show)}
}
/// Chosen, an icon lies on a tile of its own colour; a disabled one fades and keeps its place.
fn icon_palette(t:Theme,family:Family,on:bool,hovered:bool,enabled:bool)->(Color32,Color32){
    if !enabled{return (if on{t.raised}else{Color32::TRANSPARENT},t.dim.gamma_multiply(0.5))}
    (if on{t.tile(family)}else if hovered{t.hover}else{Color32::TRANSPARENT},t.icon)
}
fn tint(c:Color32,amount:f32)->Color32{Color32::from_rgba_unmultiplied(c.r(),c.g(),c.b(),(amount.clamp(0.,1.)*255.).round()as u8)}
fn mix(a:Color32,b:Color32,t:f32)->Color32{let ch=|x:u8,y:u8|((x as f32+(y as f32-x as f32)*t).round())as u8;Color32::from_rgb(ch(a.r(),b.r()),ch(a.g(),b.g()),ch(a.b(),b.b()))}
fn icon_paint(t:Theme,family:Family,on:bool,enabled:bool,m:Motion,calm:bool)->(Color32,Color32,f32){
 let(base,fg)=icon_palette(t,family,on,false,enabled);if !enabled{return(base,fg,0.)}
 let bg=if on{mix(base,fg,m.hover*0.035+m.press*0.055)}else{tint(mix(t.hover,t.icon,m.press*0.12),m.hover.max(m.press).max(m.settling*0.25))};
 let inset=if calm{0.}else{m.press*0.8+if on{m.settling*1.2}else{0.}};
 (bg,fg,inset)
}
pub fn icon(ui:&mut Ui,i:Icon,on:bool,size:f32,name:&str,key:&str)->Response{
    icon_slot(ui,i,on,vec2(size,size),size,size*0.6,name,key)
}
/// A fixed-height slot separates row geometry, painted background and optical
/// glyph size. Mixed-width toolbars must reserve their complete row height
/// from the first item, rather than let a later taller item shift its baseline.
pub fn icon_slot(ui:&mut Ui,i:Icon,on:bool,target:egui::Vec2,paint_size:f32,glyph_size:f32,name:&str,key:&str)->Response{
    let t=theme();let(r,resp)=ui.allocate_exact_size(target,Sense::click());let calm=ui.style().animation_time==0.;
    let m=motion::interaction(&resp,on,calm);let(bg,fg,inset)=icon_paint(t,i.family(),on,resp.enabled(),m,calm);
    let paint=Rect::from_center_size(r.center(),vec2(paint_size,paint_size));
    ui.painter().rect_filled(paint.shrink(inset),paint_size*0.24,bg);
    i.live(ui.painter(),&resp,r.center(),glyph_size,on,fg);tip(resp,name,key)
}
pub fn button(ui:&mut Ui,name:&str,primary:bool)->Response{button_with_key(ui,name,primary,"")}
pub fn button_with_key(ui:&mut Ui,name:&str,primary:bool,key:&str)->Response{
    let t=theme();let g=ui.painter().layout_no_wrap(name.into(),bold(13.),Color32::PLACEHOLDER);
    let w=(g.size().x+26.).min(ui.available_width().max(30.));let(r,resp)=ui.allocate_exact_size(vec2(w,32.),Sense::click());
    let (bg,fg)=if primary{(t.on,t.on_text)}else{(if resp.hovered(){t.hover}else{t.raised},t.text)};
    let(bg,fg)=if ui.is_enabled(){(bg,fg)}else{(t.raised.gamma_multiply(0.6),t.dim)};
    ui.painter().rect_filled(r.shrink(if resp.is_pointer_button_down_on(){0.7}else{0.}),8.,bg);
    ui.painter().with_clip_rect(r).galley(r.center()-g.size()*0.5,g,fg);
    tip(resp,name,key)
}
pub fn button_icon(ui:&mut Ui,i:Icon,name:&str,primary:bool)->Response{
    let t=theme();let g=ui.painter().layout_no_wrap(name.into(),bold(13.),Color32::PLACEHOLDER);
    let(r,resp)=ui.allocate_exact_size(vec2(g.size().x+48.,32.),Sense::click());let m=motion::hover(&resp,ui.style().animation_time==0.);
    let(bg,fg)=if primary{(mix(t.on,if t.dark{Color32::WHITE}else{Color32::BLACK},m.hover*0.16),t.on_text)}else{(mix(t.raised,t.hover,m.hover),t.text)};
    let(bg,fg)=if ui.is_enabled(){(bg,fg)}else{(t.raised.gamma_multiply(0.6),t.dim)};
    ui.painter().rect_filled(r.shrink(if resp.is_pointer_button_down_on(){0.7}else{0.}),9.,bg);
    let at=pos2(r.left()+20.,r.center().y);if primary{i.live_plain(ui.painter(),&resp,at,18.,fg)}else{i.live(ui.painter(),&resp,at,18.,false,fg)}ui.painter().galley(pos2(r.left()+35.,r.center().y-g.size().y*0.5),g,fg);
    resp.widget_info(||egui::WidgetInfo::labeled(egui::Role::Button,true,name));resp
}
pub fn title(ui:&mut Ui,s:&str){ui.label(egui::RichText::new(s).font(bold(13.)).color(theme().text));}
pub fn note(ui:&mut Ui,s:&str){ui.add(egui::Label::new(egui::RichText::new(s).font(font(12.)).color(theme().dim)).wrap());}
pub fn rule(ui:&mut Ui){let(r,_)=ui.allocate_exact_size(vec2(ui.available_width(),7.),Sense::hover());ui.painter().hline(r.x_range(),r.center().y,Stroke::new(1.,theme().line));}
pub fn row(ui:&mut Ui,name:&str,indent:f32,selected:bool,i:Option<Icon>,height:f32)->Response{
 let t=theme();let(r,resp)=ui.allocate_exact_size(vec2(ui.available_width().max(50.),height),Sense::click());
 let m=motion::hover(&resp,ui.style().animation_time==0.);
 if selected||m.hover>0.{ui.painter().rect_filled(r,7.,if selected{t.raised}else{tint(t.hover,m.hover)});}
 if selected{ui.painter().rect_filled(Rect::from_min_size(r.left_top()+vec2(1.,4.),vec2(2.,(r.height()-8.).max(0.))),1.,t.on);}
 let mut x=r.left()+8.+indent.min(60.);if let Some(i)=i{i.live(ui.painter(),&resp,pos2(x+8.,r.center().y),16.,selected,if resp.enabled(){t.icon}else{t.dim.gamma_multiply(0.5)});x+=22.;}
 let space=(r.right()-x-6.).max(10.);let mut s=name.chars().take(120).collect::<String>();
 while s.chars().count()>2&&ui.painter().layout_no_wrap(s.clone(),font(13.),t.text).size().x>space{s.pop();if !s.ends_with('…'){let mut c=s.chars();c.next_back();s=format!("{}…",c.as_str());}}
 let p=ui.painter().with_clip_rect(r);p.text(pos2(x,r.center().y),Align2::LEFT_CENTER,s,font(13.),t.text);
 tip(resp,name,"")
}
/// Floating anchored menu. Does not allocate layout space; egui clamps it into the viewport.
pub fn popup<R>(from:&Response,width:f32,add:impl FnOnce(&mut Ui)->R)->Option<R>{
    let t=theme();egui::Popup::from_toggle_button_response(from)
        .align(egui::RectAlign::BOTTOM_START).gap(6.).width(width)
        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
        .frame(egui::Frame::new().fill(t.panel).corner_radius(12).stroke(Stroke::new(1.,t.line)).inner_margin(6).shadow(shadow()))
        .show(|ui|{ui.set_width(width);ui.spacing_mut().item_spacing.y=1.;add(ui)}).map(|x|x.inner)
}
pub fn combo<T:Clone+PartialEq>(ui:&mut Ui,id:impl std::hash::Hash+std::fmt::Debug,value:&mut T,items:&[(T,String)],width:f32)->bool{
 let current=items.iter().find(|(v,_)|v==value).map(|(_,n)|n.as_str()).unwrap_or("—");
 let mut changed=false;
 egui::ComboBox::from_id_salt(id).selected_text(current).width(width.min(ui.available_width().max(50.))).show_ui(ui,|ui|{
    ui.set_max_height(250.);
    egui::ScrollArea::vertical().max_height(245.).show(ui,|ui|{
       for (v,n) in items{if ui.selectable_label(*value==*v,n).clicked(){*value=v.clone();changed=true;ui.close();}}
    });
 });changed
}
pub fn segment(ui:&mut Ui,a:&str,b:&str,selected:bool)->Option<bool>{
 let t=theme();let w=ui.available_width().min(184.).max(90.);let (r,_)=ui.allocate_exact_size(vec2(w,28.),Sense::hover());ui.painter().rect_filled(r,8.,t.raised);
 let mut choice=None;for (i,label) in [a,b].into_iter().enumerate(){let q=Rect::from_min_max(pos2(r.left()+i as f32*w/2.,r.top()),pos2(r.left()+(i+1)as f32*w/2.,r.bottom()));
 let response=ui.interact(q,Id::unique((r.min.x.to_bits(),r.min.y.to_bits(),label)),Sense::click());let on=selected==(i==1);if on{ui.painter().rect_filled(q.shrink(1.5),7.,t.chosen());}
 ui.painter().text(q.center(),Align2::CENTER_CENTER,label,bold(12.),if on||response.hovered(){t.text}else{t.dim});if response.clicked(){choice=Some(i==1)}}choice
}

/// Native menu row with a semantic icon and real trailing shortcut keycap.
pub fn menu_row(ui:&mut Ui,name:&str,key:&str,i:Option<Icon>)->Response{
 let t=theme();let(r,resp)=ui.allocate_exact_size(vec2(ui.available_width(),30.),Sense::click());
 let m=motion::hover(&resp,ui.style().animation_time==0.);if m.hover>0.{ui.painter().rect_filled(r,7.,tint(t.hover,m.hover));}
 let mut left=r.left()+9.;if let Some(i)=i{i.live(ui.painter(),&resp,pos2(left+7.,r.center().y),17.,false,if resp.enabled(){t.icon}else{t.dim.gamma_multiply(0.5)});left+=24.;}
 let right=if key.is_empty(){r.right()-8.}else{let g=ui.painter().layout_no_wrap(key.into(),font(11.),t.dim);let q=Rect::from_center_size(pos2(r.right()-8.-(g.size().x+10.)*0.5,r.center().y),vec2(g.size().x+10.,18.));ui.painter().rect_filled(q,5.,t.raised);ui.painter().galley(q.center()-g.size()*0.5,g,t.dim);q.left()-5.};
 ui.painter().with_clip_rect(Rect::from_min_max(pos2(left,r.top()),pos2(right.max(left),r.bottom()))).text(pos2(left,r.center().y),Align2::LEFT_CENTER,name,font(13.),t.text);
 tip(resp,name,key)
}

/// Non-clickable semantic glyph used to label a numeric row.
pub fn glyph(ui:&mut Ui,i:Icon,label:&str){
 let(r,resp)=ui.allocate_exact_size(vec2(23.,24.),Sense::hover());i.paint(ui.painter(),r.center(),16.,false,theme().icon);resp.on_hover_text(label);
}

#[cfg(test)]
mod tests{
 use super::*;
 fn luminance(c:Color32)->f64{
  let linear=|x:u8|{let x=f64::from(x)/255.;if x<=0.04045{x/12.92}else{((x+0.055)/1.055).powf(2.4)}};
  0.2126*linear(c.r())+0.7152*linear(c.g())+0.0722*linear(c.b())
 }
 fn contrast(a:Color32,b:Color32)->f64{let(a,b)=(luminance(a),luminance(b));(a.max(b)+0.05)/(a.min(b)+0.05)}
 #[test]fn text_reads_on_everything_it_lies_on(){
  for t in [DARK,LIGHT]{
   for surface in [t.panel,t.raised,t.hover,t.chosen()]{assert!(contrast(t.text,surface)>=4.5);assert!(contrast(t.icon,surface)>=4.5);}
   assert!(contrast(t.on_text,t.on)>=3.5,"{}",contrast(t.on_text,t.on));assert!(contrast(t.dim,t.panel)>=4.0);
   for f in [Family::Bones,Family::Cuts,Family::Time,Family::Motion,Family::Files,Family::Plain]{
    let(bg,ink)=icon_palette(t,f,true,true,true);assert_eq!(bg,t.tile(f));assert!(contrast(ink,bg)>=4.5);assert_ne!(bg,t.hover);
    assert_eq!(icon_palette(t,f,false,false,true).0,Color32::TRANSPARENT);
    assert_ne!(icon_palette(t,f,true,false,false).0,t.tile(f));assert!(icon_palette(t,f,false,false,false).1.a()<200);
   }
  }
 }
 #[test]fn transition_keeps_icon_geometry(){
  for t in [DARK,LIGHT]{for n in 0..=10{let v=n as f32/10.;let m=Motion{hover:v,press:v,settling:v};
   let(bg,fg,inset)=icon_paint(t,Family::Time,true,true,m,false);assert_eq!(fg,t.icon);assert!(contrast(bg,fg)>=4.);assert!((0.0..=2.0).contains(&inset));
   let(_,fg,inset)=icon_paint(t,Family::Time,false,true,m,false);assert_eq!(fg,t.icon);assert!((0.0..=0.8).contains(&inset));
   assert_eq!(icon_paint(t,Family::Time,true,true,m,true).2,0.);
  }}
 }
}
