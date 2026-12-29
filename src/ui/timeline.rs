use ply::model::*;
use super::{editor::{Editor,Mode,Selection,KeySelect,TimelineDrag,Dialog},icons,i18n::tr,theme::*,widgets::*};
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
  }target},_=>t};e.playing=false;e.set_time(time);
}
fn divider(ui:&mut Ui){let(r,_)=ui.allocate_exact_size(vec2(7.,25.),egui::Sense::hover());ui.painter().vline(r.center().x,r.y_range(),Stroke::new(1.,theme().line));}
fn header(e:&mut Editor,ui:&mut Ui,ctx:&Context,r:Rect){
 let width=r.width();ui.horizontal(|ui|{
  ui.spacing_mut().item_spacing.x=3.;
  let can=e.mode==Mode::Animate&&e.anim.is_some();
  ui.add_enabled_ui(can,|ui|{
   if icon(ui,icons::START,false,27.,tr("First frame"),"").clicked(){jump(e,-2)}
   if icon(ui,icons::PREV_KEY,false,27.,tr("Previous key"),"").clicked(){jump(e,-1)}
   if icon(ui,if e.playing{icons::PAUSE}else{icons::PLAY},e.playing,33.,tr("Play / pause"),"Space").clicked(){e.playing=!e.playing;e.frame_time=std::time::Instant::now()}
   if icon(ui,icons::NEXT_KEY,false,27.,tr("Next key"),"").clicked(){jump(e,1)}
   if icon(ui,icons::END,false,27.,tr("Last frame"),"").clicked(){jump(e,2)}
  });divider(ui);
  let mut anim=e.anim.clone();let mut opts=vec![(None,tr("No animation").into())];opts.extend(e.project.scene.animations.iter().map(|a|(Some(a.id.clone()),a.name.clone())));
  if combo(ui,"animation-clip",&mut anim,&opts,112.){e.anim=anim;e.time=0.;e.playing=false;e.pose_dirty=true;e.key=None;e.timeline_offset=0.;}
  if icon(ui,icons::PLUS,false,26.,tr("New animation"),"").clicked(){e.draft_name=format!("Animation {}",e.project.scene.animations.len()+1);e.draft_duration=2.;e.dialog=Some(Dialog::Animation);}
  if let Some(id)=e.anim.clone(){
   if let Some(a)=e.current_animation(){let looped=a.looping;let mut d=a.duration;
    if width>980.{ui.label(egui::RichText::new(tr("Duration")).size(12.).color(theme().dim));}
    if ui.add_sized([63.,24.],egui::DragValue::new(&mut d).range(0.01..=3600.).speed(0.05).suffix(" s").max_decimals(2)).on_hover_text(tr("Duration")).changed(){e.edit(false,|p|p.scene.animation_mut(&id).unwrap().duration_set(d));e.set_time(e.time);}
    if icon(ui,icons::LOOP,looped,28.,tr("Loop"),"").clicked(){e.edit(false,|p|{p.scene.animation_mut(&id).unwrap().looping=!looped;Ok(())});}
   }
  }
  divider(ui);
  ui.add_enabled_ui(can,|ui|{
   if icon(ui,icons::KEY_ADD,false,28.,tr("Key pose"),"K").clicked(){e.key_pose()}
   if icon(ui,icons::EVENT,false,28.,tr("Add event"),"").clicked(){e.draft_name="event".into();e.draft_value.clear();e.dialog=Some(Dialog::Event)}
   if icon(ui,icons::ONION,e.onion,28.,tr("Onion skin"),"").clicked(){e.onion=!e.onion}
  });
  if icon(ui,icons::MAGNET,e.snap,28.,tr("Snap frames"),"").clicked(){e.snap=!e.snap;}
  if width>840.{let mut fps=e.fps;let opts=[12,24,30,60].map(|f|(f,format!("{f} fps")));if combo(ui,"fps",&mut fps,&opts,62.){e.fps=fps;}}
  if width>1000.{if icon(ui,icons::CROSSHAIR,e.only_selected,28.,tr("Selected bone tracks"),"").clicked(){e.only_selected=!e.only_selected;}}
  if icon(ui,icons::GRAPH,e.graph,28.,tr("Curve graph"),"").clicked(){e.graph=!e.graph;}
  if width>1120.&&e.anim.is_some(){if icon(ui,icons::TRASH,false,28.,tr("Remove animation"),"").clicked(){if let Some(id)=e.anim.clone(){e.edit(true,|p|{p.scene.animations.retain(|a|a.id!=id);Ok(())});e.anim=e.project.scene.animations.first().map(|a|a.id.clone());e.time=0.;e.pose_dirty=true;e.key=None;}}}
  ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui|{
   let mut time=e.time;if ui.add_sized([76.,27.],egui::DragValue::new(&mut time).range(0.0..=e.duration()).speed(1./e.fps as f32).suffix(" s").max_decimals(3)).changed(){e.playing=false;e.set_time(time)}
   if width>940.{ui.label(egui::RichText::new(format!("F {:04}",(e.time*e.fps as f32).round()as u32)).font(bold(12.)).color(theme().dim));}
  });
 });
 let _=ctx;
}
fn grid_ticks(axis:&Axis)->f32{let px=(axis.right-axis.left)/axis.span.max(0.001);let mut step=0.05;for s in [0.1,0.2,0.5,1.,2.,5.,10.,20.,60.,120.,300.,600.]{if step*px>=55.{break}step=s;}step}
fn ruler(e:&mut Editor,ui:&mut Ui,r:Rect,axis:&Axis){
 let t=theme();let p=ui.painter();p.rect_filled(r,0.,t.raised);let step=grid_ticks(axis);let mut time=(axis.start/step).floor()*step;
 while time<=axis.start+axis.span+step&&time<=e.duration()+0.0001{let x=axis.x(time);if x>=axis.left&&x<=axis.right{p.line_segment([pos2(x,r.bottom()-8.),pos2(x,r.bottom())],Stroke::new(1.,t.dim));p.text(pos2(x+3.,r.top()+3.),Align2::LEFT_TOP,format!("{time:.2}"),font(11.),t.dim);}time+=step}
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
 let rows=tracks.len()+1;let row_h=26.;let t=theme();
 egui::ScrollArea::vertical().id_salt("timeline-track-scroll").auto_shrink([false,false]).show_rows(ui,row_h,rows,|ui,range|{
  ui.spacing_mut().item_spacing.y=0.;
  for row_idx in range{
   let (rr,_)=ui.allocate_exact_size(vec2(r.width(),row_h),egui::Sense::hover());let track_rect=Rect::from_min_max(pos2(rr.left()+label_width,rr.top()),rr.right_bottom());let lp=Rect::from_min_max(rr.min,pos2(rr.left()+label_width,rr.bottom()));
   let painter=ui.painter().clone();painter.rect_filled(rr,0.,if row_idx%2==0{t.panel}else{t.raised});row_grid(&painter.with_clip_rect(track_rect),track_rect,axis,e.time);
   if row_idx==0{
    icons::EVENT.paint(&painter,lp.left_center()+vec2(15.,0.),14.,false,t.dim);painter.with_clip_rect(lp).text(lp.left_center()+vec2(28.,0.),Align2::LEFT_CENTER,tr("Events"),bold(12.),t.dim);
    let events:Vec<_>=e.current_animation().map(|a|a.events.iter().enumerate().filter(|(_,ev)|ev.time>=axis.start-0.001&&ev.time<=axis.start+axis.span+0.001).take(4096).map(|(i,ev)|(i,ev.clone())).collect()).unwrap_or_default();
    for(i,ev)in events{
     let x=axis.x(ev.time);let pos=pos2(x,rr.center().y);let q=Rect::from_center_size(pos,vec2(12.,20.));let color=if matches!(e.selection,Selection::Event(j)if j==i){t.on}else{Color32::from_rgb(224,174,105)};painter.rect_filled(Rect::from_center_size(pos,vec2(5.,14.)),2.,color);
     if ui.interact(q,egui::Id::unique(("event",i,&anim_id)),egui::Sense::click()).on_hover_text(&ev.name).clicked(){e.selection=Selection::Event(i);e.key=None;e.playing=false;e.set_time(ev.time);}
    }
    continue;
   }
   let i=tracks[row_idx-1];
   let Some((bone,property,keys))=e.current_animation().and_then(|a|a.tracks.get(i)).map(|tr|{
    let from=tr.keys.partition_point(|k|k.time<axis.start-0.001);let to=tr.keys.partition_point(|k|k.time<=axis.start+axis.span+0.001);let keys=tr.keys[from..to].iter().enumerate().take(4096).map(|(k,v)|(from+k,v.clone())).collect::<Vec<_>>();(tr.bone.clone(),tr.property,keys)
   })else{continue};
   let name=e.project.scene.bone(&bone).map(|b|b.name.as_str()).unwrap_or(&bone);let text=format!("{name} · {}",property_title(property));let selected=e.key.is_some_and(|k|k.track==i);
   if selected{painter.rect_filled(lp,0.,t.hover);}
   let ic=match property{Property::X|Property::Y=>icons::TRANSLATE,Property::Rotation=>icons::ROTATE,_=>icons::SCALE};
   ic.paint(&painter,lp.left_center()+vec2(14.,0.),14.,selected,if selected{t.text}else{t.dim});
   let actual=e.rig.by_id.get(&bone).map(|&bi|e.pose.local[bi].get(property)).unwrap_or(0.);
   let value=if property==Property::Rotation{format!("{:.1}°",actual.to_degrees())}else{format!("{actual:.2}")};
   let value_galley=painter.layout_no_wrap(value,font(11.),t.dim);
   let value_left=lp.right()-7.-value_galley.size().x;
   painter.with_clip_rect(Rect::from_min_max(pos2(lp.left()+25.,lp.top()),pos2(value_left-6.,lp.bottom()))).text(lp.left_center()+vec2(26.,0.),Align2::LEFT_CENTER,&text,font(12.),if selected{t.text}else{t.dim});
   painter.galley(pos2(value_left,lp.center().y-value_galley.size().y/2.),value_galley,t.dim);
   if ui.interact(lp,egui::Id::unique(("track",i,&anim_id)),egui::Sense::click()).on_hover_text(&text).clicked(){
    e.selection=Selection::Bone(bone.clone());e.key=e.current_animation().and_then(|a|a.tracks.get(i)).and_then(|t|(!t.keys.is_empty()).then_some(KeySelect{track:i,key:0}));
   }
   for(k,key)in keys{
    let at=pos2(axis.x(key.time),rr.center().y);let resp=ui.interact(Rect::from_center_size(at,vec2(14.,20.)),egui::Id::unique(("key",i,k,&anim_id)),egui::Sense::click_and_drag()).on_hover_text(format!("{:.3} s · {:.3}",key.time,key.value));
    key_diamond(&painter.with_clip_rect(track_rect),at,e.key.is_some_and(|s|s.track==i&&s.key==k),key.interpolation);
    if resp.clicked(){e.selection=Selection::Bone(bone.clone());e.key=Some(KeySelect{track:i,key:k});e.playing=false;e.set_time(key.time);}
    if resp.drag_started()&&e.mode==Mode::Animate{e.begin_gesture();e.playing=false;e.selection=Selection::Bone(bone.clone());e.key=Some(KeySelect{track:i,key:k});let x=ui.ctx().input(|i|i.pointer.press_origin()).map(|p|p.x).unwrap_or(at.x);e.timeline_drag=Some(TimelineDrag::Key{track:i,key:k,start_x:x,start_time:key.time});}
   }
  }
 });
 if let Some(TimelineDrag::Key{track,key,start_x,start_time})=e.timeline_drag.clone(){
  if let Some(p)=ui.ctx().input(|i|i.pointer.interact_pos()){
   let time=e.snap_time(start_time+(p.x-start_x)/(axis.right-axis.left).max(1.)*axis.span);
   let overlap=e.current_animation().and_then(|a|a.tracks.get(track)).is_some_and(|tr|tr.keys.iter().enumerate().any(|(i,k)|i!=key&&(k.time-time).abs()<0.0001));
   if !overlap{if let Some(a)=e.project.scene.animation_mut(&anim_id){if let Ok(new)=a.move_key(track,key,time){e.key=Some(KeySelect{track,key:new});e.timeline_drag=Some(TimelineDrag::Key{track,key:new,start_x,start_time});e.set_time(time);}}}
  }
 }
}
fn graph(e:&mut Editor,ui:&mut Ui,r:Rect,axis:&Axis,labels:f32){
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
  let resp=ui.interact(Rect::from_center_size(at,vec2(14.,14.)),egui::Id::unique(("graph-key",i,k,&aid)),egui::Sense::click());if resp.clicked(){e.selection=Selection::Bone(bone.clone());e.key=Some(KeySelect{track:i,key:k});e.set_time(key.time);}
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
pub fn show(e:&mut Editor,ui:&mut Ui,r:Rect,ctx:&Context){
 let t=theme();let h=34.;let head=Rect::from_min_max(r.min,pos2(r.right(),r.top()+h));{let mut c=child(ui,"timeline-header",head);header(e,&mut c,ctx,r);}
 let label_width=197f32.min(r.width()*0.25);
 let body=Rect::from_min_max(pos2(r.left(),head.bottom()+3.),pos2(r.right(),r.bottom()-18.));
 let ruler_r=Rect::from_min_max(pos2(r.left()+label_width,body.top()),pos2(body.right(),body.top()+23.));
 let tracks=Rect::from_min_max(pos2(body.left(),ruler_r.bottom()),body.right_bottom());
 if body.height()<30.{return}
 let dur=e.duration();let scroll=ctx.input(|i|i.smooth_scroll_delta);let mods=ctx.input(|i|i.modifiers);
 if ctx.input(|i|i.pointer.hover_pos().is_some_and(|p|body.contains(p))){
  if mods.ctrl&&scroll.y.abs()>0.1{e.timeline_zoom=(e.timeline_zoom*(scroll.y*0.002).exp()).clamp(1.,64.);e.timeline_offset=(e.time-dur/e.timeline_zoom*0.5).clamp(0.,(dur-dur/e.timeline_zoom).max(0.));}
  else if mods.shift&&scroll.y.abs()>0.1{e.timeline_offset=(e.timeline_offset-scroll.y/500.*dur/e.timeline_zoom).clamp(0.,(dur-dur/e.timeline_zoom).max(0.));}
 }
 let span=(dur/e.timeline_zoom).max(0.01);e.timeline_offset=e.timeline_offset.clamp(0.,(dur-span).max(0.));let axis=Axis{left:ruler_r.left()+12.,right:ruler_r.right()-14.,start:e.timeline_offset,span};
 ui.painter().rect_filled(Rect::from_min_max(body.min,pos2(ruler_r.left(),ruler_r.bottom())),0.,t.raised);
 ui.painter().text(pos2(body.left()+7.,ruler_r.center().y),Align2::LEFT_CENTER,if e.graph{tr("Curve graph")}else{tr("Dope sheet")},bold(12.),t.text);
 ruler(e,ui,ruler_r,&axis);
 {let mut c=child(ui,"tl-tracks",tracks);if e.graph{graph(e,&mut c,tracks,&axis,label_width)}else{dope(e,&mut c,tracks,&axis,label_width)}}
 if ctx.input(|i|i.pointer.any_released())&&e.timeline_drag.take().is_some(){e.finish_gesture();}
 let footer=Rect::from_min_max(pos2(r.left(),r.bottom()-17.),r.max);
 ui.painter().rect_filled(footer,0.,t.panel);ui.painter().hline(footer.x_range(),footer.top(),Stroke::new(1.,t.line));
 let text=if e.status.is_empty(){if e.mode==Mode::Setup{tr("Setup · rest pose")}else{tr("Animate · edits key the playhead")}}else{&e.status};
 ui.painter().with_clip_rect(footer).text(footer.left_center()+vec2(4.,0.),Align2::LEFT_CENTER,text,font(11.),if e.bad{t.bad}else if e.status==tr("Project saved")||e.status.starts_with("Exported "){t.good}else{t.dim});
 let state=format!("{}%",(e.timeline_zoom*100.)as i32);ui.painter().text(footer.right_center()-vec2(4.,0.),Align2::RIGHT_CENTER,state,font(11.),t.dim);
}
