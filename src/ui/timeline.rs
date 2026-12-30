use ply::model::*;
use super::{editor::{Editor,Mode,Selection,TimelineDrag,Dialog},icons,i18n::tr,theme::*,widgets::*};
use egui::{Align2,Color32,Context,Rect,Stroke,Ui,pos2,vec2};

fn property_title(p:Property)->&'static str{match p{Property::X=>"X",Property::Y=>"Y",Property::Rotation=>tr("Rotation"),Property::ScaleX=>tr("Scale X"),Property::ScaleY=>tr("Scale Y")}}
struct Axis{left:f32,right:f32,start:f32,span:f32}
impl Axis{fn x(&self,time:f32)->f32{self.left+(time-self.start)/self.span.max(0.001)*(self.right-self.left)}fn time(&self,x:f32)->f32{self.start+(x-self.left)/(self.right-self.left).max(1.)*self.span}}
fn jump(e:&mut Editor,dir:i8){
 let dur=e.duration();let t=e.time;let time=match dir{-2=>0.,2=>dur,-1|1=>{
  let mut target=if dir<0{0.0f32}else{dur};
  if let Some(a)=e.current_animation(){
   let selected=e.key.map(|k|k.track);let selected_bone=e.selected_bone();
   for (i,track) in a.tracks.iter().enumerate(){
    if selected.is_some_and(|s|s!=i)||selected.is_none()&&e.only_selected&&selected_bone.as_ref()!=Some(&track.bone){continue}
    for k in &track.keys{if dir<0&&k.time<t-0.0001{target=target.max(k.time);}else if dir>0&&k.time>t+0.0001{target=target.min(k.time);}}
   }
   for tr in a.advanced_tracks(){for i in 0..a.advanced_key_count(tr){if let Some(time)=a.advanced_key_time(AdvancedKeyRef{track:tr,key:i}){if dir<0&&time<t-0.0001{target=target.max(time)}else if dir>0&&time>t+0.0001{target=target.min(time)}}}}
  }target},_=>t};e.playing=false;e.set_time(time);
}
fn divider(ui:&mut Ui){let(r,_)=ui.allocate_exact_size(vec2(7.,25.),egui::Sense::hover());ui.painter().vline(r.center().x,r.y_range(),Stroke::new(1.,theme().line));}
fn remove_animation(e:&mut Editor){if let Some(id)=e.anim.clone(){e.edit(true,|p|{if p.scene.mixes.iter().any(|m|m.layers.iter().any(|l|l.references(&id))){return Err("Remove animation from its mixes first.".into());}p.scene.animations.retain(|a|a.id!=id);Ok(())});e.anim=e.project.scene.animations.first().map(|a|a.id.clone());e.time=0.;e.pose_dirty=true;e.clear_timeline_selection();}}
// All neighboring transport controls share one baseline, paint size and glyph
// scale. The wider central Play target keeps its existing horizontal hit width.
const TRANSPORT_HEIGHT:f32=33.;
const TRANSPORT_PAINT:f32=27.;
const TRANSPORT_GLYPH:f32=16.;
fn transport_icon(ui:&mut Ui,ico:super::motion::Icon,on:bool,primary:bool,name:&str,key:&str)->egui::Response{
 icon_slot(ui,ico,on,vec2(if primary{33.}else{27.},TRANSPORT_HEIGHT),TRANSPORT_PAINT,TRANSPORT_GLYPH,name,key)
}
fn header(e:&mut Editor,ui:&mut Ui,ctx:&Context,r:Rect){
 let width=r.width();let compact=width<1110.;let narrow=width<720.;ui.horizontal(|ui|{
  ui.spacing_mut().item_spacing.x=3.;
  let can=e.mode==Mode::Animate&&e.anim.is_some();
  ui.add_enabled_ui(can,|ui|{
   if !narrow&&transport_icon(ui,icons::START,false,false,tr("First frame"),"").clicked(){jump(e,-2)}
   if transport_icon(ui,icons::PREV_KEY,false,false,tr("Previous key"),"").clicked(){jump(e,-1)}
   if transport_icon(ui,if e.playing{icons::PAUSE}else{icons::PLAY},e.playing,true,tr("Play / pause"),"Space").clicked(){e.playing=!e.playing;e.frame_time=std::time::Instant::now()}
   if transport_icon(ui,icons::NEXT_KEY,false,false,tr("Next key"),"").clicked(){jump(e,1)}
   if !narrow&&transport_icon(ui,icons::END,false,false,tr("Last frame"),"").clicked(){jump(e,2)}
  });divider(ui);
  let mut anim=e.anim.clone();let mut opts=vec![(None,tr("No animation").into())];opts.extend(e.project.scene.animations.iter().map(|a|(Some(a.id.clone()),a.name.clone())));
  if combo(ui,"animation-clip",&mut anim,&opts,if compact{96.}else{112.}){e.anim=anim;e.time=0.;e.playing=false;e.pose_dirty=true;e.texture_dirty=true;e.clear_timeline_selection();e.timeline_offset=0.;}
  if icon(ui,icons::PLUS,false,26.,tr("New animation"),"").clicked(){e.draft_name=format!("Animation {}",e.project.scene.animations.len()+1);e.draft_duration=2.;e.dialog=Some(Dialog::Animation);}
  if !narrow{if let Some(id)=e.anim.clone(){
   if let Some(a)=e.current_animation(){let looped=a.looping;let mut d=a.duration;
    if width>1240.{ui.label(egui::RichText::new(tr("Duration")).size(12.).color(theme().dim));}
    if ui.add_sized([63.,24.],egui::DragValue::new(&mut d).range(0.01..=3600.).speed(0.05).suffix(" s").max_decimals(2)).on_hover_text(tr("Duration")).changed(){e.edit(false,|p|p.scene.animation_mut(&id).unwrap().duration_set(d));e.set_time(e.time);}
    if icon(ui,icons::LOOP,looped,28.,tr("Loop"),"").clicked(){e.edit(false,|p|{p.scene.animation_mut(&id).unwrap().looping=!looped;Ok(())});}
   }
  }}
  divider(ui);
  ui.add_enabled_ui(can,|ui|{
   if !narrow&&icon(ui,icons::KEY_ADD,false,28.,tr("Key pose"),"K").clicked(){e.key_pose()}
   if !compact{
    if icon(ui,icons::EVENT,false,28.,tr("Add event"),"").clicked(){e.draft_name="event".into();e.draft_value.clear();e.dialog=Some(Dialog::Event)}
    if icon(ui,icons::ONION,e.onion,28.,tr("Onion skin"),"").clicked(){e.onion=!e.onion;e.texture_dirty=true;}
   }
  });
  if !narrow&&icon(ui,icons::MAGNET,e.snap,28.,tr("Snap frames"),"").clicked(){e.snap=!e.snap;}
  if !compact{let mut fps=e.fps;let opts=[12,24,30,60].map(|f|(f,format!("{f} fps")));if combo(ui,"fps",&mut fps,&opts,62.){e.fps=fps;}if icon(ui,icons::CROSSHAIR,e.only_selected,28.,tr("Selected bone tracks"),"").clicked(){e.only_selected=!e.only_selected;}}
  if icon(ui,icons::GRAPH,e.graph,28.,tr("Curve graph"),"").clicked(){e.graph=!e.graph;e.timeline_collapsed=false;}
  if !compact&&icon(ui,icons::BLEND,false,28.,tr("Animation mixer"),"F3").clicked(){e.toggle_mixer();}
  let opts=icon(ui,icons::DOTS,false,28.,tr("Timeline options"),"");
  popup(&opts,248.,|ui|{
   if narrow{
    ui.add_enabled_ui(can,|ui|{
     if menu_row(ui,tr("First frame"),"",Some(icons::START)).clicked(){ui.close();jump(e,-2)}
     if menu_row(ui,tr("Last frame"),"",Some(icons::END)).clicked(){ui.close();jump(e,2)}
     if menu_row(ui,tr("Key pose"),"K",Some(icons::KEY_ADD)).clicked(){ui.close();e.key_pose()}
    });
    if let Some(id)=e.anim.clone(){if let Some(a)=e.current_animation(){let mut d=a.duration;let mut looping=a.looping;
     ui.horizontal(|ui|{ui.label(tr("Duration"));if ui.add(egui::DragValue::new(&mut d).range(0.01..=3600.).speed(0.05).suffix(" s").max_decimals(2)).changed(){e.edit(false,|p|p.scene.animation_mut(&id).unwrap().duration_set(d));e.set_time(e.time);}});
     if ui.checkbox(&mut looping,tr("Loop")).changed(){e.edit(false,|p|{p.scene.animation_mut(&id).unwrap().looping=looping;Ok(())});}
    }}rule(ui);
   }
   ui.add_enabled_ui(can,|ui|{
    if menu_row(ui,tr("Add event"),"",Some(icons::EVENT)).clicked(){ui.close();e.draft_name="event".into();e.draft_value.clear();e.dialog=Some(Dialog::Event)}
    if ui.checkbox(&mut e.onion,tr("Onion skin")).changed(){e.texture_dirty=true;}
   });
   ui.checkbox(&mut e.snap,tr("Snap frames"));ui.checkbox(&mut e.only_selected,tr("Selected bone tracks"));
   ui.horizontal(|ui|{ui.label("FPS");let values=[12,24,30,60].map(|f|(f,format!("{f} fps")));combo(ui,"overflow-fps",&mut e.fps,&values,94.);});
   rule(ui);if menu_row(ui,tr("Animation mixer"),"F3",Some(icons::BLEND)).clicked(){ui.close();e.toggle_mixer();}
   ui.add_enabled_ui(e.anim.is_some(),|ui|{if menu_row(ui,tr("Remove animation"),"",Some(icons::TRASH)).clicked(){ui.close();remove_animation(e);}});
  });
  ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui|{
   if icon(ui,if e.timeline_collapsed{icons::PLUS}else{icons::MINUS},false,28.,if e.timeline_collapsed{tr("Expand timeline")}else{tr("Collapse timeline")},"").clicked(){e.timeline_collapsed=!e.timeline_collapsed;ctx.request_repaint();}
   let mut time=e.time;if ui.add_sized([76.,27.],egui::DragValue::new(&mut time).range(0.0..=e.duration()).speed(1./e.fps as f32).suffix(" s").max_decimals(3)).on_hover_text(format!("{} · F {:04} · {} fps",tr("Playhead time"),(e.time*e.fps as f32).round()as u32,e.fps)).changed(){e.playing=false;e.set_time(time)}
   if !narrow{ui.label(egui::RichText::new(format!("F {:04}",(e.time*e.fps as f32).round()as u32)).font(bold(12.)).color(theme().dim)).on_hover_text(format!("{} fps",e.fps));}
  });
 });
}
fn grid_ticks(axis:&Axis)->f32{let px=(axis.right-axis.left)/axis.span.max(0.001);let mut step=0.05;for s in [0.1,0.2,0.5,1.,2.,5.,10.,20.,60.,120.,300.,600.]{if step*px>=55.{break}step=s;}step}
fn ruler(e:&mut Editor,ui:&mut Ui,r:Rect,axis:&Axis){
 let t=theme();let p=ui.painter();p.rect_filled(r,0.,t.raised);let step=grid_ticks(axis);let mut time=(axis.start/step).floor()*step;
 while time<=axis.start+axis.span+step&&time<=e.duration()+0.0001{let x=axis.x(time);if x>=axis.left&&x<=axis.right{p.line_segment([pos2(x,r.bottom()-8.),pos2(x,r.bottom())],Stroke::new(1.,t.dim));let label=p.layout_no_wrap(format!("{time:.2}"),font(11.),t.dim);if x+3.+label.size().x<=r.right(){p.galley(pos2(x+3.,r.top()+3.),label,t.dim);}}time+=step}
 let at=axis.x(e.time);if at>=axis.left&&at<=axis.right{p.line_segment([pos2(at,r.top()),pos2(at,r.bottom())],Stroke::new(1.4,t.on));p.add(egui::Shape::convex_polygon(vec![pos2(at-4.,r.top()),pos2(at+4.,r.top()),pos2(at,r.top()+7.)],t.on,Stroke::NONE));}
 let resp=ui.interact(r,egui::Id::unique("timeline-ruler"),egui::Sense::click_and_drag());
 if resp.clicked()||resp.dragged(){if let Some(p)=resp.interact_pointer_pos(){e.playing=false;e.set_time(e.snap_time(axis.time(p.x)));}}
}
fn row_grid(p:&egui::Painter,r:Rect,axis:&Axis,time:f32){
 let t=theme();let step=grid_ticks(axis);let mut tick=(axis.start/step).floor()*step;
 while tick<=axis.start+axis.span+step{let x=axis.x(tick);if x>=axis.left&&x<=axis.right{p.line_segment([pos2(x,r.top()),pos2(x,r.bottom())],Stroke::new(0.7,t.line));}tick+=step}
 let x=axis.x(time);if x>=axis.left&&x<=axis.right{p.line_segment([pos2(x,r.top()),pos2(x,r.bottom())],Stroke::new(1.2,t.on));}
}
fn key_diamond(p:&egui::Painter,at:egui::Pos2,selected:bool,interp:Interpolation){
 let t=theme();let c=if selected{t.on}else{Color32::from_rgb(111,185,176)};let fill=if interp==Interpolation::Step{t.panel}else{c};
 let pts=vec![at+vec2(0.,-6.),at+vec2(6.,0.),at+vec2(0.,6.),at+vec2(-6.,0.)];
 p.add(egui::Shape::convex_polygon(pts,fill,Stroke::new(1.1,c)));
}
fn dope(e:&mut Editor,ui:&mut Ui,r:Rect,axis:&Axis,label_width:f32){
 let Some(anim_id)=e.anim.clone()else{note(ui,tr("Create an animation to key a pose."));return};
 let Some(a)=e.current_animation()else{return};
 let selected=e.selected_bone();let tracks:Vec<_>=a.tracks.iter().enumerate().filter(|(_,t)|!e.only_selected||selected.as_ref()==Some(&t.bone)).map(|(i,_)|i).collect();
 let selected_slot=e.selected_slot();
 let selected_attachment=e.selected_attachment();let advanced:Vec<_>=a.advanced_tracks().filter(|t|!e.only_selected||t.property==AdvancedProperty::DrawOrder||a.advanced_slot(*t).is_some_and(|s|Some(s)==selected_slot.as_deref())||a.advanced_attachment(*t).is_some_and(|s|Some(s)==selected_attachment.as_deref())).collect();
 let rows=tracks.len()+advanced.len()+1;let row_h=26.;let t=theme();
 egui::ScrollArea::vertical().id_salt("timeline-track-scroll").auto_shrink([false,false]).show_rows(ui,row_h,rows,|ui,range|{
  ui.spacing_mut().item_spacing.y=0.;
  for row_idx in range{
   let (rr,_)=ui.allocate_exact_size(vec2(r.width(),row_h),egui::Sense::hover());let track_rect=Rect::from_min_max(pos2(rr.left()+label_width,rr.top()),rr.right_bottom());let lp=Rect::from_min_max(rr.min,pos2(rr.left()+label_width,rr.bottom()));
   let painter=ui.painter().clone();painter.rect_filled(rr,0.,if row_idx%2==0{t.panel}else{t.raised});row_grid(&painter.with_clip_rect(track_rect),track_rect,axis,e.time);
   if row_idx==0{
    icons::EVENT.paint(&painter,lp.left_center()+vec2(15.,0.),14.,false,t.icon);painter.with_clip_rect(lp).text(lp.left_center()+vec2(28.,0.),Align2::LEFT_CENTER,tr("Events"),bold(12.),t.dim);
    let events:Vec<_>=e.current_animation().map(|a|a.events.iter().enumerate().filter(|(_,ev)|ev.time>=axis.start-0.001&&ev.time<=axis.start+axis.span+0.001).take(4096).map(|(i,ev)|(i,ev.clone())).collect()).unwrap_or_default();
    for(i,ev)in events{
     let x=axis.x(ev.time);let pos=pos2(x,rr.center().y);let q=Rect::from_center_size(pos,vec2(12.,20.));let color=if matches!(e.selection,Selection::Event(j)if j==i){t.on}else{Color32::from_rgb(224,174,105)};painter.rect_filled(Rect::from_center_size(pos,vec2(5.,14.)),2.,color);
     if ui.interact(q,egui::Id::unique(("event",i,&anim_id)),egui::Sense::click()).on_hover_text(&ev.name).clicked(){e.selection=Selection::Event(i);e.clear_timeline_selection();e.playing=false;e.set_time(ev.time);}
    }
    continue;
   }
   if row_idx-1>=tracks.len(){
    let tr=advanced[row_idx-1-tracks.len()];
    advanced_row(e,ui,rr,lp,track_rect,axis,tr,&anim_id);continue
   }
   let i=tracks[row_idx-1];
   let Some((bone,property,keys))=e.current_animation().and_then(|a|a.tracks.get(i)).map(|tr|{
    let from=tr.keys.partition_point(|k|k.time<axis.start-0.001);let to=tr.keys.partition_point(|k|k.time<=axis.start+axis.span+0.001);let keys=tr.keys[from..to].iter().enumerate().take(4096).map(|(k,v)|(from+k,v.clone())).collect::<Vec<_>>();(tr.bone.clone(),tr.property,keys)
   })else{continue};
   let name=e.project.scene.bone(&bone).map(|b|b.name.as_str()).unwrap_or(&bone);let text=format!("{name} · {}",property_title(property));let selected=e.key.is_some_and(|k|k.track==i);
   if selected{painter.rect_filled(lp,0.,t.hover);}
   let ic=match property{Property::X|Property::Y=>icons::TRANSLATE,Property::Rotation=>icons::ROTATE,_=>icons::SCALE};
   ic.paint(&painter,lp.left_center()+vec2(14.,0.),14.,selected,if selected{t.text}else{t.icon});
   let actual=e.rig.by_id.get(&bone).map(|&bi|e.pose.local[bi].get(property)).unwrap_or(0.);
   let value=if property==Property::Rotation{format!("{:.1}°",actual.to_degrees())}else{format!("{actual:.2}")};
   let value_galley=painter.layout_no_wrap(value,font(11.),t.dim);
   let value_left=lp.right()-7.-value_galley.size().x;
   painter.with_clip_rect(Rect::from_min_max(pos2(lp.left()+25.,lp.top()),pos2(value_left-6.,lp.bottom()))).text(lp.left_center()+vec2(26.,0.),Align2::LEFT_CENTER,&text,font(12.),if selected{t.text}else{t.dim});
   painter.galley(pos2(value_left,lp.center().y-value_galley.size().y/2.),value_galley,t.dim);
   if ui.interact(lp,egui::Id::unique(("track",i,&anim_id)),egui::Sense::click()).on_hover_text(&text).clicked(){
    if e.current_animation().and_then(|a|a.tracks.get(i)).is_some_and(|t|!t.keys.is_empty()){e.timeline_select(TimelineKey{track:TimelineTrack::Bone(i),key:0},Selection::Bone(bone.clone()),false);}
   }
   for(k,key)in keys{
    let at=pos2(axis.x(key.time),rr.center().y);let kref=TimelineKey{track:TimelineTrack::Bone(i),key:k};
    let resp=ui.interact(Rect::from_center_size(at,vec2(14.,20.)),egui::Id::unique(("key",i,k,&anim_id)),egui::Sense::click_and_drag()).on_hover_text(format!("{:.3} s · {:.3}  |  {}",key.time,key.value,tr("Shift-click to select multiple")));
    key_diamond(&painter.with_clip_rect(track_rect),at,e.selected_keys.contains(&kref)||e.key.is_some_and(|s|s.track==i&&s.key==k),key.interpolation);
    if resp.clicked(){e.timeline_select(kref,Selection::Bone(bone.clone()),ui.ctx().input(|i|i.modifiers.shift));}
    if resp.drag_started()&&e.mode==Mode::Animate{let x=ui.ctx().input(|i|i.pointer.press_origin()).map(|p|p.x).unwrap_or(at.x);e.timeline_begin_drag(kref,Selection::Bone(bone.clone()),x);}
   }
  }
 });
 if let Some(TimelineDrag::Batch{keys,start_x,anchor,min,max,applied})=e.timeline_drag.clone(){
  if let Some(pointer)=ui.ctx().input(|i|i.pointer.interact_pos()){
   let desired=(e.snap_time(anchor+(pointer.x-start_x)/(axis.right-axis.left).max(1.)*axis.span)-anchor).clamp(-min,e.duration()-max);
   let delta=desired-applied;
   if delta.abs()>0.00001{if let Some(a)=e.project.scene.animation_mut(&anim_id){if let Ok(next)=a.move_keys(&keys,delta){
    e.selected_keys=next.clone();e.timeline_primary(e.selected_keys.last().copied());e.timeline_drag=Some(TimelineDrag::Batch{keys:next,start_x,anchor,min,max,applied:desired});e.set_time(anchor+desired);
   }}}
  }
 }

}
fn advanced_row(e:&mut Editor,ui:&mut Ui,rr:Rect,lp:Rect,track_rect:Rect,axis:&Axis,track:AdvancedTrackRef,aid:&Id){
 let Some(a)=e.current_animation()else{return};let slot=a.advanced_slot(track).map(str::to_owned);let attachment=a.advanced_attachment(track).map(str::to_owned);
 let label=if let Some(id)=&slot{format!("{} · {}",e.project.scene.slot(id).map(|s|s.name.as_str()).unwrap_or(id),tr_name(track.property))}else if let Some(id)=&attachment{format!("{} · {}",e.project.scene.attachment(id).map(|a|a.name.as_str()).unwrap_or(id),tr_name(track.property))}else{tr_name(track.property).to_owned()};
 let n=a.advanced_key_count(track);let lower=|time:f32|{let mut lo=0usize;let mut hi=n;while lo<hi{let mid=(lo+hi)/2;if a.advanced_key_time(AdvancedKeyRef{track,key:mid}).unwrap_or(f32::INFINITY)<time{lo=mid+1}else{hi=mid}}lo};
 let keys=(lower(axis.start-0.001)..lower(axis.start+axis.span+0.001)).take(4096).filter_map(|key|{let k=AdvancedKeyRef{track,key};let time=a.advanced_key_time(k)?;let interp=match track.property{AdvancedProperty::Color=>a.color_tracks[track.track].keys[key].interpolation,AdvancedProperty::Deform=>a.deform_tracks[track.track].keys[key].interpolation,_=>Interpolation::Step};Some((k,time,interp))}).collect::<Vec<_>>();
 let t=theme();let p=ui.painter().clone();let selected=e.advanced_key.is_some_and(|k|k.track==track);
 if selected{p.rect_filled(lp,0.,t.hover);}
 let ico=match track.property{AdvancedProperty::Visibility=>icons::EYE,AdvancedProperty::Color=>icons::PALETTE,AdvancedProperty::Attachment=>icons::IMAGE,AdvancedProperty::DrawOrder=>icons::LAYERS,AdvancedProperty::Deform=>icons::MESH};ico.paint(&p,lp.left_center()+vec2(14.,0.),14.,selected,t.icon);
 let value=match (track.property,slot.as_deref()){
  (AdvancedProperty::Visibility,Some(id))=>e.slot_state(id).map(|s|if s.visible{tr("Visible")}else{tr("Hidden")}).unwrap_or("—").to_owned(),
  (AdvancedProperty::Color,Some(id))=>e.slot_state(id).map(|s|format!("{:.0}%",s.color[3]*100.)).unwrap_or_default(),
  (AdvancedProperty::Attachment,Some(id))=>e.slot_attachment(id).and_then(|a|e.project.scene.attachment(&a).map(|a|a.name.clone())).unwrap_or_else(||"—".into()),
  _=>String::new(),
 };
 let value_galley=p.layout_no_wrap(value.chars().take(14).collect::<String>(),font(11.),t.dim);let value_left=lp.right()-7.-value_galley.size().x;
 p.with_clip_rect(Rect::from_min_max(pos2(lp.left()+25.,lp.top()),pos2(value_left.max(lp.left()+25.)-5.,lp.bottom()))).text(lp.left_center()+vec2(26.,0.),Align2::LEFT_CENTER,&label,font(12.),if selected{t.text}else{t.dim});
 p.galley(pos2(value_left,lp.center().y-value_galley.size().y/2.),value_galley,t.dim);
 let target=if let Some(id)=&slot{Selection::Slot(id.clone())}else if let Some(id)=&attachment{Selection::Attachment(id.clone())}else{Selection::None};
 if ui.interact(lp,egui::Id::unique(("advanced-track",track,aid)),egui::Sense::click()).on_hover_text(&label).clicked(){if n>0{e.timeline_select(TimelineKey{track:TimelineTrack::Advanced(track),key:0},target.clone(),false);}}
 for(k,time,interp)in keys{
  let at=pos2(axis.x(time),rr.center().y);let kr=TimelineKey{track:TimelineTrack::Advanced(track),key:k.key};
  let resp=ui.interact(Rect::from_center_size(at,vec2(14.,20.)),egui::Id::unique(("advanced-key",k,aid)),egui::Sense::click_and_drag()).on_hover_text(format!("{} · {:.3} s  |  {}",label,time,tr("Shift-click to select multiple")));
  key_diamond(&p.with_clip_rect(track_rect),at,e.selected_keys.contains(&kr)||e.advanced_key==Some(k),interp);
  if resp.clicked(){e.timeline_select(kr,target.clone(),ui.ctx().input(|i|i.modifiers.shift));}
  if resp.drag_started()&&e.mode==Mode::Animate{let x=ui.ctx().input(|i|i.pointer.press_origin()).map(|p|p.x).unwrap_or(at.x);e.timeline_begin_drag(kr,target.clone(),x);}
 }

}
fn tr_name(p:AdvancedProperty)->&'static str{tr(p.label())}
fn graph(e:&mut Editor,ui:&mut Ui,r:Rect,axis:&Axis,labels:f32){
 if e.advanced_key.is_some()||e.selected_keys.len()>1{note(ui,tr("Advanced and multiple keys are edited in the dope sheet."));if button(ui,tr("Dope sheet"),false).clicked(){e.graph=false}return}
 let t=theme();let Some(aid)=e.anim.clone()else{return};let Some(a)=e.current_animation()else{return};
 let i=e.key.map(|k|k.track).unwrap_or(0);let Some(track)=a.tracks.get(i)else{note(ui,tr("Select a keyed track to show its curve."));return};
 if track.keys.is_empty(){note(ui,tr("Select a keyed track to show its curve."));return}
 let selected=e.key.filter(|k|k.track==i).map(|k|k.key);
 let pair=selected.and_then(|k|Some((track.keys.get(k)?.clone(),track.keys.get(k+1)?.clone())));
 let start=track.keys.partition_point(|k|k.time<axis.start);
 let end=track.keys.partition_point(|k|k.time<=axis.start+axis.span);
 let keys=track.keys[start..end].iter().enumerate().take(4096).map(|(n,k)|(start+n,k.clone())).collect::<Vec<_>>();
 let samples=(0..=192).filter_map(|n|{let time=axis.start+axis.span*n as f32/192.;track.sample(time).map(|v|(time,v))}).collect::<Vec<_>>();
 let bone=track.bone.clone();let property=track.property;let title=format!("{} · {}",e.project.scene.bone(&bone).map(|b|b.name.as_str()).unwrap_or(&bone),property_title(property));
 let p=ui.painter().with_clip_rect(r);p.rect_filled(r,0.,t.table);p.text(r.left_top()+vec2(7.,8.),Align2::LEFT_TOP,&title,bold(12.),t.text);
 let g=Rect::from_min_max(pos2(r.left()+labels,r.top()+10.),pos2(r.right()-1.,r.bottom()-10.));
 let mut lo=samples.iter().map(|k|k.1).chain(keys.iter().map(|(_,k)|k.value)).fold(f32::INFINITY,f32::min);let mut hi=samples.iter().map(|k|k.1).chain(keys.iter().map(|(_,k)|k.value)).fold(f32::NEG_INFINITY,f32::max);
 let pad=((hi-lo)*0.15).max(if property==Property::Rotation{0.05}else{0.1});lo-=pad;hi+=pad;
 let y=|value:f32|g.bottom()-(value-lo)/(hi-lo)*g.height();let val=|y:f32|lo+(g.bottom()-y)/g.height().max(1.)*(hi-lo);
 row_grid(&p,g,axis,e.time);for k in 0..=4{let t0=k as f32/4.;let value=lo+(hi-lo)*t0;let yy=y(value);p.line_segment([pos2(g.left(),yy),pos2(g.right(),yy)],Stroke::new(0.7,t.line));p.text(pos2(g.left()-5.,yy),Align2::RIGHT_CENTER,format!("{:.2}",if property==Property::Rotation{value.to_degrees()}else{value}),font(11.),t.dim);}
 let line=samples.into_iter().map(|(time,value)|pos2(axis.x(time),y(value))).collect::<Vec<_>>();
 p.add(egui::Shape::line(line,Stroke::new(1.6,Color32::from_rgb(111,185,176))));
 for(k,key)in &keys{let k=*k;
  let at=pos2(axis.x(key.time),y(key.value));key_diamond(&p,at,selected==Some(k),key.interpolation);
  let resp=ui.interact(Rect::from_center_size(at,vec2(14.,14.)),egui::Id::unique(("graph-key",i,k,&aid)),egui::Sense::click());if resp.clicked(){e.timeline_select(TimelineKey{track:TimelineTrack::Bone(i),key:k},Selection::Bone(bone.clone()),false);}
 }
 if let Some(k)=selected{if let Some((a,b))=pair{
  if a.interpolation==Interpolation::Bezier&&(b.value-a.value).abs()>0.00001{
   let p0=pos2(axis.x(a.time),y(a.value));let p3=pos2(axis.x(b.time),y(b.value));
   for (idx,c)in [0usize,2].into_iter().enumerate(){let time=a.time+(b.time-a.time)*a.curve[c];let value=a.value+(b.value-a.value)*a.curve[c+1];let pt=pos2(axis.x(time),y(value));
    p.line_segment([if idx==0{p0}else{p3},pt],Stroke::new(1.,t.dim));p.circle_filled(pt,4.,Color32::from_rgb(227,176,99));
    let resp=ui.interact(Rect::from_center_size(pt,vec2(15.,15.)),egui::Id::unique(("curve-handle",i,k,c,&aid)),egui::Sense::click_and_drag());
    if resp.drag_started()&&e.mode==Mode::Animate{e.begin_gesture();e.timeline_drag=Some(TimelineDrag::Curve{track:i,key:k,handle:c});}
    if matches!(e.timeline_drag,Some(TimelineDrag::Curve{track,key,handle})if track==i&&key==k&&handle==c){if let Some(pointer)=ui.ctx().input(|i|i.pointer.interact_pos()){
     let x=((axis.time(pointer.x)-a.time)/(b.time-a.time)).clamp(0.,1.);let yy=((val(pointer.y)-a.value)/(b.value-a.value)).clamp(0.,1.);
     if let Some(animation)=e.project.scene.animation_mut(&aid){let curve=&mut animation.tracks[i].keys[k].curve;curve[c]=x;curve[c+1]=yy;e.pose_dirty=true;}
    }}
   }
  }
 }}
}
fn timeline_zoom(e:&mut Editor,scale:f32,anchor:f32,fraction:f32){
 let d=e.duration();e.timeline_zoom=(e.timeline_zoom*scale).clamp(1.,64.);let span=d/e.timeline_zoom;
 e.timeline_offset=(anchor-fraction.clamp(0.,1.)*span).clamp(0.,(d-span).max(0.));
}
pub fn show(e:&mut Editor,ui:&mut Ui,r:Rect,ctx:&Context){
 let t=theme();let h=34.;let head=Rect::from_min_max(r.min,pos2(r.right(),r.top()+h));{let mut c=child(ui,"timeline-header",head);header(e,&mut c,ctx,r);}
 if e.timeline_collapsed{return}
 let label_width=197f32.min(r.width()*0.25);
 let body=Rect::from_min_max(pos2(r.left(),head.bottom()+3.),pos2(r.right(),r.bottom()-29.));
 let ruler_r=Rect::from_min_max(pos2(r.left()+label_width,body.top()),pos2(body.right(),body.top()+23.));
 let tracks=Rect::from_min_max(pos2(body.left(),ruler_r.bottom()),body.right_bottom());
 if body.height()<30.{return}
 let dur=e.duration();let scroll=ctx.input(|i|i.smooth_scroll_delta);let mods=ctx.input(|i|i.modifiers);
 if ctx.input(|i|i.pointer.hover_pos().is_some_and(|p|body.contains(p))){
  if mods.ctrl&&scroll.y.abs()>0.1{let x=ctx.input(|i|i.pointer.hover_pos()).map_or(ruler_r.center().x,|p|p.x);let fraction=((x-ruler_r.left()-12.)/(ruler_r.width()-26.).max(1.)).clamp(0.,1.);let anchor=e.timeline_offset+dur/e.timeline_zoom*fraction;timeline_zoom(e,(scroll.y*0.002).exp(),anchor,fraction);ctx.input_mut(|i|i.smooth_scroll_delta.y=0.);}
  else if mods.shift&&scroll.y.abs()>0.1{e.timeline_offset=(e.timeline_offset-scroll.y/500.*dur/e.timeline_zoom).clamp(0.,(dur-dur/e.timeline_zoom).max(0.));ctx.input_mut(|i|i.smooth_scroll_delta.y=0.);}
 }
 let span=(dur/e.timeline_zoom).max(0.01);e.timeline_offset=e.timeline_offset.clamp(0.,(dur-span).max(0.));let axis=Axis{left:ruler_r.left()+12.,right:ruler_r.right()-14.,start:e.timeline_offset,span};
 ui.painter().rect_filled(Rect::from_min_max(body.min,pos2(ruler_r.left(),ruler_r.bottom())),0.,t.raised);
 ui.painter().text(pos2(body.left()+7.,ruler_r.center().y),Align2::LEFT_CENTER,if e.graph{tr("Curve graph")}else{tr("Dope sheet")},bold(12.),t.text);
 ruler(e,ui,ruler_r,&axis);
 {let mut c=child(ui,"tl-tracks",tracks);if e.graph{graph(e,&mut c,tracks,&axis,label_width)}else{dope(e,&mut c,tracks,&axis,label_width)}}
 if ctx.input(|i|i.pointer.any_released())&&e.timeline_drag.take().is_some(){e.finish_gesture();}
 let footer=Rect::from_min_max(pos2(r.left(),r.bottom()-26.),r.max);
 ui.painter().rect_filled(footer,0.,t.panel);ui.painter().hline(footer.x_range(),footer.top(),Stroke::new(1.,t.line));
 let text=if e.status.is_empty(){if e.mode==Mode::Setup{tr("Setup · rest pose")}else{tr("Animate · edits key the playhead")}}else{&e.status};
 let controls=Rect::from_min_max(pos2(footer.right()-125.,footer.top()+2.),footer.right_bottom());
 let range=Rect::from_min_max(pos2((footer.left()+footer.width()*0.43).min(controls.left()-70.),footer.top()+6.),pos2(controls.left()-9.,footer.bottom()-5.));
 let status=Rect::from_min_max(footer.min,pos2(range.left()-8.,footer.bottom()));
 ui.painter().with_clip_rect(status).text(status.left_center()+vec2(4.,0.),Align2::LEFT_CENTER,text,font(11.),if e.bad{t.bad}else if e.status==tr("Project saved")||e.status.starts_with("Exported "){t.good}else{t.dim});
 ui.interact(status,egui::Id::unique("timeline-status"),egui::Sense::hover()).on_hover_text(text);
 let fraction=(1./e.timeline_zoom).clamp(0.015,1.);let span=dur*fraction;
 let thumb_w=(range.width()*fraction).max(12.).min(range.width());
 let thumb_x=range.left()+(range.width()-thumb_w)*(e.timeline_offset/(dur-span).max(0.001)).clamp(0.,1.);
 let thumb=Rect::from_min_size(pos2(thumb_x,range.top()),vec2(thumb_w,range.height()));
 ui.painter().rect_filled(range.shrink2(vec2(0.,4.)),3.,t.raised);ui.painter().rect_filled(thumb.shrink2(vec2(0.,4.)),3.,if e.timeline_zoom>1.{t.dim.gamma_multiply(0.62)}else{t.line});
 let response=ui.interact(range,egui::Id::unique("timeline-range"),egui::Sense::click_and_drag()).on_hover_text(tr("Drag timeline range · Shift+wheel"));
 let grab_id=egui::Id::unique("timeline-range-grab");
 if response.drag_started(){let press=ctx.input(|i|i.pointer.press_origin()).unwrap_or(thumb.center());let grab=if thumb.contains(press){press.x-thumb.left()}else{thumb_w*0.5};ctx.data_mut(|d|d.insert_temp(grab_id,grab));}
 if (response.clicked()||response.dragged())&&e.timeline_zoom>1.{if let Some(p)=response.interact_pointer_pos(){
  let grab=if response.dragged(){ctx.data(|d|d.get_temp::<f32>(grab_id)).unwrap_or(thumb_w*0.5)}else if thumb.contains(p){p.x-thumb.left()}else{thumb_w*0.5};
  e.timeline_offset=(((p.x-range.left()-grab)/(range.width()-thumb_w).max(1.)).clamp(0.,1.)*(dur-span)).clamp(0.,(dur-span).max(0.));
 }}
 if response.drag_stopped(){ctx.data_mut(|d|d.remove::<f32>(grab_id));}
 let mut c=child(ui,"timeline-zoom-controls",controls);c.horizontal(|ui|{ui.spacing_mut().item_spacing.x=2.;
  if icon(ui,icons::MINUS,false,22.,tr("Zoom out timeline"),"Ctrl+wheel").clicked(){timeline_zoom(e,0.5,e.time,0.5)}
  if icon(ui,icons::PLUS,false,22.,tr("Zoom in timeline"),"Ctrl+wheel").clicked(){timeline_zoom(e,2.,e.time,0.5)}
  if icon(ui,icons::FIT,false,22.,tr("Fit entire timeline"),"").clicked(){e.timeline_zoom=1.;e.timeline_offset=0.;}
  ui.add_sized([44.,22.],egui::Label::new(egui::RichText::new(format!("{}%",(e.timeline_zoom*100.)as i32)).size(11.).color(t.dim)).truncate());
 });
}

#[cfg(test)]mod transport_layout_tests{
 use super::*;
 #[test]fn fixed_transport_baseline_and_width_at_common_scales(){
  for scale in [1.,1.25,1.5,2.]{for enabled in [false,true]{for playing in [false,true]{
   let ctx=Context::default();ctx.set_pixels_per_point(scale);let mut rects=Vec::new();
   let mut output=ctx.run_ui(egui::RawInput{screen_rect:Some(Rect::from_min_size(pos2(0.,0.),vec2(820.,560.))),..Default::default()},|ui|{
    rects.clear();assert!((ui.ctx().pixels_per_point()-scale).abs()<0.01);
    ui.horizontal(|ui|{ui.spacing_mut().item_spacing.x=3.;ui.add_enabled_ui(enabled,|ui|{
     for (i,ico) in [icons::START,icons::PREV_KEY,if playing{icons::PAUSE}else{icons::PLAY},icons::NEXT_KEY,icons::END].into_iter().enumerate(){rects.push(transport_icon(ui,ico,i==2&&playing,i==2,"Transport","").rect);}
    });});
   });
   // Headless geometry test deliberately does not upload textures to a GPU.
   output.textures_delta.clear();
   assert_eq!(rects.len(),5);let expected=[27.,27.,33.,27.,27.];let y=rects[0].center().y;
   for (i,r) in rects.iter().enumerate(){assert!((r.height()-TRANSPORT_HEIGHT).abs()<0.01);assert!((r.width()-expected[i]).abs()<0.01);assert!((r.center().y-y).abs()<0.01,"transport {i} at scale {scale}: {r:?}");if i>0{assert!((r.left()-rects[i-1].right()-3.).abs()<0.01);}}
  }}}
 }
}
