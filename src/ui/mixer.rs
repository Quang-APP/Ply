//! Native mixer workspace, integrated into the existing timeline allocation.
use ply::{model::Id,mixing::*};
use super::{editor::Editor,i18n::tr,icons,theme::*,widgets::*};
use egui::{Align2,Rect,Stroke,Ui,Sense,pos2,vec2};

fn drag(ui:&mut Ui,value:&mut f32,range:std::ops::RangeInclusive<f32>,label:&str,suffix:&str)->egui::Response{
 ui.add_sized([70.,25.],egui::DragValue::new(value).range(range).speed(0.01).max_decimals(2).suffix(suffix)).on_hover_text(label)
}
fn directional_pad(ui:&mut Ui,points:&[DirectionPoint],x:&mut f32,y:&mut f32,changed:&mut bool,gesture:&mut bool){
 let w=ui.available_width().min(188.).max(120.);let h=if ui.clip_rect().height()<220.{64.}else{100.};let(r,resp)=ui.allocate_exact_size(vec2(w,h),Sense::click_and_drag());let q=r.shrink(10.);let t=theme();
 ui.painter().rect_filled(r,4.,t.table);
 ui.painter().line_segment([pos2(q.left(),q.center().y),pos2(q.right(),q.center().y)],Stroke::new(1.,t.line));ui.painter().line_segment([pos2(q.center().x,q.top()),pos2(q.center().x,q.bottom())],Stroke::new(1.,t.line));
 let point=|x:f32,y:f32|pos2(q.center().x+x*q.width()*0.5,q.center().y-y*q.height()*0.5);
 for (i,p) in points.iter().enumerate(){let at=point(p.x,p.y);ui.painter().circle_filled(at,3.5,t.dim);ui.painter().text(at+vec2(6.,0.),Align2::LEFT_CENTER,(i+1).to_string(),font(11.),t.dim);}
 let at=point(*x,*y);ui.painter().circle_filled(at,5.,t.on);
 if (resp.clicked()||resp.dragged())&&let Some(p)=resp.interact_pointer_pos(){*x=((p.x-q.center().x)/(q.width()*0.5)).clamp(-1.,1.);*y=((q.center().y-p.y)/(q.height()*0.5)).clamp(-1.,1.);*changed=true;*gesture|=resp.dragged();}
 ui.horizontal(|ui|{ui.label(format!("X {:.2}",*x));ui.label(format!("Y {:.2}",*y));if icon(ui,icons::RESET,false,25.,tr("Center"),"").clicked(){*x=0.;*y=0.;*changed=true;}});
}
fn directional_points(ui:&mut Ui,points:&mut Vec<DirectionPoint>,x:f32,y:f32,clips:&[(Id,String)],changed:&mut bool,gesture:&mut bool){
 let weights=directional_weights(points,x,y);
 let mut remove=None;
 for (i,p) in points.iter_mut().enumerate(){
  ui.push_id(i,|ui|{ui.horizontal(|ui|{
   ui.label(format!("{} · {:02.0}%",i+1,weights[i]*100.));
   *changed|=combo(ui,"point-clip",&mut p.animation,clips,90.);
   for (v,label) in [(&mut p.x,"X"),(&mut p.y,"Y")]{let r=drag(ui,v,-1.0..=1.0,label,"");*changed|=r.changed();*gesture|=r.dragged();}
   if icon(ui,icons::X,false,23.,tr("Remove blend point"),"").clicked(){remove=Some(i);}
  });});
 }
 if let Some(i)=remove{if points.len()>2{points.remove(i);*changed=true;}}
 if points.len()<MAX_POINTS&&button(ui,tr("Add blend point"),false).clicked(){
  if let Some((animation,_))=clips.first(){let options=[(0.,0.),(-1.,-1.),(1.,-1.),(-1.,1.),(1.,1.),(0.,-1.),(0.,1.),(-1.,0.),(1.,0.)];if let Some((x,y))=options.into_iter().find(|(x,y)|!points.iter().any(|p|p.x==*x&&p.y==*y)){points.push(DirectionPoint{animation:animation.clone(),x,y});*changed=true;}}
 }
}
fn directional(ui:&mut Ui,points:&mut Vec<DirectionPoint>,x:&mut f32,y:&mut f32,clips:&[(Id,String)],changed:&mut bool,gesture:&mut bool){
 if ui.available_width()>=580.{
  ui.horizontal_top(|ui|{
   ui.vertical(|ui|{ui.set_width(190.);directional_pad(ui,points,x,y,changed,gesture);});
   ui.vertical(|ui|{directional_points(ui,points,*x,*y,clips,changed,gesture);});
  });
 }else{directional_pad(ui,points,x,y,changed,gesture);directional_points(ui,points,*x,*y,clips,changed,gesture);}
}
pub fn show(e:&mut Editor,ui:&mut Ui,r:Rect){
 let t=theme();ui.horizontal(|ui|{
  if icon_slot(ui,icons::LEFT,false,vec2(29.,31.),29.,16.,tr("Back to keyframes"),"Esc").clicked(){e.toggle_mixer();return}
  glyph(ui,icons::BLEND,tr("Animation mixer"));title(ui,tr("Mixer"));
  ui.add_enabled_ui(e.selected_mix().is_some(),|ui|{if icon_slot(ui,if e.playing{icons::PAUSE}else{icons::PLAY},e.playing,vec2(31.,31.),29.,16.,tr("Play / pause"),"Space").clicked(){e.playing=!e.playing;e.frame_time=std::time::Instant::now();}});
  let mut id=e.mix_id.clone();let choices=e.project.scene.mixes.iter().map(|m|(Some(m.id.clone()),m.name.clone())).collect::<Vec<_>>();
  if combo(ui,"mix-select",&mut id,&choices,110.){e.mix_id=id;e.time=0.;e.pose_dirty=true;e.texture_dirty=true;}
  if icon_slot(ui,icons::PLUS,false,vec2(26.,31.),26.,16.,tr("New mix"),"").clicked(){e.add_mix();}
  ui.add_enabled_ui(e.selected_mix().is_some(),|ui|{if icon_slot(ui,icons::TRASH,false,vec2(26.,31.),26.,16.,tr("Delete mix"),"").clicked(){e.remove_mix();}});
  let mut time=e.time;let d=e.duration();let width=(ui.available_width()-78.).clamp(45.,280.);
  if ui.add_sized([width,25.],egui::Slider::new(&mut time,0.0..=d).show_value(false)).on_hover_text(tr("Playhead time")).changed(){e.playing=false;e.set_time(time);}
  ui.label(egui::RichText::new(format!("{:.2} s",e.time)).font(font(12.)).color(t.dim));
 });
 if !e.mix_open{return}
 let Some(mut mix)=e.selected_mix().cloned()else{note(ui,tr("Create a mix to layer clips without changing their keys."));return};
 let mut changed=false;let mut gesture=false;
 let clips=e.project.scene.animations.iter().map(|a|(a.id.clone(),a.name.clone())).collect::<Vec<_>>();
 let bones=e.project.scene.bones.iter().map(|b|(b.id.clone(),b.name.clone())).collect::<Vec<_>>();
 let available=(r.bottom()-ui.cursor().top()).max(35.);
 egui::ScrollArea::vertical().id_salt("mix-layers").max_height(available).auto_shrink([false,false]).show(ui,|ui|{
  ui.horizontal(|ui|{
   let name=ui.add_sized([130.,25.],egui::TextEdit::singleline(&mut mix.name)).on_hover_text(tr("Name"));changed|=name.changed();
   ui.label(tr("Duration"));let mut duration=mix.duration;
   let r=drag(ui,&mut duration,0.01..=3600.,tr("Duration")," s");if r.changed(){
    let min_duration=mix.layers.iter().map(|l|l.start+0.01).fold(0.01,f32::max);mix.duration=duration.max(min_duration);
    for l in &mut mix.layers{if let Some(end)=&mut l.end{*end=(*end).clamp(l.start+0.001,mix.duration);}let span=l.end.unwrap_or(mix.duration)-l.start;l.fade_in=l.fade_in.min(span);l.fade_out=l.fade_out.min(span);}
    changed=true;gesture|=r.dragged();
   }
   if icon(ui,icons::LOOP,mix.looping,26.,tr("Loop"),"").clicked(){mix.looping=!mix.looping;changed=true;}
   if mix.layers.len()<MAX_LAYERS&&icon(ui,icons::LAYER_PLUS,false,26.,tr("Add layer"),"").clicked(){if let Some((id,_))=clips.first(){mix.layers.push(MixLayer::clip(id.clone()));changed=true;}}
  });
  let mut order=None;let mut remove=None;let count=mix.layers.len();
  for (i,l) in mix.layers.iter_mut().enumerate(){ui.push_id(i,|ui|{
   rule(ui);
   ui.horizontal_wrapped(|ui|{
    ui.label(egui::RichText::new(format!("{:02}",i+1)).font(bold(12.)).color(t.dim));glyph(ui,icons::LAYERS,tr("Layer"));
    let mut kind=matches!(l.source,MixSource::Directional{..});let opts=[(false,tr("Clip").into()),(true,tr("2D blend").into())];
    if combo(ui,"source",&mut kind,&opts,82.){l.source=if kind{let a=clips.first().unwrap().0.clone();let b=clips.get(1).unwrap_or(&clips[0]).0.clone();MixSource::Directional{points:vec![DirectionPoint{animation:a,x:-1.,y:0.},DirectionPoint{animation:b,x:1.,y:0.}],x:0.,y:0.}}else{MixSource::Clip{animation:clips.first().unwrap().0.clone()}};changed=true;}
    if let MixSource::Clip{animation}=&mut l.source{changed|=combo(ui,"clip",animation,&clips,105.);}
    let modes=[(MixMode::Override,tr("Override").into()),(MixMode::Additive,tr("Additive").into())];changed|=combo(ui,"mode",&mut l.mode,&modes,88.);
    let response=ui.add_sized([100.,25.],egui::Slider::new(&mut l.weight,0.0..=1.0).show_value(true)).on_hover_text(tr("Layer weight"));changed|=response.changed();gesture|=response.dragged();
    let mask=icon(ui,icons::BONE,l.mask.is_some(),27.,tr("Bone mask"),"");popup(&mask,210.,|ui|{
     if menu_row(ui,tr("All bones"),"",l.mask.is_none().then_some(icons::CHECK)).clicked(){l.mask=None;changed=true;ui.close();}
     if menu_row(ui,tr("Clear mask"),"",l.mask.as_ref().is_some_and(Vec::is_empty).then_some(icons::CHECK)).clicked(){l.mask=Some(vec![]);changed=true;ui.close();}
     egui::ScrollArea::vertical().max_height(190.).auto_shrink([false,true]).scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysVisible).show(ui,|ui|{for (id,name) in &bones{
      let on=l.mask.as_ref().is_some_and(|roots|roots.contains(id));if menu_row(ui,name,"",on.then_some(icons::CHECK)).clicked(){let roots=l.mask.get_or_insert_with(Vec::new);if on{roots.retain(|x|x!=id)}else{roots.push(id.clone())}changed=true;}
     }});
    });
    if i>0&&icon(ui,icons::LEFT,false,25.,tr("Move layer earlier"),"").clicked(){order=Some((i,i-1))}
    if i+1<count&&icon(ui,icons::RIGHT,false,25.,tr("Move layer later"),"").clicked(){order=Some((i,i+1))}
    if count>1&&icon(ui,icons::TRASH,false,25.,tr("Remove layer"),"").clicked(){remove=Some(i)}
    let details=icon(ui,icons::SETTINGS,false,25.,tr("Layer timing"),"");
    popup(&details,210.,|ui|{
     for (label,value,min,max,suffix) in [(tr("Start"),&mut l.start,0.,(l.end.unwrap_or(mix.duration)-0.001).max(0.)," s"),(tr("Rate"),&mut l.rate,0.,8.,"×"),(tr("Phase"),&mut l.phase,-8.,8.,"")]{ui.horizontal(|ui|{ui.label(label);let r=drag(ui,value,min..=max,label,suffix);changed|=r.changed();gesture|=r.dragged();});}
     let mut end=l.end.unwrap_or(mix.duration);ui.horizontal(|ui|{ui.label(tr("End"));let r=drag(ui,&mut end,(l.start+0.001)..=mix.duration,tr("End")," s");if r.changed(){l.end=Some(end);changed=true;gesture|=r.dragged();}if icon(ui,icons::RESET,false,23.,tr("Use mix duration"),"").clicked(){l.end=None;changed=true;}});
     let span=l.end.unwrap_or(mix.duration)-l.start;l.fade_in=l.fade_in.min(span);l.fade_out=l.fade_out.min(span);
     for (label,value) in [(tr("Fade in"),&mut l.fade_in),(tr("Fade out"),&mut l.fade_out)]{ui.horizontal(|ui|{ui.label(label);let r=drag(ui,value,0.0..=span,label," s");changed|=r.changed();gesture|=r.dragged();});}
    });
    if ui.available_width()>=115.{
     let width=ui.available_width().min(640.);let(r,resp)=ui.allocate_exact_size(vec2(width,25.),Sense::click_and_drag());let p=ui.painter();p.rect_filled(r,4.,t.table);
     let duration=mix.duration;let seconds=l.end.unwrap_or(duration);
     let at=|x:f32|r.left()+x/duration*r.width();
     for n in 1..4{let x=at(duration*n as f32/4.);p.vline(x,r.y_range(),Stroke::new(0.7,t.line));}
     let alpha=if l.mode==MixMode::Additive{egui::Color32::from_rgb(190,131,75)}else{egui::Color32::from_rgb(65,146,155)};
     let y=r.bottom()-3.;let top=y-(r.height()-6.)*l.weight.max(0.05);
     let coords=[pos2(at(l.start),y),pos2(at(l.start+l.fade_in),top),pos2(at(seconds-l.fade_out),top),pos2(at(seconds),y)];
     if l.fade_in+l.fade_out<=seconds-l.start{p.add(egui::Shape::convex_polygon(coords.to_vec(),alpha,Stroke::NONE));}else{
      let meet=l.start+(seconds-l.start)*l.fade_in/(l.fade_in+l.fade_out);let peak=y-(y-top)*(seconds-l.start)/(l.fade_in+l.fade_out);p.add(egui::Shape::convex_polygon(vec![coords[0],pos2(at(meet),peak),coords[3]],alpha,Stroke::NONE));
     }
     let x=at(e.time);p.vline(x,r.y_range(),Stroke::new(1.3,t.on));
     let from=resp.interact_pointer_pos();if (resp.clicked()||resp.dragged())&&let Some(pos)=from{e.playing=false;e.set_time(((pos.x-r.left())/r.width()*duration).clamp(0.,duration));}
     resp.on_hover_text(format!("{}: {:.2}–{:.2} s · {} {:.0}%",tr("Layer timing"),l.start,seconds,tr("Weight"),l.weight*100.));
    }
   });
   if let MixSource::Directional{points,x,y}=&mut l.source{directional(ui,points,x,y,&clips,&mut changed,&mut gesture);}
  });}
  if let Some((a,b))=order{mix.layers.swap(a,b);changed=true;}
  if let Some(i)=remove{mix.layers.remove(i);changed=true;}
  if !e.status.is_empty(){note(ui,&e.status);}else{note(ui,tr("Mixer preview · edit source keys in Animate."));}
 });
 if changed{e.change_mix(mix,gesture);e.set_time(e.time);}
}
