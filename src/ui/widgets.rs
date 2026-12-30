use super::{motion::Icon,theme::*};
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
/// The inactive/toggled distinction is a fill, not a low-opacity glyph.
/// Disabled controls retain muted ink and egui's disabled painter treatment.
fn icon_palette(t:Theme,on:bool,hovered:bool,enabled:bool)->(Color32,Color32){
    if !enabled{return (if on{t.raised}else{Color32::TRANSPARENT},t.dim)}
    if on{(t.on,t.on_text)}else{(if hovered{t.hover}else{Color32::TRANSPARENT},t.icon)}
}
pub fn icon(ui:&mut Ui,i:Icon,on:bool,size:f32,name:&str,key:&str)->Response{
    let t=theme();let(r,resp)=ui.allocate_exact_size(vec2(size,size),Sense::click());
    let(bg,fg)=icon_palette(t,on,resp.hovered(),resp.enabled());
    ui.painter().rect_filled(r.shrink(if resp.is_pointer_button_down_on(){1.}else{0.}),size*0.24,bg);
    i.paint(ui.painter(),r.center(),size*0.56,on,fg);tip(resp,name,key)
}
pub fn button(ui:&mut Ui,name:&str,primary:bool)->Response{button_with_key(ui,name,primary,"")}
pub fn button_with_key(ui:&mut Ui,name:&str,primary:bool,key:&str)->Response{
    let t=theme();let g=ui.painter().layout_no_wrap(name.into(),bold(13.),Color32::PLACEHOLDER);
    let w=(g.size().x+26.).min(ui.available_width().max(30.));let(r,resp)=ui.allocate_exact_size(vec2(w,32.),Sense::click());
    let (bg,fg)=if primary{(t.on,t.on_text)}else{(if resp.hovered(){t.hover}else{t.raised},t.text)};
    let(bg,fg)=if ui.is_enabled(){(bg,fg)}else{(bg.gamma_multiply(0.45),fg.gamma_multiply(0.45))};
    ui.painter().rect_filled(r.shrink(if resp.is_pointer_button_down_on(){0.7}else{0.}),8.,bg);
    ui.painter().with_clip_rect(r).galley(r.center()-g.size()*0.5,g,fg);
    tip(resp,name,key)
}
pub fn title(ui:&mut Ui,s:&str){ui.label(egui::RichText::new(s).font(bold(13.)).color(theme().text));}
pub fn note(ui:&mut Ui,s:&str){ui.add(egui::Label::new(egui::RichText::new(s).font(font(12.)).color(theme().dim)).wrap());}
pub fn rule(ui:&mut Ui){let(r,_)=ui.allocate_exact_size(vec2(ui.available_width(),7.),Sense::hover());ui.painter().hline(r.x_range(),r.center().y,Stroke::new(1.,theme().line));}
pub fn row(ui:&mut Ui,name:&str,indent:f32,selected:bool,i:Option<Icon>,height:f32)->Response{
 let t=theme();let(r,resp)=ui.allocate_exact_size(vec2(ui.available_width().max(50.),height),Sense::click());
 if selected||resp.hovered(){ui.painter().rect_filled(r,7.,if selected{t.raised}else{t.hover});}
 if selected{ui.painter().rect_filled(Rect::from_min_size(r.left_top()+vec2(1.,4.),vec2(2.,(r.height()-8.).max(0.))),1.,t.on);}
 let mut x=r.left()+8.+indent.min(60.);if let Some(i)=i{i.paint(ui.painter(),pos2(x+8.,r.center().y),16.,selected,if resp.enabled(){t.icon}else{t.dim});x+=22.;}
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
 let response=ui.interact(q,Id::unique((r.min.x.to_bits(),r.min.y.to_bits(),label)),Sense::click());let on=selected==(i==1);if on{ui.painter().rect_filled(q.shrink(1.5),7.,t.on);}
 ui.painter().text(q.center(),Align2::CENTER_CENTER,label,bold(12.),if on{t.on_text}else{t.dim});if response.clicked(){choice=Some(i==1)}}choice
}

/// Native menu row with a semantic icon and real trailing shortcut keycap.
pub fn menu_row(ui:&mut Ui,name:&str,key:&str,i:Option<Icon>)->Response{
 let t=theme();let(r,resp)=ui.allocate_exact_size(vec2(ui.available_width(),30.),Sense::click());
 if resp.hovered()&&resp.enabled(){ui.painter().rect_filled(r,7.,t.hover);}
 let mut left=r.left()+9.;if let Some(i)=i{i.paint(ui.painter(),pos2(left+7.,r.center().y),16.,false,if resp.enabled(){t.icon}else{t.dim});left+=22.;}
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
 #[test]fn enabled_icon_palette_has_contrast_in_all_surfaces_and_states(){
  for t in [DARK,LIGHT]{
   for surface in [t.panel,t.table,t.raised,t.hover]{
    let(bg,ink)=icon_palette(t,false,false,true);assert_eq!(bg,Color32::TRANSPARENT);assert_eq!(ink.a(),255);assert!(contrast(ink,surface)>=3.0);
   }
   for on in [false,true]{let(bg,ink)=icon_palette(t,on,true,true);assert_eq!(ink.a(),255);assert!(contrast(ink,bg)>=3.0);}
   let(bg,ink)=icon_palette(t,true,false,true);assert_eq!(bg,t.on);assert!(contrast(ink,bg)>=3.0);assert_ne!(ink,t.icon);
   let(bg,ink)=icon_palette(t,false,true,false);assert_eq!(bg,Color32::TRANSPARENT);assert_ne!(ink,t.icon);
   let(bg,ink)=icon_palette(t,true,true,false);assert_ne!(bg,t.on);assert_eq!(ink,t.dim);
  }
 }
}
