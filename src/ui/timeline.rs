use ply::model::*;
use super::{editor::{Editor,Mode,Selection,TimelineDrag,Dialog},icons,i18n::tr,theme::*,widgets::*};
use egui::{Align2,Color32,Context,Rect,Stroke,Ui,pos2,vec2};

use std::collections::{BTreeMap,HashMap,HashSet};
fn property_label(p:Property)->&'static str{match p{Property::X=>"Position X",Property::Y=>"Position Y",Property::Rotation=>"Rotation",Property::ScaleX=>"Scale X",Property::ScaleY=>"Scale Y"}}
fn property_title(p:Property)->&'static str{tr(property_label(p))}
fn channel_matches(label:&'static str,query:&str)->bool{query.is_empty()||label.to_lowercase().contains(query)||super::i18n::vi_text(label).to_lowercase().contains(query)}
#[derive(Clone,Copy,Debug)]
struct TimedKey{time:f32,key:TimelineKey}
struct BoneGroup{id:Id,name:String,tracks:Vec<usize>,keys:Vec<TimedKey>}
struct SheetCache{
 stamp:(u64,u64,u64),animation:Id,bones:Vec<BoneGroup>,all:Vec<TimedKey>,advanced:Vec<AdvancedTrackRef>,events:Vec<(f32,usize)>,
}
impl SheetCache{
 fn build(e:&Editor,a:&Animation)->Self{
  let mut bones=Vec::<BoneGroup>::new();let mut by_bone=HashMap::new();let mut all=Vec::new();
  for (i,track) in a.tracks.iter().enumerate(){
   if track.keys.is_empty(){continue}
   let group=*by_bone.entry(track.bone.clone()).or_insert_with(||{
    let name=e.project.scene.bone(&track.bone).map(|b|b.name.clone()).unwrap_or_else(||track.bone.clone());
    let index=bones.len();bones.push(BoneGroup{id:track.bone.clone(),name,tracks:Vec::new(),keys:Vec::new()});index
   });
   bones[group].tracks.push(i);
   for (key,k) in track.keys.iter().enumerate(){let item=TimedKey{time:k.time,key:TimelineKey{track:TimelineTrack::Bone(i),key}};bones[group].keys.push(item);all.push(item);}
  }
  for g in &mut bones{g.tracks.sort_by_key(|&i|Property::ALL.iter().position(|p|*p==a.tracks[i].property));g.keys.sort_unstable_by(|a,b|a.time.total_cmp(&b.time).then(a.key.track.cmp(&b.key.track)));}
  bones.sort_by_key(|g|e.rig.by_id.get(&g.id).copied().unwrap_or(usize::MAX));
  let advanced=a.advanced_tracks().collect::<Vec<_>>();
  for &track in &advanced{for key in 0..a.advanced_key_count(track){if let Some(time)=a.advanced_key_time(AdvancedKeyRef{track,key}){all.push(TimedKey{time,key:TimelineKey{track:TimelineTrack::Advanced(track),key}})}}}
  all.sort_unstable_by(|a,b|a.time.total_cmp(&b.time).then(a.key.track.cmp(&b.key.track)));
  let mut events=a.events.iter().enumerate().map(|(i,e)|(e.time,i)).collect::<Vec<_>>();events.sort_unstable_by(|a,b|a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
  Self{stamp:e.course_stamp(),animation:a.id.clone(),bones,all,advanced,events}
 }
}
pub(super) struct TimelineView{
 width:f32,expanded:HashSet<Id>,pinned:HashSet<Id>,query:String,pinned_only:bool,cache:Option<SheetCache>,range:Option<(Id,f32,f32)>,reveal_top:bool,scroll:f32,marquee:Option<Marquee>,
}
/// Keys chosen by pulling a box over them. Where it began is kept in time and rows, so it stays put while the sheet scrolls.
struct Marquee{time:f32,y:f32,summary:bool,base:Vec<TimelineKey>}
impl Default for TimelineView{fn default()->Self{Self{width:197.,expanded:HashSet::new(),pinned:HashSet::new(),query:String::new(),pinned_only:false,cache:None,range:None,reveal_top:false,scroll:0.,marquee:None}}}
impl TimelineView{
 #[cfg(test)] pub(super) fn course_test_focus(&mut self,bone:&str,phase:u8){match phase{0=>{self.expanded.insert(bone.into());},1=>{self.pinned.insert(bone.into());},2=>self.query="Rotation".into(),3=>self.pinned_only=true,_=>{}}}
 pub(super) fn course_focus(&self)->(bool,bool,bool,bool){(!self.expanded.is_empty(),!self.pinned.is_empty(),self.query.trim().eq_ignore_ascii_case("Rotation")||self.query.trim().eq_ignore_ascii_case(super::i18n::vi_text("Rotation")),self.pinned_only)}
 pub(super) fn reveal_course_channel(&mut self,bone:Option<&str>,query:&str){if let Some(id)=bone{self.expanded.insert(id.to_owned());}self.query=query.to_owned();self.pinned_only=false;self.reveal_top=true;}
 pub(super) fn requested_width(&self)->f32{self.width}
 pub(super) fn set_width(&mut self,width:f32){self.width=width;}
 pub(super) fn clear_sheet_cache(&mut self){self.cache=None;}
 pub(super) fn forget_range(&mut self){self.range=None;}
 pub(super) fn reset_document(&mut self){let width=self.width;*self=Self::default();self.width=width;}
 pub(super) fn playback_range(&self,aid:&str,duration:f32)->Option<(f32,f32)>{
  let (id,a,b)=self.range.as_ref()?;let end=b.min(duration);(id==aid&&end-*a>=0.001).then_some((*a,end))
 }
 pub(super) fn range_set(&mut self,aid:&str,dur:f32,time:f32,start:bool,fps:u32){
  let (mut a,mut b)=self.playback_range(aid,dur).unwrap_or((0.,dur));let step=(1./fps.max(1)as f32).min(dur);
  if start{a=time.clamp(0.,(b-step).max(0.));}else{b=time.clamp((a+step).min(dur),dur);}
  self.range=Some((aid.to_owned(),a,b));
 }
}
struct Axis{left:f32,right:f32,start:f32,span:f32}
impl Axis{fn x(&self,time:f32)->f32{self.left+(time-self.start)/self.span.max(0.001)*(self.right-self.left)}fn time(&self,x:f32)->f32{self.start+(x-self.left)/(self.right-self.left).max(1.)*self.span}}
fn jump(e:&mut Editor,dir:i8){
 let dur=e.duration();let t=e.time;let time=match dir{-2=>0.,2=>dur,-1|1=>{
  let mut target=if dir<0{0.0f32}else{dur};
  if let Some(a)=e.current_animation(){
   let selected=e.key.map(|k|k.track);let selected_bone=e.selected_bone();
   for (i,track) in a.tracks.iter().enumerate(){
    if selected.is_some_and(|s|s!=i)||selected.is_none()&&e.only_selected&&selected_bone.as_ref()!=Some(&track.bone){continue}
    let p=if dir<0{track.keys.partition_point(|k|k.time<t-0.0001).checked_sub(1)}else{Some(track.keys.partition_point(|k|k.time<=t+0.0001))};
    if let Some(k)=p.and_then(|i|track.keys.get(i)){target=if dir<0{target.max(k.time)}else{target.min(k.time)};}
   }
   for tr in a.advanced_tracks(){let mut lo=0;let mut hi=a.advanced_key_count(tr);while lo<hi{let mid=(lo+hi)/2;let time=a.advanced_key_time(AdvancedKeyRef{track:tr,key:mid}).unwrap_or(f32::INFINITY);if if dir<0{time<t-0.0001}else{time<=t+0.0001}{lo=mid+1}else{hi=mid}}
    if let Some(i)=if dir<0{lo.checked_sub(1)}else{Some(lo)}{if let Some(time)=a.advanced_key_time(AdvancedKeyRef{track:tr,key:i}){target=if dir<0{target.max(time)}else{target.min(time)};}}}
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
const RATES:[(f32,&str);5]=[(0.1,"10%"),(0.25,"25%"),(0.5,"50%"),(1.,"100%"),(2.,"200%")];
fn rate_rows(e:&mut Editor,ui:&mut Ui){
 for (v,name) in RATES{if ui.add(egui::Button::selectable((e.rate-v).abs()<0.001,name).min_size(vec2(44.,24.))).clicked(){e.rate=v;}}
}
/// How fast the editor plays. Anything but the real speed stands out, so that nobody forgets it.
fn rate_button(e:&mut Editor,ui:&mut Ui){
 let t=theme();let slow=(e.rate-1.).abs()>0.001;let name=RATES.iter().find(|r|(r.0-e.rate).abs()<0.001).map_or("",|r|r.1);
 let (r,resp)=ui.allocate_exact_size(vec2(43.,TRANSPORT_HEIGHT),egui::Sense::click());let b=Rect::from_center_size(r.center(),vec2(41.,TRANSPORT_PAINT));
 ui.painter().rect_filled(b,7.,if resp.hovered()||resp.has_focus(){t.hover}else if slow{t.raised}else{Color32::TRANSPARENT});
 ui.painter().text(b.center(),Align2::CENTER_CENTER,name,bold(11.5),if slow{t.time()}else{t.dim});
 resp.widget_info(||egui::WidgetInfo::labeled(egui::Role::Button,true,tr("Playback speed")));
 let resp=resp.on_hover_text(tr("Playback speed"));
 popup(&resp,258.,|ui|{ui.horizontal(|ui|{ui.spacing_mut().item_spacing.x=4.;rate_rows(e,ui);});ui.add_space(3.);note(ui,tr("Only how fast you watch it here. The animation itself and the game stay the same."));});
}
/// Name, a copy, and how fast the whole animation is.
fn animation_menu(e:&mut Editor,ui:&mut Ui){
 let Some((id,name,long))=e.current_animation().map(|a|(a.id.clone(),a.name.clone(),a.duration))else{return};
 let draft=egui::Id::unique(("animation-name",&id));
 ui.label(egui::RichText::new(tr("Name")).font(bold(12.)));ui.add_space(3.);
 let mut text=ui.data(|d|d.get_temp::<String>(draft)).unwrap_or_else(||name.clone());
 let field=ui.add(egui::TextEdit::singleline(&mut text).id(draft.with("field")).desired_width(f32::INFINITY));
 if field.changed(){ui.data_mut(|d|d.insert_temp(draft,text.clone()));}
 if field.lost_focus(){
  ui.data_mut(|d|d.remove::<String>(draft));let new=text.trim().to_owned();
  if !new.is_empty()&&new!=name&&!ui.input(|i|i.key_pressed(egui::Key::Escape)){
   if e.project.scene.animations.iter().any(|a|a.name==new&&a.id!=id){e.say(tr("Another animation already has this name"),true);}
   else if e.edit(true,|p|p.rename_animation(&id,&new)){e.say("",false);}
  }
 }
 ui.add_space(3.);note(ui,tr("Your game plays it by this name, so change it there as well."));
 rule(ui);
 if menu_row(ui,tr("Duplicate this animation"),"",Some(icons::COPY)).clicked(){ui.close();let mut new=None;if e.edit(true,|p|{new=Some(p.duplicate_animation(&id)?);Ok(())}){e.show_animation(new);}}
 rule(ui);
 ui.label(egui::RichText::new(tr("Speed of the whole animation")).font(bold(12.)));ui.add_space(3.);
 ui.horizontal(|ui|{ui.spacing_mut().item_spacing.x=6.;
  if button(ui,tr("Slower"),false).on_hover_text(tr("A quarter longer")).clicked(){e.stretch_animation((long*1.25).min(3600.));}
  if button(ui,tr("Faster"),false).on_hover_text(tr("A fifth shorter")).clicked(){e.stretch_animation((long*0.8).max(0.01));}
  let held=egui::Id::unique(("animation-length",&id));let mut d=ui.data(|m|m.get_temp::<f32>(held)).unwrap_or(long);
  let r=ui.add_sized([72.,32.],egui::DragValue::new(&mut d).range(0.01..=3600.).speed(0.01).suffix(" s").max_decimals(2)).on_hover_text(tr("New length, with all its keys"));
  // One step of the history, when the hand lets go.
  if r.changed(){ui.data_mut(|m|m.insert_temp(held,d));}
  if r.drag_stopped()||r.lost_focus(){ui.data_mut(|m|m.remove::<f32>(held));e.stretch_animation(d);}
 });
 ui.add_space(3.);note(ui,tr("All keys keep their share of the time. To change only some, choose them and pull the bar above them."));
 rule(ui);
 if menu_row(ui,tr("Remove animation"),"",Some(icons::TRASH)).clicked(){ui.close();remove_animation(e);}
}
/// Where the bar above the chosen keys begins and ends, if they lie at different times.
fn chosen_span(e:&Editor)->Option<(f32,f32)>{
 if e.mode!=Mode::Animate||e.selected_keys.len()<2{return None}let a=e.current_animation()?;
 let (lo,hi)=e.selected_keys.iter().filter_map(|k|a.timeline_key_time(*k)).fold((f32::MAX,f32::MIN),|(l,h),t|(l.min(t),h.max(t)));
 (hi-lo>0.0005).then_some((lo,hi))
}
/// The bar above chosen keys. Pulling one of its ends makes that part of the animation slower or faster.
fn stretch_bar(e:&mut Editor,ui:&mut Ui,r:Rect,axis:&Axis){
 let Some((lo,hi))=chosen_span(e)else{return};let t=theme();
 let y=r.bottom()-5.;let p=ui.painter().with_clip_rect(Rect::from_min_max(pos2(axis.left-7.,r.top()),pos2(axis.right+7.,r.bottom())));
 let (a,b)=(axis.x(lo),axis.x(hi));p.line_segment([pos2(a,y),pos2(b,y)],Stroke::new(4.,t.time().gamma_multiply(0.55)));
 for (side,x,grip,hold) in [(0,a,lo,hi),(1,b,hi,lo)]{
  if x<axis.left-1.||x>axis.right+1.{continue}
  let at=Rect::from_center_size(pos2(x,y),vec2(7.,10.));
  let resp=ui.interact(Rect::from_center_size(pos2(x,y-1.),vec2(15.,15.)),egui::Id::unique(("stretch-keys",side)),egui::Sense::drag()).on_hover_cursor(egui::CursorIcon::ResizeHorizontal);let resp=if e.timeline_drag.is_some(){resp}else{resp.on_hover_text(tr("Pull to make the chosen keys slower or faster"))};
  p.rect(at,2.,if resp.hovered()||resp.dragged(){t.text}else{t.time()},Stroke::new(1.,t.raised),egui::StrokeKind::Outside);
  if resp.drag_started(){e.begin_gesture();e.playing=false;e.timeline_drag=Some(super::editor::TimelineDrag::Stretch{keys:e.selected_keys.clone(),hold,grip});}
 }
 if let Some(super::editor::TimelineDrag::Stretch{keys,hold,grip})=e.timeline_drag.clone(){if let (Some(q),Some(id))=(ui.ctx().input(|i|i.pointer.interact_pos()),e.anim.clone()){
  let least=1./e.fps.max(1)as f32;let to=e.snap_time(axis.time(q.x));let to=if grip>hold{to.max((hold+least).min(grip))}else{to.min((hold-least).max(grip))};
  let mut next=None;e.reshape(|p|{next=Some(p.scene.animation_mut(&id).ok_or("Missing animation")?.stretch_keys(&keys,hold,(to-hold)/(grip-hold))?);Ok(())});
  // A place where keys would fall on others is passed over.
  if let Some(k)=next{e.selected_keys=k;e.timeline_primary(e.selected_keys.last().copied());e.pose_dirty=true;}
 }}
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
   if !narrow{rate_button(e,ui);}
  });divider(ui);
  let mut anim=e.anim.clone();let mut opts=vec![(None,tr("No animation").into())];opts.extend(e.project.scene.animations.iter().map(|a|(Some(a.id.clone()),a.name.clone())));
  if combo(ui,"animation-clip",&mut anim,&opts,if compact{96.}else{112.}){e.show_animation(anim);}
  if icon(ui,icons::PLUS,false,26.,tr("New animation"),"").clicked(){e.draft_name=format!("Animation {}",e.project.scene.animations.len()+1);e.draft_duration=2.;e.dialog=Some(Dialog::Animation);}
  if e.anim.is_some()&&e.mode==Mode::Animate{let b=icon(ui,icons::TUNE,false,26.,tr("Name, copy and speed of this animation"),"");popup(&b,272.,|ui|animation_menu(e,ui));}
  if !narrow{if let Some(id)=e.anim.clone(){
   if let Some(a)=e.current_animation(){let looped=a.looping;let mut d=a.duration;
    if width>1240.{ui.label(egui::RichText::new(tr("Duration")).size(12.).color(theme().dim));}
    if ui.add_sized([63.,24.],egui::DragValue::new(&mut d).range(0.01..=3600.).speed(0.05).suffix(" s").max_decimals(2)).on_hover_text(tr("Duration")).changed(){e.set_duration(d);}
    if icon(ui,icons::LOOP,looped,28.,tr("Loop"),"").clicked(){e.edit(false,|p|{p.scene.animation_mut(&id).unwrap().looping=!looped;Ok(())});}
   }
  }}
  divider(ui);
  ui.add_enabled_ui(can,|ui|{
   if !narrow&&icon(ui,icons::KEY_ADD,false,28.,tr("Key pose"),"K").clicked(){e.key_pose()}
   if !narrow{let b=icon(ui,icons::KEY_COPY,false,28.,tr("Copy, paste and turn poses"),"");popup(&b,282.,|ui|keys_menu(e,ui));}
   if !compact{
    if icon(ui,icons::EVENT,false,28.,tr("Add event"),"").clicked(){e.draft_name="event".into();e.draft_value.clear();e.dialog=Some(Dialog::Event)}
    if icon(ui,icons::ONION,e.onion,28.,tr("Onion skin"),"").clicked(){e.onion=!e.onion;e.texture_dirty=true;}
   }
  });
  if !narrow&&icon(ui,icons::MAGNET,e.snap,28.,tr("Snap frames"),"").clicked(){e.snap=!e.snap;}
  if !compact{let mut fps=e.fps;let opts=[12,24,30,60].map(|f|(f,format!("{f} fps")));if combo(ui,"fps",&mut fps,&opts,62.){e.fps=fps;}if icon(ui,icons::POINTER,e.only_selected,28.,tr("Selected bone tracks"),"").clicked(){e.only_selected=!e.only_selected;}}
  if icon(ui,if e.graph{icons::LAYERS}else{icons::GRAPH},e.graph,28.,if e.graph{tr("Dope sheet")}else{tr("Curve graph")},"").clicked(){e.graph=!e.graph;e.timeline_collapsed=false;}
  if !compact&&icon(ui,icons::BLEND,false,28.,tr("Animation mixer"),"F3").clicked(){e.toggle_mixer();}
  let opts=icon(ui,icons::DOTS,false,28.,tr("Timeline options"),"");
  popup(&opts,248.,|ui|{
   if narrow{
    ui.horizontal(|ui|{ui.spacing_mut().item_spacing.x=3.;rate_rows(e,ui);});rule(ui);
    ui.add_enabled_ui(can,|ui|{
     if menu_row(ui,tr("First frame"),"",Some(icons::START)).clicked(){ui.close();jump(e,-2)}
     if menu_row(ui,tr("Last frame"),"",Some(icons::END)).clicked(){ui.close();jump(e,2)}
     if menu_row(ui,tr("Key pose"),"K",Some(icons::KEY_ADD)).clicked(){ui.close();e.key_pose()}
    });rule(ui);keys_menu(e,ui);rule(ui);
    if let Some(id)=e.anim.clone(){if let Some(a)=e.current_animation(){let mut d=a.duration;let mut looping=a.looping;
     ui.horizontal(|ui|{ui.label(tr("Duration"));if ui.add(egui::DragValue::new(&mut d).range(0.01..=3600.).speed(0.05).suffix(" s").max_decimals(2)).changed(){e.set_duration(d);}});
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
   ui.add_enabled_ui(e.anim.is_some(),|ui|{if menu_row(ui,tr("Duplicate this animation"),"",Some(icons::COPY)).clicked(){ui.close();if let Some(id)=e.anim.clone(){let mut new=None;if e.edit(true,|p|{new=Some(p.duplicate_animation(&id)?);Ok(())}){e.show_animation(new);}}}if menu_row(ui,tr("Remove animation"),"",Some(icons::TRASH)).clicked(){ui.close();remove_animation(e);}});
  });
  ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui|{
   if icon(ui,if e.timeline_collapsed{icons::PLUS}else{icons::MINUS},false,28.,if e.timeline_collapsed{tr("Expand timeline")}else{tr("Collapse timeline")},"").clicked(){e.timeline_collapsed=!e.timeline_collapsed;ctx.request_repaint();}
   let mut time=e.time;if ui.add_sized([76.,27.],egui::DragValue::new(&mut time).range(0.0..=e.duration()).speed(1./e.fps as f32).suffix(" s").max_decimals(3)).on_hover_text(format!("{} · F {:04} · {} fps",tr("Playhead time"),(e.time*e.fps as f32).round()as u32,e.fps)).changed(){e.playing=false;e.set_time(time)}
   if !narrow{ui.label(egui::RichText::new(format!("F {:04}",(e.time*e.fps as f32).round()as u32)).font(bold(12.)).color(theme().dim)).on_hover_text(format!("{} fps",e.fps));}
  });
 });
}
fn grid_ticks(axis:&Axis,fps:u32)->f32{
 let px=(axis.right-axis.left)/axis.span.max(0.001);let f=fps.max(1)as f32;
 for n in [1.,2.,3.,5.,10.,15.,30.,60.,120.,300.,600.,1800.,3600.,7200.,18000.,36000.,108000.]{
  if n/f*px>=48.{return n/f}
 }108000./f
}
fn ruler(e:&mut Editor,ui:&mut Ui,r:Rect,axis:&Axis,view:&mut TimelineView){
 let t=theme();let p=ui.painter();p.rect_filled(r,0.,t.raised);let step=grid_ticks(axis,e.fps);let mut time=(axis.start/step).floor()*step;
 // Loop region is preview-only. No mutation of the saved clip duration.
 if let Some((a,b))=e.anim.as_deref().and_then(|id|view.playback_range(id,e.duration())){
  let left=axis.x(a).clamp(axis.left,axis.right);let right=axis.x(b).clamp(axis.left,axis.right);
  let ink=if e.current_animation().is_some_and(|a|a.looping){key_color(1)}else{t.dim};
  p.rect_filled(Rect::from_min_max(pos2(left,r.top()),pos2(right,r.top()+3.)),1.,ink);
  for x in [axis.x(a),axis.x(b)]{if x>=axis.left&&x<=axis.right{p.line_segment([pos2(x,r.top()),pos2(x,r.bottom())],Stroke::new(1.,ink));}}
 }
 while time<=axis.start+axis.span+step&&time<=e.duration()+0.0001{
  let x=axis.x(time);if x>=axis.left&&x<=axis.right{
   p.line_segment([pos2(x,r.bottom()-7.),pos2(x,r.bottom())],Stroke::new(1.,t.dim));
   let label=p.layout_no_wrap(format!("{}",(time*e.fps as f32).round()as u32),font(11.),t.dim);
   if x+3.+label.size().x<=r.right(){p.galley(pos2(x+3.,r.top()+4.),label,t.dim);}
  }time+=step
 }
 let at=axis.x(e.time);if at>=axis.left&&at<=axis.right{p.line_segment([pos2(at,r.top()),pos2(at,r.bottom())],Stroke::new(1.6,t.time()));p.add(egui::Shape::convex_polygon(vec![pos2(at-5.,r.top()),pos2(at+5.,r.top()),pos2(at,r.top()+7.)],t.time(),Stroke::NONE));}
 let resp=ui.interact(r,egui::Id::unique("timeline-ruler"),egui::Sense::click_and_drag()).on_hover_text(tr("Frame ruler · Shift-drag to set preview loop"));
 let range_drag=egui::Id::unique("timeline-loop-drag");
 if resp.drag_started()&&ui.ctx().input(|i|i.modifiers.shift){if let Some(pos)=ui.ctx().input(|i|i.pointer.press_origin()){let a=e.snap_time(axis.time(pos.x)).clamp(0.,e.duration());ui.ctx().data_mut(|d|d.insert_temp(range_drag,a));}}
 let anchor=ui.ctx().data(|d|d.get_temp::<f32>(range_drag));
 if resp.dragged()&&anchor.is_some(){if let (Some(a),Some(pos),Some(id))=(anchor,resp.interact_pointer_pos(),e.anim.as_deref()){
  let b=e.snap_time(axis.time(pos.x)).clamp(0.,e.duration());
  if (b-a).abs()>=1./e.fps.max(1)as f32{view.range=Some((id.to_owned(),a.min(b),a.max(b)));e.playing=false;}
 }}else if (resp.clicked()||resp.dragged())&&anchor.is_none(){if let Some(p)=resp.interact_pointer_pos(){e.playing=false;e.set_time(e.snap_time(axis.time(p.x)));}}
 if resp.drag_stopped(){ui.ctx().data_mut(|d|d.remove::<f32>(range_drag));}
}
fn row_grid(p:&egui::Painter,r:Rect,axis:&Axis,time:f32,fps:u32){
 let t=theme();let step=grid_ticks(axis,fps);let mut tick=(axis.start/step).floor()*step;
 while tick<=axis.start+axis.span+step{let x=axis.x(tick);if x>=axis.left&&x<=axis.right{p.line_segment([pos2(x,r.top()),pos2(x,r.bottom())],Stroke::new(0.7,t.line));}tick+=step}
 let x=axis.x(time);if x>=axis.left&&x<=axis.right{p.line_segment([pos2(x,r.top()),pos2(x,r.bottom())],Stroke::new(1.3,t.time()));}
}
/// Where: blue. Turn: teal. Size: violet. Events: coral. All of a pose: amber, like time itself.
fn key_color(kind:u8)->Color32{
 use super::sheets::Family::*;
 match kind{0=>Files,1=>Bones,2=>Motion,3=>Cuts,_=>Time}.front(theme().dark)
}
fn property_color(p:Property)->Color32{key_color(match p{Property::X|Property::Y=>0,Property::Rotation=>1,Property::ScaleX|Property::ScaleY=>2})}
fn key_diamond(p:&egui::Painter,at:egui::Pos2,selected:bool,interp:Interpolation,color:Color32){
 let t=theme();let c=if selected{t.text}else{color};let fill=if interp==Interpolation::Step{t.panel}else{c};
 let pts=vec![at+vec2(0.,-5.5),at+vec2(5.5,0.),at+vec2(0.,5.5),at+vec2(-5.5,0.)];
 p.add(egui::Shape::convex_polygon(pts,fill,Stroke::new(1.1,c)));
}
fn connector(p:&egui::Painter,axis:&Axis,y:f32,a:f32,b:f32,interp:Interpolation,color:Color32){
 if interp==Interpolation::Step||b<=a{return}
 let left=axis.x(a).max(axis.left);let right=axis.x(b).min(axis.right);
 if right-left>11.{p.line_segment([pos2(left+5.,y),pos2(right-5.,y)],Stroke::new(if interp==Interpolation::Bezier{1.2}else{0.8},color.gamma_multiply(0.52)));}
}
/// Bound work to visible physical columns. At an overfull pixel span, show a
/// cluster with an anchored chooser for exact-time groups; never move
/// unrelated keys merely because they overlap at this zoom.
fn visible_groups(keys:&[TimedKey],axis:&Axis)->Vec<(usize,usize,usize)>{
 let mut i=keys.partition_point(|k|k.time<axis.start-0.00001);let last=keys.partition_point(|k|k.time<=axis.start+axis.span+0.00001);
 let mut result=Vec::new();let dt=axis.span/(axis.right-axis.left).max(1.)*12.;
 while i<last{let time=keys[i].time;let exact=i+keys[i..last].partition_point(|k|k.time==time);
  let next=i+keys[i..last].partition_point(|k|k.time<time+dt);
  let next=next.max(exact);result.push((i,exact,next));i=next;
 }result
}
fn time_key(time:f32)->u32{if time==0.{0}else{time.to_bits()}}
#[derive(Default)]
struct SelectionCounts{all:BTreeMap<u32,usize>,bones:HashMap<Id,BTreeMap<u32,usize>>,tracks:HashMap<TimelineTrack,Vec<usize>>}
impl SelectionCounts{
 fn new(a:&Animation,keys:&HashSet<TimelineKey>)->Self{
  let mut counts=Self::default();
  for &key in keys{if let Some(time)=a.timeline_key_time(key){let at=time_key(time);*counts.all.entry(at).or_default()+=1;counts.tracks.entry(key.track).or_default().push(key.key);
   if let TimelineTrack::Bone(i)=key.track{if let Some(track)=a.tracks.get(i){*counts.bones.entry(track.bone.clone()).or_default().entry(at).or_default()+=1;}}
  }}for indices in counts.tracks.values_mut(){indices.sort_unstable();}counts
 }
}
fn cluster_menu(resp:&egui::Response,title:&str,count:usize,mut row:impl FnMut(&mut Ui,usize)){
 popup(resp,258.,|ui|{
  ui.label(egui::RichText::new(title).font(bold(12.)));
  ui.spacing_mut().item_spacing.y=0.;
  egui::ScrollArea::vertical().max_height(210.).id_salt("overlap-items").show_rows(ui,30.,count,|ui,range|{for i in range{ui.push_id(i,|ui|row(ui,i));}});
 });
}
fn key_menu_label(fps:u32,time:f32,index:usize)->String{format!("#{} · F {} · {:.8} s",index+1,(time*fps as f32).round()as u32,time)}
fn selected_in_range(counts:&SelectionCounts,track:TimelineTrack,from:usize,end:usize)->Option<TimelineKey>{
 let keys=counts.tracks.get(&track)?;let key=*keys.get(keys.partition_point(|&i|i<from))?;
 (key<end).then_some(TimelineKey{track,key})
}
fn summary_keys(e:&mut Editor,ui:&mut Ui,p:&egui::Painter,track_rect:Rect,axis:&Axis,y:f32,keys:&[TimedKey],selection:Option<&BTreeMap<u32,usize>>,target:Selection,scope:&str){
 let p=p.with_clip_rect(track_rect);let t=theme();let groups=visible_groups(keys,axis);
 for (from,to,end) in groups{let crowded=end>to;
  let time=keys[from].time;let at=pos2(axis.x(time),y);let selected=selection.and_then(|s|s.get(&time_key(time))).copied().unwrap_or(0);let all=selected==to-from;
  let some=selected>0||crowded&&selection.is_some_and(|s|s.range(time_key(time)..=time_key(keys[end-1].time)).next().is_some());
  let c=if some{t.text}else{key_color(4)};let fill=if some&&!all{t.panel}else{c};
  if crowded{p.rect_filled(Rect::from_center_size(at,vec2(3.,10.)),1.,c);}
  else{p.add(egui::Shape::convex_polygon(vec![at+vec2(0.,-6.),at+vec2(6.,0.),at+vec2(0.,6.),at+vec2(-6.,0.)],fill,Stroke::new(1.,c)));}
  let hit=Rect::from_center_size(at,vec2(12.,20.)).intersect(track_rect);if hit.width()<=0.{continue}
  let resp=ui.interact(hit,egui::Id::unique(("summary-key",scope,time.to_bits())),egui::Sense::click_and_drag())
   .on_hover_text(if crowded{tr("Overlapping keys · click to choose").to_owned()}else{format!("F {} · {} {} · {}",(time*e.fps as f32).round()as u32,to-from,tr("keys"),tr("Shift-click to select multiple"))});
  if crowded{
   // Popup only performs exact group enumeration when opened. A zoom level
   // can never make an otherwise valid key uneditable.
   popup(&resp,258.,|ui|{
    ui.label(egui::RichText::new(tr("Choose pose")).font(bold(12.)));
    let mut ranges=Vec::new();let mut i=from;
    while i<end{let j=i+keys[i..end].partition_point(|k|k.time==keys[i].time);ranges.push((i,j));i=j;}
    ui.spacing_mut().item_spacing.y=0.;
    egui::ScrollArea::vertical().max_height(210.).id_salt("pose-overlap-items").show_rows(ui,30.,ranges.len(),|ui,range|{
     for row in range{let(a,b)=ranges[row];let label=format!("{} · {} {}",key_menu_label(e.fps,keys[a].time,row),b-a,tr("keys"));
      ui.push_id(row,|ui|{if menu_row(ui,&label,"",Some(icons::KEYFRAME)).clicked(){let group=keys[a..b].iter().map(|k|k.key).collect::<Vec<_>>();e.timeline_select_group(&group,target.clone(),ui.ctx().input(|i|i.modifiers.shift));ui.close();}});
     }
    });
   });
   if resp.drag_started()&&e.mode==Mode::Animate{
    // No chooser selection = no edit. The anchor is an actual selected key
    // within this cluster, never an adjacent unselected timestamp.
    let selected=e.selected_keys.iter().copied().collect::<HashSet<_>>();
    if let Some(k)=keys[from..end].iter().find(|k|selected.contains(&k.key)){let x=ui.ctx().input(|i|i.pointer.press_origin()).map_or(at.x,|p|p.x);e.timeline_begin_drag(k.key,target.clone(),x);}
   }
  }else{
   if resp.clicked(){let group=keys[from..to].iter().map(|k|k.key).collect::<Vec<_>>();e.timeline_select_group(&group,target.clone(),ui.ctx().input(|i|i.modifiers.shift));}
   if resp.drag_started()&&e.mode==Mode::Animate{let group=keys[from..to].iter().map(|k|k.key).collect::<Vec<_>>();let x=ui.ctx().input(|i|i.pointer.press_origin()).map_or(at.x,|p|p.x);e.timeline_begin_group_drag(&group,target.clone(),x);}
  }
 }
}
#[derive(Clone,Copy)]
enum SheetRow{Events,Bone(usize),Property(usize),Advanced(AdvancedTrackRef)}
fn dope(e:&mut Editor,ui:&mut Ui,r:Rect,axis:&Axis,label_width:f32,view:&mut TimelineView){
 let Some(anim_id)=e.anim.clone()else{note(ui,tr("Create an animation to key a pose."));return};
 let Some(a)=e.current_animation()else{return};
 let live_counts=if e.course_edit_in_progress()&&e.canvas_drag.is_some(){Some(a.tracks.iter().map(|t|t.keys.len()).sum::<usize>()+a.advanced_tracks().map(|t|a.advanced_key_count(t)).sum::<usize>())}else{None};
 if view.cache.as_ref().is_none_or(|c|c.stamp!=e.course_stamp()||c.animation!=anim_id||live_counts.is_some_and(|n|n!=c.all.len())){view.cache=Some(SheetCache::build(e,a));}
 let cache=view.cache.take().unwrap();let selected=e.selected_bone();let selected_slot=e.selected_slot();let selected_attachment=e.selected_attachment();
 let query=view.query.trim().to_lowercase();let matches=|name:&str,id:&str|query.is_empty()||name.to_lowercase().contains(&query)||id.to_lowercase().contains(&query);
 let mut rows=Vec::new();if !view.pinned_only{rows.push(SheetRow::Events);}
 for pinned in [true,false]{for (i,g) in cache.bones.iter().enumerate(){
  let is_pin=view.pinned.contains(&g.id);let bone_match=matches(&g.name,&g.id);
  let channel_match=|i:usize|channel_matches(property_label(a.tracks[i].property),&query);
  let property_match=!query.is_empty()&&g.tracks.iter().any(|&i|channel_match(i));
  if is_pin!=pinned||view.pinned_only&&!is_pin||e.only_selected&&!is_pin&&selected.as_ref()!=Some(&g.id)||!bone_match&&!property_match{continue}
  rows.push(SheetRow::Bone(i));if view.expanded.contains(&g.id)||property_match&&!bone_match{
   rows.extend(g.tracks.iter().copied().filter(|&i|bone_match||channel_match(i)).map(SheetRow::Property));
  }
 }}
 if !view.pinned_only{for &t in &cache.advanced{
  let slot=a.advanced_slot(t);let attachment=a.advanced_attachment(t);
  if e.only_selected&&t.property!=AdvancedProperty::DrawOrder&&!slot.is_some_and(|id|Some(id)==selected_slot.as_deref())&&!attachment.is_some_and(|id|Some(id)==selected_attachment.as_deref()){continue}
  let label=slot.and_then(|id|e.project.scene.slot(id).map(|s|s.name.as_str())).or_else(||attachment.and_then(|id|e.project.scene.attachment(id).map(|a|a.name.as_str()))).unwrap_or(t.property.label());
  if matches(label,slot.or(attachment).unwrap_or(t.property.label()))||query.is_empty()||channel_matches(t.property.label(),&query){rows.push(SheetRow::Advanced(t))}
 }}
 let mut selected_keys=e.selected_keys.iter().copied().collect::<HashSet<_>>();
 if selected_keys.is_empty(){if let Some(key)=e.key{selected_keys.insert(TimelineKey{track:TimelineTrack::Bone(key.track),key:key.key});}else if let Some(key)=e.advanced_key{selected_keys.insert(TimelineKey{track:TimelineTrack::Advanced(key.track),key:key.key});}}
 let counts=SelectionCounts::new(a,&selected_keys);
 let row_h=24.;let t=theme();
 // Summary is fixed, independent of scroll/focus/filter, and contains only
 // pose/channel keys (events remain separately editable).
 let summary=Rect::from_min_size(r.min,vec2(r.width(),row_h));
 let summary_track=Rect::from_min_max(pos2(summary.left()+label_width,summary.top()),summary.max);
 let summary_label=Rect::from_min_max(summary.min,pos2(summary_track.left(),summary.bottom()));
 let painter=ui.painter().clone();painter.rect_filled(summary,0.,t.raised);painter.hline(summary.x_range(),summary.bottom(),Stroke::new(1.,t.line));
 icons::LAYERS.paint(&painter,summary_label.left_center()+vec2(14.,0.),14.,false,t.icon);
 painter.with_clip_rect(summary_label).text(summary_label.left_center()+vec2(27.,0.),Align2::LEFT_CENTER,tr("Summary"),bold(12.),t.text);
 ui.interact(summary_label,egui::Id::unique("sheet-summary-label"),egui::Sense::hover()).on_hover_text(tr("All pose keys · click or drag a pose · events are separate"));
 row_grid(&painter.with_clip_rect(summary_track),summary_track,axis,e.time,e.fps);
 let area=Rect::from_min_max(pos2(r.left()+label_width,r.top()),r.max);let scroll_r=Rect::from_min_max(pos2(r.left(),summary.bottom()),r.max);
 // Lies under the keys: pulling on an empty place draws a box, a click there lets go of what was chosen.
 let sheet=ui.interact(area,egui::Id::unique("sheet-marquee"),egui::Sense::click_and_drag());
 if sheet.clicked(){e.clear_timeline_selection();}
 if sheet.drag_started_by(egui::PointerButton::Primary){if let Some(p)=ui.ctx().input(|i|i.pointer.press_origin()){
  e.playing=false;let base=if ui.ctx().input(|i|i.modifiers.shift||i.modifiers.command){e.selected_keys.clone()}else{Vec::new()};
  view.marquee=Some(Marquee{time:axis.time(p.x),y:p.y-scroll_r.top()+view.scroll,summary:p.y<summary.bottom(),base});
 }}
 let mut push=0.;let mut pulled=None;
 if let Some(m)=&view.marquee{if let Some(p)=ui.ctx().input(|i|i.pointer.latest_pos()){
  if !m.summary{push=(p.y-scroll_r.bottom()+6.).max(0.)+(p.y-scroll_r.top()-6.).min(0.);}
  let side=(p.x-area.right()+6.).max(0.)+(p.x-area.left()-6.).min(0.);
  if push!=0.||side!=0.&&e.timeline_zoom>1.{let dt=ui.ctx().input(|i|i.stable_dt).min(0.05);push*=dt*8.;e.timeline_offset=(e.timeline_offset+side*dt*6./(axis.right-axis.left).max(1.)*axis.span).clamp(0.,(e.duration()-axis.span).max(0.));ui.ctx().request_repaint();}
  let (x0,x1)=(axis.x(m.time).min(p.x),axis.x(m.time).max(p.x));let (from,to)=(axis.time(x0-5.),axis.time(x1+5.));
  let y=p.y-scroll_r.top()+view.scroll;let (y0,y1)=(m.y.min(y),m.y.max(y));
  let inside=|keys:&[TimedKey],out:&mut Vec<TimelineKey>|{let a=keys.partition_point(|k|k.time<from);let b=keys.partition_point(|k|k.time<=to);if a<b{out.extend(keys[a..b].iter().map(|k|k.key));}};
  let mut keys=Vec::new();
  if m.summary{inside(&cache.all,&mut keys);}
  else if let Some(a)=e.current_animation(){for (i,row) in rows.iter().enumerate(){
   let top=i as f32*24.;if top+19.<y0||top+5.>y1{continue}
   match row{
    SheetRow::Events=>{},SheetRow::Bone(g)=>inside(&cache.bones[*g].keys,&mut keys),
    SheetRow::Property(t)=>{let k=&a.tracks[*t].keys;let (a,b)=(k.partition_point(|k|k.time<from),k.partition_point(|k|k.time<=to));keys.extend((a..b).map(|key|TimelineKey{track:TimelineTrack::Bone(*t),key}));}
    SheetRow::Advanced(t)=>{let track=TimelineTrack::Advanced(*t);keys.extend((0..a.advanced_key_count(*t)).map(|key|TimelineKey{track,key}).filter(|k|a.timeline_key_time(*k).is_some_and(|t|t>=from&&t<=to)));}
   }
  }}
  let mut seen=HashSet::new();let chosen=m.base.iter().copied().chain(keys).filter(|k|seen.insert(*k)).collect::<Vec<_>>();
  pulled=Some((x0,x1,y0,y1,m.summary));let n=chosen.len();
  let over=ui.ctx().input(|i|!i.pointer.any_down());
  e.selected_keys=chosen;e.timeline_primary(e.selected_keys.last().copied());
  if over{view.marquee=None;if n==1{e.say("",false);}else if n>0{e.say(format!("{n} {}",tr("keys chosen · drag to move · Ctrl+C copies · Delete removes")),false);}else{e.say("",false);}}
 }else{view.marquee=None;}}
 let target=e.selection.clone();summary_keys(e,ui,&painter,summary_track,axis,summary.center().y,&cache.all,Some(&counts.all),target,"global");
 if scroll_r.height()>1.{
 let mut c=child(ui,"sheet-scroll-rows",scroll_r);
 c.spacing_mut().item_spacing.y=0.;
 let mut scroll=egui::ScrollArea::vertical().id_salt("timeline-track-scroll").auto_shrink([false,false]);if std::mem::take(&mut view.reveal_top){scroll=scroll.vertical_scroll_offset(0.);}else if push!=0.{scroll=scroll.vertical_scroll_offset((view.scroll+push).max(0.));}
 let out=scroll.show_rows(&mut c,row_h,rows.len(),|ui,range|{
  ui.spacing_mut().item_spacing.y=0.;
  for row_idx in range{
   let (rr,_)=ui.allocate_exact_size(vec2(r.width(),row_h),egui::Sense::hover());let track_rect=Rect::from_min_max(pos2(rr.left()+label_width,rr.top()),rr.right_bottom());let lp=Rect::from_min_max(rr.min,pos2(rr.left()+label_width,rr.bottom()));
   let painter=ui.painter().clone();painter.rect_filled(rr,0.,if row_idx%2==0{t.panel}else{t.raised});row_grid(&painter.with_clip_rect(track_rect),track_rect,axis,e.time,e.fps);
   let track_index=match rows[row_idx]{
    SheetRow::Events=>{
     icons::EVENT.paint(&painter,lp.left_center()+vec2(14.,0.),14.,false,t.icon);painter.with_clip_rect(lp).text(lp.left_center()+vec2(27.,0.),Align2::LEFT_CENTER,tr("Events"),bold(12.),t.dim);
     let from=cache.events.partition_point(|ev|ev.0<axis.start-0.00001);let to=cache.events.partition_point(|ev|ev.0<=axis.start+axis.span+0.00001);
     let mut j=from;while j<to{
      let begin=j;let (time,i)=cache.events[j];let dt=axis.span/(axis.right-axis.left).max(1.)*12.;let next=j+cache.events[j..to].partition_point(|v|v.0<time+dt).max(1);let crowded=next>j+1;j=next;
      let name=e.current_animation().and_then(|a|a.events.get(i)).map(|ev|ev.name.clone()).unwrap_or_default();
      let pos=pos2(axis.x(time),rr.center().y);let q=Rect::from_center_size(pos,vec2(12.,20.)).intersect(track_rect);let color=if matches!(e.selection,Selection::Event(k)if e.current_animation().and_then(|a|a.events.get(k)).is_some_and(|ev|ev.time>=time&&ev.time<=cache.events[next-1].0)){t.text}else{key_color(3)};
      painter.with_clip_rect(track_rect).rect_filled(Rect::from_center_size(pos,vec2(5.,14.)),2.,color);
      if crowded{painter.with_clip_rect(track_rect).rect_filled(Rect::from_center_size(pos+vec2(4.,0.),vec2(2.,10.)),1.,color);}
      let resp=ui.interact(q,egui::Id::unique(("event",i,&anim_id)),egui::Sense::click()).on_hover_text(if crowded{tr("Overlapping events · click to choose").to_owned()}else{name});
      if crowded{
       cluster_menu(&resp,tr("Choose event"),next-begin,|ui,row|{
        let(time,index)=cache.events[begin+row];
        if let Some(ev)=e.current_animation().and_then(|a|a.events.get(index)){
         let label=format!("#{} · {} · {}",row+1,ev.name,ev.value);
         let detail=format!("{} · {:.8} s · {} · {}",tr("Event"),time,ev.name,ev.value);
         if menu_row(ui,&label,"",Some(icons::EVENT)).on_hover_text(detail).clicked(){e.selection=Selection::Event(index);e.clear_timeline_selection();e.playing=false;e.set_time(time);ui.close();}
        }
       });
      }else if resp.clicked(){e.selection=Selection::Event(i);e.clear_timeline_selection();e.playing=false;e.set_time(time);}
     }continue
    }
    SheetRow::Bone(i)=>{
     let g=&cache.bones[i];let forced_open=!query.is_empty()&&!matches(&g.name,&g.id);let expanded=view.expanded.contains(&g.id)||forced_open;let is_pin=view.pinned.contains(&g.id);let active=selected.as_ref()==Some(&g.id);
     if active{painter.rect_filled(lp,0.,t.hover);}
     let arrow=Rect::from_center_size(lp.left_center()+vec2(12.,0.),vec2(22.,row_h));
     let pin=Rect::from_center_size(lp.right_center()-vec2(13.,0.),vec2(24.,row_h));
     let body=Rect::from_min_max(pos2(arrow.right(),lp.top()),pos2(pin.left(),lp.bottom()));
     (if expanded{icons::DOWN}else{icons::RIGHT}).paint(&painter,arrow.center(),13.,false,t.icon);
     icons::BONE.paint(&painter,lp.left_center()+vec2(29.,0.),13.,false,t.icon);
     painter.with_clip_rect(body).text(lp.left_center()+vec2(40.,0.),Align2::LEFT_CENTER,&g.name,bold(12.),if active{t.text}else{t.icon});
     let arrow_resp=ui.interact(arrow,egui::Id::unique(("bone-expand",&g.id)),if forced_open{egui::Sense::hover()}else{egui::Sense::click()}).on_hover_text(if forced_open{tr("Channels matching search")}else if expanded{tr("Collapse channels")}else{tr("Expand channels")});
     if arrow_resp.clicked(){if expanded{view.expanded.remove(&g.id);}else{view.expanded.insert(g.id.clone());}}
     let arrow_motion=super::motion::hover(&arrow_resp,reduced_motion(ui.ctx()));
     if arrow_motion.hover>0.{painter.rect_stroke(arrow.shrink(3.),4.,Stroke::new(1.,t.dim.gamma_multiply(arrow_motion.hover)),egui::StrokeKind::Inside);}
     let pin_resp=ui.interact(pin,egui::Id::unique(("bone-pin",&g.id)),egui::Sense::click()).on_hover_text(if is_pin{tr("Unpin bone")}else{tr("Pin bone")});
     icons::STAR.paint(&painter,pin.center(),13.,is_pin,if is_pin{key_color(3)}else if pin_resp.hovered(){t.icon}else{t.dim});
     if pin_resp.clicked(){if is_pin{view.pinned.remove(&g.id);}else{view.pinned.insert(g.id.clone());}}
     let resp=ui.interact(body,egui::Id::unique(("bone-summary",&g.id)),egui::Sense::click()).on_hover_text(&g.name);
     if resp.double_clicked()&&!forced_open{if expanded{view.expanded.remove(&g.id);}else{view.expanded.insert(g.id.clone());}}
     else if resp.clicked(){e.set_selection(Selection::Bone(g.id.clone()));}
     summary_keys(e,ui,&painter,track_rect,axis,rr.center().y,&g.keys,counts.bones.get(&g.id),Selection::Bone(g.id.clone()),&format!("bone:{}",g.id));continue
    }
    SheetRow::Advanced(tr)=>{advanced_row(e,ui,rr,lp,track_rect,axis,tr,&anim_id,&selected_keys,&counts);continue}
    SheetRow::Property(i)=>i,
   };
   let i=track_index;
   let Some((bone,property,keys))=e.current_animation().and_then(|a|a.tracks.get(i)).map(|tr|{
    let from=tr.keys.partition_point(|k|k.time<axis.start-0.00001);let to=(tr.keys.partition_point(|k|k.time<=axis.start+axis.span+0.00001)+1).min(tr.keys.len());let mut keys=Vec::new();if from>0{keys.push((from-1,tr.keys[from-1].clone(),from));}let mut k=from;let dt=axis.span/(axis.right-axis.left).max(1.)*12.;while k<to{let v=&tr.keys[k];let next=k+tr.keys[k..to].partition_point(|q|q.time<v.time+dt).max(1);keys.push((k,v.clone(),next));k=next;}(tr.bone.clone(),tr.property,keys)
   })else{continue};
   let name=e.project.scene.bone(&bone).map(|b|b.name.as_str()).unwrap_or(&bone);let text=property_title(property);let tooltip=format!("{name} · {text}");let selected=e.key.is_some_and(|k|k.track==i);
   if selected{painter.rect_filled(lp,0.,t.hover);}
   let ic=match property{Property::X|Property::Y=>icons::TRANSLATE,Property::Rotation=>icons::ROTATE,_=>icons::SCALE};
   ic.paint(&painter,lp.left_center()+vec2(29.,0.),14.,selected,if selected{t.text}else{t.icon});
   let actual=e.rig.by_id.get(&bone).map(|&bi|e.pose.local[bi].get(property)).unwrap_or(0.);
   let value=if property==Property::Rotation{format!("{:.1}°",actual.to_degrees())}else{format!("{actual:.2}")};
   let value_galley=painter.layout_no_wrap(value,font(11.),t.dim);
   let value_width=if lp.width()>=145.{(lp.width()*0.36).min(84.)}else{0.};
   let value_rect=Rect::from_min_max(pos2(lp.right()-7.-value_width,lp.top()),pos2(lp.right()-7.,lp.bottom()));
   let name_rect=Rect::from_min_max(pos2(lp.left()+40.,lp.top()),pos2((value_rect.left()-6.).max(lp.left()+40.),lp.bottom()));
   painter.with_clip_rect(name_rect).text(lp.left_center()+vec2(41.,0.),Align2::LEFT_CENTER,text,font(12.),if selected{t.text}else{t.dim});
   if value_width>0.{painter.with_clip_rect(value_rect).galley(pos2(value_rect.right()-value_galley.size().x,value_rect.center().y-value_galley.size().y/2.),value_galley,t.dim);}
   if ui.interact(lp,egui::Id::unique(("track",i,&anim_id)),egui::Sense::click()).on_hover_text(&tooltip).clicked(){
    if e.current_animation().and_then(|a|a.tracks.get(i)).is_some_and(|t|!t.keys.is_empty()){e.timeline_select(TimelineKey{track:TimelineTrack::Bone(i),key:0},Selection::Bone(bone.clone()),false);}
   }
   let color=property_color(property);
   for pair in keys.windows(2){if pair[0].2==pair[0].0+1{connector(&painter.with_clip_rect(track_rect),axis,rr.center().y,pair[0].1.time,pair[1].1.time,pair[0].1.interpolation,color);}}
   for(k,key,end)in keys{let crowded=end>k+1;if key.time<axis.start-0.00001||key.time>axis.start+axis.span+0.00001{continue}
    let at=pos2(axis.x(key.time),rr.center().y);let kref=TimelineKey{track:TimelineTrack::Bone(i),key:k};
    let resp=ui.interact(Rect::from_center_size(at,vec2(12.,20.)).intersect(track_rect),egui::Id::unique(("key",i,k,&anim_id)),egui::Sense::click_and_drag()).on_hover_text(if crowded{tr("Overlapping keys · click to choose").to_owned()}else{format!("{} · F {} · {:.3} s · {:.3}  |  {}",tooltip,(key.time*e.fps as f32).round()as u32,key.time,key.value,tr("Shift-click to select multiple"))});
    if crowded{
     let anchor=selected_in_range(&counts,TimelineTrack::Bone(i),k,end);
     painter.with_clip_rect(track_rect).rect_filled(Rect::from_center_size(at,vec2(3.,10.)),1.,if anchor.is_some(){t.text}else{color});
     cluster_menu(&resp,tr("Choose key"),end-k,|ui,row|{
      let index=k+row;let kr=TimelineKey{track:TimelineTrack::Bone(i),key:index};
      if let Some(time)=e.current_animation().and_then(|a|a.timeline_key_time(kr)){let label=key_menu_label(e.fps,time,row);
       if menu_row(ui,&label,"",Some(icons::KEYFRAME)).clicked(){e.timeline_select(kr,Selection::Bone(bone.clone()),ui.ctx().input(|i|i.modifiers.shift));ui.close();}
      }
     });
     if let Some(anchor)=anchor{if resp.drag_started()&&e.mode==Mode::Animate{let x=ui.ctx().input(|i|i.pointer.press_origin()).map_or(at.x,|p|p.x);e.timeline_begin_drag(anchor,Selection::Bone(bone.clone()),x);}}
     continue
    }
    key_diamond(&painter.with_clip_rect(track_rect),at,selected_keys.contains(&kref)||e.key.is_some_and(|s|s.track==i&&s.key==k),key.interpolation,color);
    if resp.clicked(){e.timeline_select(kref,Selection::Bone(bone.clone()),ui.ctx().input(|i|i.modifiers.shift));}
    if resp.drag_started()&&e.mode==Mode::Animate{let x=ui.ctx().input(|i|i.pointer.press_origin()).map(|p|p.x).unwrap_or(at.x);e.timeline_begin_drag(kref,Selection::Bone(bone.clone()),x);}
   }
  }
 });
 view.scroll=out.state.clamped_offset().y;
 }
 if let Some((x0,x1,y0,y1,in_summary))=pulled{
  let (y0,y1,clip)=if in_summary{(summary.top()+2.,summary.bottom()-2.,summary_track)}else{(scroll_r.top()+y0-view.scroll,scroll_r.top()+y1-view.scroll,Rect::from_min_max(pos2(area.left(),scroll_r.top()),scroll_r.max))};
  let b=Rect::from_min_max(pos2(x0,y0),pos2(x1,y1));let p=ui.painter().with_clip_rect(clip);p.rect_filled(b,3.,t.text.gamma_multiply(0.09));p.rect_stroke(b,3.,Stroke::new(1.,t.text.gamma_multiply(0.7)),egui::StrokeKind::Inside);
 }
 let menu=ui.ctx().input(|i|i.pointer.secondary_clicked()&&i.pointer.interact_pos().is_some_and(|p|area.contains(p)));
 egui::Popup::menu(&sheet).id(egui::Id::unique("sheet-menu")).open_memory(menu.then_some(egui::SetOpenCommand::Bool(true))).at_pointer_fixed().gap(4.).width(282.)
  .frame(egui::Frame::new().fill(t.panel).corner_radius(12).stroke(Stroke::new(1.,t.line)).inner_margin(6).shadow(shadow())).show(|ui|{ui.set_width(282.);ui.spacing_mut().item_spacing.y=1.;keys_menu(e,ui)});
 let mut moved=false;
 if let Some(TimelineDrag::Batch{keys,start_x,anchor,min,max,applied})=e.timeline_drag.clone(){
  if let Some(pointer)=ui.ctx().input(|i|i.pointer.interact_pos()){
   let desired=(e.snap_time(anchor+(pointer.x-start_x)/(axis.right-axis.left).max(1.)*axis.span)-anchor).clamp(-min,e.duration()-max);
   let delta=desired-applied;
   if delta.abs()>0.00001{if let Some(a)=e.project.scene.animation_mut(&anim_id){match a.move_keys(&keys,delta){Ok(next)=>{
    e.selected_keys=next.clone();e.timeline_primary(e.selected_keys.last().copied());e.timeline_drag=Some(TimelineDrag::Batch{keys:next,start_x,anchor,min,max,applied:desired});e.set_time(anchor+desired);moved=true;if e.bad{e.say("",false);}
   },Err(_)=>e.say(tr("Selected keys would collide with another key."),true)}}}
  }
 }
 if !moved{view.cache=Some(cache);}
}
/// Copy, paste and turning a pose around. The same rows stand behind the button and the right click.
/// A speed with a small drawing of it: time to the right, the way covered upwards.
fn speed_row(ui:&mut Ui,v:ply::clips::Speed)->egui::Response{
 let t=theme();let name=tr(super::editor::speed_name(v));let (r,resp)=ui.allocate_exact_size(vec2(ui.available_width(),27.),egui::Sense::click());
 if resp.hovered()||resp.has_focus(){ui.painter().rect_filled(r,7.,t.hover);}
 let mut k=Key::new(0.,0.);v.set(&mut k);let b=Rect::from_center_size(r.left_center()+vec2(17.,0.),vec2(17.,12.));
 let pts:Vec<_>=if v==ply::clips::Speed::Hold{vec![b.left_bottom(),b.right_bottom(),b.right_top()]}else{(0..=14).map(|i|{let x=i as f32/14.;let y=if k.interpolation==Interpolation::Bezier{bezier(k.curve,x)}else{x};pos2(b.left()+b.width()*x,b.bottom()-b.height()*y)}).collect()};
 let on=resp.enabled();ui.painter().add(egui::Shape::line(pts,Stroke::new(1.8,if on{t.time()}else{t.dim})));
 ui.painter().text(pos2(r.left()+33.,r.center().y),Align2::LEFT_CENTER,name,font(13.),if on{t.text}else{t.dim});
 resp.widget_info(||egui::WidgetInfo::labeled(egui::Role::Button,on,name));resp
}
fn keys_menu(e:&mut Editor,ui:&mut Ui){
 use ply::clips::Flip;
 let can=e.mode==Mode::Animate&&e.anim.is_some();let some=!e.selected_keys.is_empty();let n=e.copied();
 ui.add_enabled_ui(can,|ui|{
  if menu_row(ui,if some{tr("Copy chosen keys")}else{tr("Copy pose at playhead")},"Ctrl C",Some(icons::KEY_COPY)).clicked(){ui.close();e.copy_keys(ui.ctx());}
  ui.add_enabled_ui(n,|ui|{
   if menu_row(ui,tr("Paste at playhead"),"Ctrl V",Some(icons::PASTE)).clicked(){ui.close();e.paste_keys(Flip::No);}
   if menu_row(ui,tr("Paste, left and right swapped"),"Ctrl Shift V",Some(icons::FLIP)).on_hover_text(tr("For a figure seen from the side: the left leg does what the right one did")).clicked(){ui.close();e.paste_keys(Flip::Swap);}
   if menu_row(ui,tr("Paste, mirrored"),"",Some(icons::FLIP)).on_hover_text(tr("For a figure that faces you: the whole pose as in a mirror")).clicked(){ui.close();e.paste_keys(Flip::Mirror);}
  });
  rule(ui);
  if menu_row(ui,tr("Swap left and right in this pose"),"",Some(icons::FLIP)).clicked(){ui.close();e.turn_pose(Flip::Swap);}
  if menu_row(ui,tr("Mirror this pose"),"",Some(icons::FLIP)).clicked(){ui.close();e.turn_pose(Flip::Mirror);}
  rule(ui);
  note(ui,if some{tr("From the chosen keys to the next")}else{tr("From the keys at the playhead to the next")});
  for v in ply::clips::Speed::ALL{if speed_row(ui,v).clicked(){ui.close();e.speed_keys(v);}}
  rule(ui);
  if menu_row(ui,tr("Choose all keys"),"Ctrl A",Some(icons::MARQUEE)).clicked(){ui.close();e.choose_all_keys();}
  ui.add_enabled_ui(some,|ui|if menu_row(ui,tr("Delete chosen keys"),"Del",Some(icons::TRASH)).clicked(){ui.close();e.delete();});
 });
}
fn advanced_row(e:&mut Editor,ui:&mut Ui,rr:Rect,lp:Rect,track_rect:Rect,axis:&Axis,track:AdvancedTrackRef,aid:&Id,selected_keys:&HashSet<TimelineKey>,counts:&SelectionCounts){
 let Some(a)=e.current_animation()else{return};let slot=a.advanced_slot(track).map(str::to_owned);let attachment=a.advanced_attachment(track).map(str::to_owned);
 let label=if let Some(id)=&slot{format!("{} · {}",e.project.scene.slot(id).map(|s|s.name.as_str()).unwrap_or(id),tr_name(track.property))}else if let Some(id)=&attachment{format!("{} · {}",e.project.scene.attachment(id).map(|a|a.name.as_str()).unwrap_or(id),tr_name(track.property))}else{tr_name(track.property).to_owned()};
 let n=a.advanced_key_count(track);let lower=|time:f32|{let mut lo=0usize;let mut hi=n;while lo<hi{let mid=(lo+hi)/2;if a.advanced_key_time(AdvancedKeyRef{track,key:mid}).unwrap_or(f32::INFINITY)<time{lo=mid+1}else{hi=mid}}lo};
 let start=lower(axis.start-0.00001);let end=(lower(axis.start+axis.span+0.00001)+1).min(n);
 let mut keys=Vec::new();let mut i=start.saturating_sub(1);let dt=axis.span/(axis.right-axis.left).max(1.)*12.;
 while i<end{let k=AdvancedKeyRef{track,key:i};let Some(time)=a.advanced_key_time(k)else{break};let next=if i<start{start}else{lower(time+dt).max(i+1).min(end)};let interp=match track.property{AdvancedProperty::Color=>a.color_tracks[track.track].keys[i].interpolation,AdvancedProperty::Deform=>a.deform_tracks[track.track].keys[i].interpolation,_=>Interpolation::Step};keys.push((k,time,interp,next));i=next;}
 let t=theme();let p=ui.painter().clone();let selected=e.advanced_key.is_some_and(|k|k.track==track);
 if selected{p.rect_filled(lp,0.,t.hover);}
 let ico=match track.property{AdvancedProperty::Visibility=>icons::EYE,AdvancedProperty::Color=>icons::PALETTE,AdvancedProperty::Attachment=>icons::IMAGE,AdvancedProperty::DrawOrder=>icons::LAYERS,AdvancedProperty::Deform=>icons::MESH};ico.paint(&p,lp.left_center()+vec2(14.,0.),14.,selected,t.icon);
 let value=match (track.property,slot.as_deref()){
  (AdvancedProperty::Visibility,Some(id))=>e.slot_state(id).map(|s|if s.visible{tr("Visible")}else{tr("Hidden")}).unwrap_or("—").to_owned(),
  (AdvancedProperty::Color,Some(id))=>e.slot_state(id).map(|s|format!("{:.0}%",s.color[3]*100.)).unwrap_or_default(),
  (AdvancedProperty::Attachment,Some(id))=>e.slot_attachment(id).and_then(|a|e.project.scene.attachment(&a).map(|a|a.name.clone())).unwrap_or_else(||"—".into()),
  _=>String::new(),
 };
 let value_galley=p.layout_no_wrap(value.chars().take(40).collect::<String>(),font(11.),t.dim);
 let value_width=if lp.width()>=145.{(lp.width()*0.36).min(84.)}else{0.};
 let value_rect=Rect::from_min_max(pos2(lp.right()-7.-value_width,lp.top()),pos2(lp.right()-7.,lp.bottom()));
 let name_rect=Rect::from_min_max(pos2(lp.left()+25.,lp.top()),pos2((value_rect.left()-6.).max(lp.left()+25.),lp.bottom()));
 p.with_clip_rect(name_rect).text(lp.left_center()+vec2(26.,0.),Align2::LEFT_CENTER,&label,font(12.),if selected{t.text}else{t.dim});
 if value_width>0.{p.with_clip_rect(value_rect).galley(pos2(value_rect.right()-value_galley.size().x,value_rect.center().y-value_galley.size().y/2.),value_galley,t.dim);}
 let target=if let Some(id)=&slot{Selection::Slot(id.clone())}else if let Some(id)=&attachment{Selection::Attachment(id.clone())}else{Selection::None};
 if ui.interact(lp,egui::Id::unique(("advanced-track",track,aid)),egui::Sense::click()).on_hover_text(&label).clicked(){if n>0{e.timeline_select(TimelineKey{track:TimelineTrack::Advanced(track),key:0},target.clone(),false);}}
 let color=key_color(3);
 for pair in keys.windows(2){if pair[0].3==pair[0].0.key+1{connector(&p.with_clip_rect(track_rect),axis,rr.center().y,pair[0].1,pair[1].1,pair[0].2,color);}}
 for(k,time,interp,end)in keys{let crowded=end>k.key+1;if time<axis.start-0.00001||time>axis.start+axis.span+0.00001{continue}
  let at=pos2(axis.x(time),rr.center().y);let kr=TimelineKey{track:TimelineTrack::Advanced(track),key:k.key};
  let resp=ui.interact(Rect::from_center_size(at,vec2(12.,20.)).intersect(track_rect),egui::Id::unique(("advanced-key",k,aid)),egui::Sense::click_and_drag()).on_hover_text(if crowded{tr("Overlapping keys · click to choose").to_owned()}else{format!("{} · {:.3} s  |  {}",label,time,tr("Shift-click to select multiple"))});
  if crowded{
   let anchor=selected_in_range(counts,TimelineTrack::Advanced(track),k.key,end);
   p.with_clip_rect(track_rect).rect_filled(Rect::from_center_size(at,vec2(3.,10.)),1.,if anchor.is_some(){t.text}else{color});
   cluster_menu(&resp,tr("Choose key"),end-k.key,|ui,row|{
    let kr=TimelineKey{track:TimelineTrack::Advanced(track),key:k.key+row};
    if let Some(time)=e.current_animation().and_then(|a|a.timeline_key_time(kr)){
     if menu_row(ui,&key_menu_label(e.fps,time,row),"",Some(icons::KEYFRAME)).clicked(){e.timeline_select(kr,target.clone(),ui.ctx().input(|i|i.modifiers.shift));ui.close();}
    }
   });
   if let Some(anchor)=anchor{if resp.drag_started()&&e.mode==Mode::Animate{let x=ui.ctx().input(|i|i.pointer.press_origin()).map_or(at.x,|p|p.x);e.timeline_begin_drag(anchor,target.clone(),x);}}
   continue
  }
  key_diamond(&p.with_clip_rect(track_rect),at,selected_keys.contains(&kr)||e.advanced_key==Some(k),interp,color);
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
 let rest=e.project.scene.bone(&track.bone).map_or(0.,|b|b.rest.get(track.property));let samples=(0..=192).map(|n|{let time=axis.start+axis.span*n as f32/192.;(time,track.sample_compat(time,e.project.scene.imported_rig.is_some()).unwrap_or(rest))}).collect::<Vec<_>>();
 let bone=track.bone.clone();let property=track.property;let title=format!("{} · {}",e.project.scene.bone(&bone).map(|b|b.name.as_str()).unwrap_or(&bone),property_title(property));
 let p=ui.painter().with_clip_rect(r);p.rect_filled(r,0.,t.table);p.text(r.left_top()+vec2(7.,8.),Align2::LEFT_TOP,&title,bold(12.),t.text);
 let g=Rect::from_min_max(pos2(r.left()+labels,r.top()+10.),pos2(r.right()-1.,r.bottom()-10.));
 let mut lo=samples.iter().map(|k|k.1).chain(keys.iter().map(|(_,k)|k.value)).fold(f32::INFINITY,f32::min);let mut hi=samples.iter().map(|k|k.1).chain(keys.iter().map(|(_,k)|k.value)).fold(f32::NEG_INFINITY,f32::max);
 if let Some((a,b))=&pair{if a.interpolation==Interpolation::Bezier{for c in [0usize,2]{let v=a.value+(b.value-a.value)*a.curve[c+1];lo=lo.min(v);hi=hi.max(v);}}}
 let pad=((hi-lo)*0.15).max(if property==Property::Rotation{0.05}else{0.1});lo-=pad;hi+=pad;
 let y=|value:f32|g.bottom()-(value-lo)/(hi-lo)*g.height();let val=|y:f32|lo+(g.bottom()-y)/g.height().max(1.)*(hi-lo);
 row_grid(&p,g,axis,e.time,e.fps);for k in 0..=4{let t0=k as f32/4.;let value=lo+(hi-lo)*t0;let yy=y(value);p.line_segment([pos2(g.left(),yy),pos2(g.right(),yy)],Stroke::new(0.7,t.line));p.text(pos2(g.left()-5.,yy),Align2::RIGHT_CENTER,format!("{:.2}",if property==Property::Rotation{value.to_degrees()}else{value}),font(11.),t.dim);}
 let line=samples.into_iter().map(|(time,value)|pos2(axis.x(time),y(value))).collect::<Vec<_>>();
 p.add(egui::Shape::line(line,Stroke::new(1.6,property_color(property))));
 for(k,key)in &keys{let k=*k;
  let at=pos2(axis.x(key.time),y(key.value));key_diamond(&p,at,selected==Some(k),key.interpolation,property_color(property));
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
     let imported=e.project.scene.imported_rig.is_some();let x=((axis.time(pointer.x)-a.time)/(b.time-a.time)).clamp(if imported{-0.02}else{0.},if imported{1.02}else{1.});let yy=((val(pointer.y)-a.value)/(b.value-a.value)).clamp(if imported{-10000.}else{0.},if imported{10000.}else{1.});
     if let Some(animation)=e.project.scene.animation_mut(&aid){let curve=&mut animation.tracks[i].keys[k].curve;curve[c]=x;curve[c+1]=yy;e.pose_dirty=true;}
    }}
   }
  }
 }}
}
fn timeline_zoom(e:&mut Editor,scale:f32,anchor:f32,fraction:f32){
 let d=e.duration();e.timeline_zoom=(e.timeline_zoom*scale).clamp(1.,(d/0.01).clamp(64.,16384.));let span=d/e.timeline_zoom;
 e.timeline_offset=(anchor-fraction.clamp(0.,1.)*span).clamp(0.,(d-span).max(0.));
}
pub fn show(e:&mut Editor,ui:&mut Ui,r:Rect,ctx:&Context){
 let t=theme();let h=34.;let head=Rect::from_min_max(r.min,pos2(r.right(),r.top()+h));{let mut c=child(ui,"timeline-header",head);header(e,&mut c,ctx,r);}
 if e.timeline_collapsed{return}
 let mut view=std::mem::take(&mut e.timeline_view);
 let max_width=(r.width()*0.45).clamp(112.,600.);let label_width=view.width.clamp(112.,max_width);
 let body=Rect::from_min_max(pos2(r.left(),head.bottom()+3.),pos2(r.right(),r.bottom()-29.));
 let ruler_r=Rect::from_min_max(pos2(r.left()+label_width,body.top()),pos2(body.right(),body.top()+23.));
 let tracks=Rect::from_min_max(pos2(body.left(),ruler_r.bottom()),body.right_bottom());
 if body.height()<30.{e.timeline_view=view;return}
 let dur=e.duration();let scroll=ctx.input(|i|i.smooth_scroll_delta);let mods=ctx.input(|i|i.modifiers);
 if ctx.input(|i|i.pointer.hover_pos().is_some_and(|p|body.contains(p))){
  if mods.ctrl&&scroll.y.abs()>0.1{let x=ctx.input(|i|i.pointer.hover_pos()).map_or(ruler_r.center().x,|p|p.x);let fraction=((x-ruler_r.left()-12.)/(ruler_r.width()-26.).max(1.)).clamp(0.,1.);let anchor=e.timeline_offset+dur/e.timeline_zoom*fraction;timeline_zoom(e,(scroll.y*0.002).exp(),anchor,fraction);ctx.input_mut(|i|i.smooth_scroll_delta.y=0.);}
  else if mods.shift&&scroll.y.abs()>0.1{e.timeline_offset=(e.timeline_offset-scroll.y/500.*dur/e.timeline_zoom).clamp(0.,(dur-dur/e.timeline_zoom).max(0.));ctx.input_mut(|i|i.smooth_scroll_delta.y=0.);}
 }
 let span=(dur/e.timeline_zoom).max(0.01);e.timeline_offset=e.timeline_offset.clamp(0.,(dur-span).max(0.));let axis=Axis{left:ruler_r.left()+12.,right:ruler_r.right()-14.,start:e.timeline_offset,span};
 ui.painter().rect_filled(Rect::from_min_max(body.min,pos2(ruler_r.left(),ruler_r.bottom())),0.,t.raised);
 let label_r=Rect::from_min_max(body.min,pos2(ruler_r.left()-3.,ruler_r.bottom()));
 let mode_r=Rect::from_min_max(label_r.min,pos2(label_r.right()-28.,label_r.bottom()));
 ui.painter().with_clip_rect(mode_r).text(mode_r.left_center()+vec2(7.,0.),Align2::LEFT_CENTER,if e.graph{tr("Curve graph")}else{tr("Dope sheet")},bold(12.),t.text);
 let filter_r=Rect::from_center_size(label_r.right_center()-vec2(13.,0.),vec2(25.,23.));
 let mut c=child(ui,"sheet-tools",filter_r);let filter=icon(&mut c,icons::SEARCH,!view.query.is_empty()||view.pinned_only||e.only_selected,22.,tr("Timeline filters and loop range"),"");
 popup(&filter,238.,|ui|{
  ui.label(egui::RichText::new(tr("Channels")).font(bold(12.)));
  ui.add(egui::TextEdit::singleline(&mut view.query).hint_text(tr("Find a bone or channel")).desired_width(220.));
  ui.checkbox(&mut e.only_selected,tr("Selected bone tracks"));ui.checkbox(&mut view.pinned_only,tr("Pinned bones only"));
  if menu_row(ui,tr("Clear channel filters"),"",Some(icons::X)).clicked(){view.query.clear();view.pinned_only=false;e.only_selected=false;}
  if menu_row(ui,tr("Collapse all channels"),"",Some(icons::LAYERS)).clicked(){view.expanded.clear();}
  if menu_row(ui,tr("Expand all channels"),"",Some(icons::DOWN)).clicked(){if let Some(a)=e.current_animation(){view.expanded.extend(a.tracks.iter().map(|t|t.bone.clone()));}}
  rule(ui);ui.label(egui::RichText::new(tr("Preview loop")).font(bold(12.)));
  if let Some(id)=e.anim.clone(){let d=e.duration();
   if menu_row(ui,tr("Set start at playhead"),"",Some(icons::START)).clicked(){view.range_set(&id,d,e.time,true,e.fps);}
   if menu_row(ui,tr("Set end at playhead"),"",Some(icons::END)).clicked(){view.range_set(&id,d,e.time,false,e.fps);}
   if let Some((a,b))=view.playback_range(&id,d){ui.label(format!("F {} – {}",(a*e.fps as f32).round()as u32,(b*e.fps as f32).round()as u32));}
   if menu_row(ui,tr("Clear preview loop"),"",Some(icons::X)).clicked(){view.range=None;}
   note(ui,tr("Used only when Loop is enabled. Does not change the clip."));
  }
 });
 ruler(e,ui,ruler_r,&axis,&mut view);stretch_bar(e,ui,ruler_r,&axis);
 {let mut c=child(ui,"tl-tracks",tracks);if e.graph{graph(e,&mut c,tracks,&axis,label_width)}else{dope(e,&mut c,tracks,&axis,label_width,&mut view)}}
 let split=Rect::from_center_size(pos2(body.left()+label_width,body.center().y),vec2(7.,body.height()));
 let resp=ui.interact(split,egui::Id::unique("timeline-channel-width"),egui::Sense::click_and_drag()).on_hover_text(tr("Drag to resize channels · double-click to reset"));
 if resp.hovered()||resp.dragged(){ctx.set_cursor_icon(egui::CursorIcon::ResizeHorizontal);}
 let grab=egui::Id::unique("timeline-channel-width-grab");
 if resp.drag_started(){let x=ctx.input(|i|i.pointer.press_origin()).map_or(split.center().x,|p|p.x);ctx.data_mut(|d|d.insert_temp(grab,(x,label_width)));}
 if resp.dragged(){if let (Some(pos),Some((x,width)))=(resp.interact_pointer_pos(),ctx.data(|d|d.get_temp::<(f32,f32)>(grab))){view.width=(width+pos.x-x).clamp(112.,max_width);}}
 if resp.drag_stopped(){ctx.data_mut(|d|d.remove::<(f32,f32)>(grab));}
 if resp.double_clicked(){view.width=197.;}
 ui.painter().vline(split.center().x,body.y_range(),Stroke::new(if resp.hovered(){1.5}else{1.},if resp.hovered(){t.icon}else{t.line}));
 e.timeline_view=view;
 if ctx.input(|i|i.pointer.any_released())&&e.timeline_drag.take().is_some(){e.finish_gesture();}
 let footer=Rect::from_min_max(pos2(r.left(),r.bottom()-26.),r.max);
 ui.painter().rect_filled(footer,0.,t.panel);ui.painter().hline(footer.x_range(),footer.top(),Stroke::new(1.,t.line));
 let text=if e.status.is_empty(){if e.mode==Mode::Setup{tr("Setup · rest pose")}else{tr("Drag a part to turn it · hold Shift to move it")}}else{&e.status};
 let controls=Rect::from_min_max(pos2(footer.right()-125.,footer.top()+2.),footer.right_bottom());
 let range=Rect::from_min_max(pos2((footer.left()+footer.width()*0.43).min(controls.left()-70.),footer.top()+6.),pos2(controls.left()-9.,footer.bottom()-5.));
 let status=Rect::from_min_max(footer.min,pos2(range.left()-8.,footer.bottom()));
 ui.painter().with_clip_rect(status).text(status.left_center()+vec2(4.,0.),Align2::LEFT_CENTER,text,font(11.),if e.bad{t.bad}else if e.status==tr("Project saved")||e.status.starts_with("Exported "){t.good}else{t.dim});
 ui.interact(status,egui::Id::unique("timeline-status"),egui::Sense::hover()).on_hover_text(text);
 let fraction=(1./e.timeline_zoom).clamp(0.00001,1.);let span=dur*fraction;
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

#[cfg(test)]mod dope_tests{
 use super::*;
 #[test]fn exact_time_groups_and_dense_range_work_are_bounded(){
  let key=|i:usize|TimelineKey{track:TimelineTrack::Bone(i%5),key:i/5};
  let keys=(0..500_000).map(|i|TimedKey{time:(i/5)as f32/100.,key:key(i)}).collect::<Vec<_>>();
  let axis=Axis{left:200.,right:1200.,start:10.,span:20.};
  let now=std::time::Instant::now();let clusters=visible_groups(&keys,&axis);
  assert!(clusters.len()<=85);assert!(clusters.iter().all(|(a,b,end)|*b-*a==5&&end>b));
  let exact=Axis{left:200.,right:1200.,start:10.,span:0.1};let groups=visible_groups(&keys,&exact);
  assert!(groups.len()>=10);assert!(groups.iter().all(|(a,b,end)|*b-*a==5&&end==b));
  println!("dense dope: {} indexed keys, {} wide clusters, {} exact groups, {:?} for range queries",keys.len(),clusters.len(),groups.len(),now.elapsed());
 }
 #[test]fn channel_search_matches_english_and_vietnamese_without_current_locale_dependency(){
  let label=property_label(Property::Rotation);
  assert!(channel_matches(label,"rotation"));assert!(channel_matches(label,"góc xoay"));
  assert!(channel_matches(property_label(Property::X),"position"));assert!(channel_matches(property_label(Property::X),"vị trí"));
  assert!(channel_matches(AdvancedProperty::Attachment.label(),"attachment"));assert!(channel_matches(AdvancedProperty::Attachment.label(),"ảnh gắn"));
  assert!(!channel_matches(label,"scale"));
 }
 #[test]fn preview_loop_is_transient_bounded_and_clip_scoped(){
  let mut v=TimelineView::default();v.range_set("a",2.,0.5,true,30);v.range_set("a",2.,1.5,false,30);
  assert_eq!(v.playback_range("a",2.),Some((0.5,1.5)));assert_eq!(v.playback_range("b",2.),None);
  assert_eq!(v.playback_range("a",1.),Some((0.5,1.)));assert_eq!(v.playback_range("a",0.4),None);
  v.reset_document();assert_eq!(v.playback_range("a",2.),None);
 }
}
