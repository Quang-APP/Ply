use ply::{model::*,document::Project};
use super::{editor::{Editor,Mode,Selection,Tree,Tool,Dialog,KeySelect,MeshOp},icons,i18n::tr,theme::*,widgets::*};
use egui::{Context,Rect,Stroke,Ui,pos2,vec2};
use glam::Vec2 as GVec;

pub fn show(e:&mut Editor,ui:&mut Ui,r:Rect,ctx:&Context){
 let h=r.height();let compact_mesh=e.tool==Tool::Mesh&&e.mode==Mode::Setup&&h<600.;let min_props=if compact_mesh{(h-110.).min(355.).max(90.)}else{90.};let split=if h<410.&&e.inspector_split==0.55{0.62}else{e.inspector_split};let mid=r.top()+(h*split).clamp(min_props,(h-90.).max(min_props));
 let a=Rect::from_min_max(r.min,pos2(r.right(),mid-4.));let b=Rect::from_min_max(pos2(r.left(),mid+4.),r.max);
 {let mut p=child(ui,"props",a);title(&mut p,tr("Properties"));rule(&mut p);egui::ScrollArea::vertical().id_salt(("ply-properties-scroll",e.tool==Tool::Mesh&&e.mode==Mode::Setup,e.mesh_op==MeshOp::Weights,e.mode==Mode::Animate,match &e.selection{Selection::Ik(id)=>Some(id.clone()),_=>None})).scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysVisible).auto_shrink([false,false]).show(&mut p,|ui|properties(e,ui,ctx));}
 let grip=Rect::from_min_max(pos2(r.left(),mid-3.),pos2(r.right(),mid+3.));let response=ui.interact(grip,egui::Id::unique("ply-inspector-split"),egui::Sense::drag());ui.painter().hline(grip.x_range(),grip.center().y,Stroke::new(if response.hovered(){2.}else{1.},theme().line));if response.dragged(){e.inspector_split=(split+response.drag_delta().y/h.max(1.)).clamp(0.25,0.75)}if response.double_clicked(){e.inspector_split=0.55}if response.hovered(){ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeVertical);}response.on_hover_text(tr("Drag to resize panels"));
 {let mut p=child(ui,"hierarchy",b);hierarchy(e,&mut p,ctx);}
}
fn number(ui:&mut Ui,label:&str,value:&mut f32,min:f32,max:f32,speed:f32)->egui::Response{
 ui.horizontal(|ui|{ui.add_sized([92.,24.],egui::Label::new(egui::RichText::new(label).color(theme().dim).font(font(12.))).wrap());ui.add_sized([ui.available_width().max(42.),25.],egui::DragValue::new(value).range(min..=max).speed(speed).max_decimals(3))}).inner
}
fn text_field(ui:&mut Ui,label:&str,value:&mut String)->egui::Response{
 ui.label(egui::RichText::new(label).font(font(12.)).color(theme().dim));ui.add(egui::TextEdit::singleline(value).desired_width(ui.available_width()))
}
fn edit_result(e:&mut Editor,response:&egui::Response,structure:bool,op:impl FnOnce(&mut Project)->Result<()>){
 if response.changed(){if response.dragged()||response.drag_started(){e.begin_gesture();match op(&mut e.project){Ok(())=>{e.pose_dirty=true;if structure{e.draw=DrawList::new(&e.project.scene,&e.rig,e.skin.as_deref());}},Err(x)=>e.say(x,true)}}else{e.edit(structure,op);}}
}
fn compact_transform(ui:&mut Ui,t:Transform)->Vec<(Property,f32,egui::Response)>{
 let mut out=vec![];ui.horizontal(|ui|{
  glyph(ui,icons::TRANSLATE,tr("Position"));let w=((ui.available_width()-6.)/2.).max(40.);let mut x=t.x;let mut y=t.y;
  let r=ui.add_sized([w,25.],egui::DragValue::new(&mut x).prefix("X ").range(-100000.0..=100000.0).speed(0.5).max_decimals(2));out.push((Property::X,x,r));
  let r=ui.add_sized([w,25.],egui::DragValue::new(&mut y).prefix("Y ").range(-100000.0..=100000.0).speed(0.5).max_decimals(2));out.push((Property::Y,y,r));
 });
 ui.horizontal(|ui|{glyph(ui,icons::ROTATE,tr("Rotation (°)"));let mut v=t.rotation.to_degrees();let r=ui.add_sized([ui.available_width(),25.],egui::DragValue::new(&mut v).suffix("°").range(-36000.0..=36000.0).speed(0.5).max_decimals(2));out.push((Property::Rotation,v.to_radians(),r));});
 ui.horizontal(|ui|{glyph(ui,icons::SCALE,tr("Scale"));let w=((ui.available_width()-6.)/2.).max(40.);let mut x=t.scale_x;let mut y=t.scale_y;
  let r=ui.add_sized([w,25.],egui::DragValue::new(&mut x).prefix("X ").range(-100.0..=100.0).speed(0.01).max_decimals(3));out.push((Property::ScaleX,x,r));
  let r=ui.add_sized([w,25.],egui::DragValue::new(&mut y).prefix("Y ").range(-100.0..=100.0).speed(0.01).max_decimals(3));out.push((Property::ScaleY,y,r));});
 out
}
fn bone(e:&mut Editor,ui:&mut Ui,id:Id){
 let Some(b)=e.project.scene.bone(&id).cloned()else{return};
 ui.horizontal(|ui|{glyph(ui,icons::BONE,tr("Bone"));title(ui,&b.name);ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui|{
  if e.mode==Mode::Animate{if icon(ui,icons::KEY_ADD,false,25.,tr("Key pose"),"K").clicked(){e.key_pose();}}
  else if icon(ui,icons::TRASH,false,25.,tr("Delete bone"),"Delete").clicked(){e.delete();}
 });});
 if e.mode==Mode::Setup{
  let mut name=b.name.clone();let r=ui.add(egui::TextEdit::singleline(&mut name).desired_width(ui.available_width()).hint_text(tr("Name")));if e.course_located{r.scroll_to_me(Some(egui::Align::Center));e.course_located=false;}if r.changed(){e.edit(false,|p|{p.scene.bones.iter_mut().find(|b|b.id==id).unwrap().name=name;Ok(())});}
  let mut parent=b.parent.clone();let bi=e.rig.by_id[&id];let mut opts=vec![(None,tr("No parent").into())];opts.extend(e.project.scene.bones.iter().enumerate().filter(|(i,_)|*i!=bi&&!e.rig.is_descendant(*i,bi)).map(|(_,b)|(Some(b.id.clone()),b.name.clone())));
  ui.horizontal(|ui|{glyph(ui,icons::LINK,tr("Parent"));if combo(ui,"bone-parent",&mut parent,&opts,ui.available_width()){e.edit(true,|p|p.reparent(&id,parent));}});
  if let Some(imported)=&e.project.scene.imported_rig{
   let mut inherit=imported.inherit.get(&id).copied().unwrap_or_default();
   use ply::fidelity::Inherit::*;
   let opts=vec![(Normal,tr("Normal inheritance").into()),(OnlyTranslation,tr("Only translation").into()),(NoScale,tr("No scale").into()),(NoRotationOrReflection,tr("No rotation or reflection").into())];
   if combo(ui,"bone-inheritance",&mut inherit,&opts,ui.available_width()){
    e.edit(true,|p|{let r=p.scene.imported_rig.as_mut().expect("imported rig");if inherit==Normal{r.inherit.remove(&id);}else{r.inherit.insert(id.clone(),inherit);}Ok(())});
   }
  }
  let mut len=b.length;let r=ui.horizontal(|ui|{glyph(ui,icons::BONE,tr("Length"));ui.label(egui::RichText::new(tr("Length")).color(theme().dim).font(font(12.)));ui.add_sized([ui.available_width(),25.],egui::DragValue::new(&mut len).range(0.0..=100000.0).speed(0.5).max_decimals(2))}).inner;edit_result(e,&r,false,|p|{p.scene.bones.iter_mut().find(|b|b.id==id).unwrap().length=len;Ok(())});
  if b.length>=4.&&super::widgets::button_icon(ui,icons::JOINT,tr("Add a joint"),false).on_hover_text(tr("Lets this part bend in the middle, such as an elbow or a knee. Or double-click the bone where it should bend.")).clicked(){if let Some(&i)=e.rig.by_id.get(&id){let m=e.pose.world[i].transform_point2(GVec::new(b.length*0.5,0.));e.add_joint(&id,m);}}
  sway(e,ui,&id);
  rule(ui);
 }
 title(ui,if e.mode==Mode::Animate{tr("Pose")}else{tr("Rest transform")});
 let mut t=e.bone_transform(&id).unwrap_or(b.rest);
 for (prop,v,r) in compact_transform(ui,t){
  if e.course_located&&prop==Property::Rotation{r.scroll_to_me(Some(egui::Align::Center));e.course_located=false;}
  if r.changed(){e.begin_gesture();t.set(prop,v);e.set_bone_transform(&id,t,&[prop]);if !r.dragged()&&!r.drag_started(){e.finish_gesture();}}
 }
 if e.mode==Mode::Animate{sway(e,ui,&id);}
}
/// Hair, tails and clothes: a bone that swings by itself, with all the bones below it.
fn sway(e:&mut Editor,ui:&mut Ui,id:&Id){
 use ply::sway::Sway;
 let Some(&i)=e.rig.by_id.get(id)else{return};if e.project.scene.bones[i].length<1.||e.mix_open{return}
 rule(ui);
 let own=e.project.scene.sway.iter().find(|s|s.bone==*id).cloned();
 let mut up=e.rig.parent[i];let above=loop{match up{Some(p)=>{let b=&e.project.scene.bones[p];if e.project.scene.sway.iter().any(|s|s.bone==b.id){break Some(b.name.clone())}up=e.rig.parent[p];}None=>break None}};
 let Some(mut s)=own else{
  ui.horizontal(|ui|{glyph(ui,icons::SWAY,tr("Sway"));title(ui,tr("Sway"));});
  note(ui,&match &above{Some(n)=>format!("{} {n}.",tr("Swings along with")),None=>tr("Swings by itself when the figure moves, and the bones below it follow.").into()});
  let mut new=None;
  ui.horizontal_wrapped(|ui|{for (name,make) in [(tr("Hair"),Sway::hair as fn(&str)->Sway),(tr("Tail"),Sway::tail),(tr("Clothes"),Sway::cloth)]{if button(ui,name,false).clicked(){new=Some(make(id));}}});
  if let Some(s)=new{if e.edit(true,|p|{p.scene.sway.push(s);Ok(())}){e.try_sway();}}
  return
 };
 ui.horizontal(|ui|{glyph(ui,icons::SWAY,tr("Sway"));title(ui,tr("Sway"));ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui|{
  if icon(ui,icons::TRASH,false,25.,tr("No sway"),"").clicked(){e.calm();e.edit(true,|p|{p.scene.sway.retain(|s|s.bone!=*id);Ok(())});}
  if icon(ui,icons::PLAY,false,25.,tr("Try it"),"").clicked(){e.try_sway();}
 });});
 let mut changed=false;
 for (label,hint,value,least) in [(tr("Softness"),tr("Stiff on the left, loose on the right"),&mut s.soft,0.),(tr("Bounce"),tr("How long it goes on swinging"),&mut s.bounce,0.),(tr("Hang"),tr("How much it hangs down. At 0 it keeps the shape you drew."),&mut s.weight,0.),(tr("Wind"),tr("A breeze from the left or from the right"),&mut s.wind,-1.)]{
  let r=ui.horizontal(|ui|{
   ui.allocate_ui_with_layout(egui::vec2(62.,24.),egui::Layout::left_to_right(egui::Align::Center),|ui|{ui.set_min_width(62.);ui.add(egui::Label::new(egui::RichText::new(label).color(theme().dim).font(font(12.))).selectable(false));});
   ui.spacing_mut().slider_width=(ui.available_width()-52.).max(60.);ui.add(egui::Slider::new(value,least..=1.).max_decimals(2).custom_formatter(|v,_|format!("{:.0}",v*100.)).custom_parser(|t|t.trim().trim_end_matches('%').parse::<f64>().ok().map(|v|v/100.)))
  }).inner.on_hover_text(hint);
  let s2=r.changed();if s2{changed=true;if r.dragged()||r.drag_started(){e.begin_gesture();}}
 }
 if changed{let keep=s.clone();let op=move |p:&mut Project|{let s=p.scene.sway.iter_mut().find(|x|x.bone==keep.bone).ok_or("Missing sway")?;*s=keep;Ok(())};
  if ui.input(|i|i.pointer.any_down()){let _=op(&mut e.project);e.pose_dirty=true;}else{e.edit(false,op);}
  if !e.playing&&!e.shaking(){e.try_sway();}
 }
}
fn slot(e:&mut Editor,ui:&mut Ui,ctx:&Context,id:Id){
 let Some(s)=e.project.scene.slot(&id).cloned()else{return};let state=e.slot_state(&id).unwrap_or(SlotPose{visible:s.visible,color:s.color,attachment:None});
 ui.horizontal(|ui|{glyph(ui,icons::SLOT,tr("Slot"));title(ui,&s.name);ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui|{
 if e.mode==Mode::Setup&&icon(ui,icons::TRASH,false,24.,tr("Delete slot"),"Delete").clicked(){e.delete();}
 if e.mode==Mode::Animate&&icon(ui,icons::KEY_ADD,false,24.,tr("Key slot"),"K").clicked(){e.key_slot(&id);}
 if icon(ui,if state.visible{icons::EYE}else{icons::EYE_OFF},false,24.,tr("Toggle visibility"),"").clicked(){e.change_slot(&id,AdvancedValue::Visibility(!state.visible));}
 });});
 if e.mode==Mode::Setup&&e.selected_attachment().is_some(){if button_with_key(ui,tr("Edit mesh"),false,"M").clicked(){e.enter_mesh();}}
 // Colour and strength apart: a colour that nobody can see would be forgotten by the picker.
 ui.horizontal(|ui|{glyph(ui,icons::PALETTE,tr("Tint"));let mut color=state.color;let mut rgb=[color[0],color[1],color[2]];let mut changed=false;
  if ui.color_edit_button_rgb(&mut rgb).on_hover_text(tr("Tint")).changed(){color[..3].copy_from_slice(&rgb);changed=true;}
  let room=(ui.available_width()-50.).max(50.);ui.spacing_mut().slider_width=room;
  if ui.add(egui::Slider::new(&mut color[3],0.0..=1.).show_value(false)).on_hover_text(tr("Opacity")).changed(){changed=true;}
  ui.label(egui::RichText::new(format!("{:.0}%",color[3]*100.)).font(font(12.)).color(theme().dim));
  if changed{e.change_slot(&id,AdvancedValue::Color(ColorKey{time:e.time,value:color,interpolation:Interpolation::Linear,curve:[0.25,0.1,0.25,1.]}));}
 });
 if e.mode==Mode::Animate{
  let mut attachment=e.slot_attachment(&id);let mut opts=vec![(None,tr("No attachment").into())];opts.extend(e.project.scene.attachments.iter().filter(|a|a.slot==id).map(|a|(Some(a.id.clone()),a.name.clone())));
  ui.horizontal(|ui|{glyph(ui,icons::IMAGE,tr("Attachment"));if combo(ui,"animated-attachment",&mut attachment,&opts,ui.available_width()){e.change_slot(&id,AdvancedValue::Attachment(attachment));}});
  rule(ui);title(ui,tr("Draw order"));
  let i=e.pose.draw_order.iter().position(|&i|e.project.scene.slots[i].id==id).unwrap_or(0);let n=e.pose.draw_order.len();
  ui.horizontal(|ui|{ui.add_enabled_ui(i+1<n,|ui|if icon(ui,icons::UP,false,30.,tr("Forward"),"").clicked(){e.move_slot_order(&id,1)});ui.add_enabled_ui(i>0,|ui|if icon(ui,icons::DOWN,false,30.,tr("Backward"),"").clicked(){e.move_slot_order(&id,-1)});if icon(ui,icons::KEY_ADD,false,30.,tr("Key draw order"),"").clicked(){e.key_draw_order();}});
  return
 }
 let mut name=s.name.clone();let r=text_field(ui,tr("Name"),&mut name);if r.changed(){e.edit(false,|p|{p.scene.slots.iter_mut().find(|s|s.id==id).unwrap().name=name;Ok(())});}
 let mut bone=s.bone.clone();let opts:Vec<_>=e.project.scene.bones.iter().map(|b|(b.id.clone(),b.name.clone())).collect();let r=ui.horizontal(|ui|{glyph(ui,icons::BONE,tr("Bind to bone"));if combo(ui,"slot-bone",&mut bone,&opts,ui.available_width()){e.edit(true,|p|p.rebind_slot(&id,&bone));}}).response;if e.course_located{r.scroll_to_me(Some(egui::Align::Center));e.course_located=false;}
 let mut selected=s.attachment.clone();let mut opts=vec![(None,tr("No attachment").into())];opts.extend(e.project.scene.attachments.iter().filter(|a|a.slot==id).map(|a|(Some(a.id.clone()),a.name.clone())));
 ui.horizontal(|ui|{glyph(ui,icons::IMAGE,tr("Base attachment"));if combo(ui,"slot-base",&mut selected,&opts,ui.available_width()){e.edit(true,|p|{p.scene.slots.iter_mut().find(|s|s.id==id).unwrap().attachment=selected;Ok(())});}});
 if let Some(skin)=e.skin.clone(){
  if let Some(sk)=e.project.scene.skins.iter().find(|s|s.id==skin){let mut selected=sk.slots.get(&id).cloned();let mut choices=vec![(None,tr("Use base attachment").into())];choices.extend(opts.iter().filter(|(id,_)|id.is_some()).cloned());
   note(ui,&format!("{} · {}",tr("Skin override"),sk.name));if combo(ui,"slot-override",&mut selected,&choices,ui.available_width()){e.edit(true,|p|{let sk=p.scene.skins.iter_mut().find(|s|s.id==skin).unwrap();if let Some(a)=selected{sk.slots.insert(id.clone(),a);}else{sk.slots.remove(&id);}Ok(())});}}
 }
 ui.horizontal(|ui|{if icon(ui,icons::LAYER_PLUS,false,30.,tr("Add alternate"),"").clicked(){e.import_image(ctx,true)}if let Some(a)=e.selected_attachment(){if icon(ui,icons::IMAGE,false,30.,tr("Edit attachment"),"").clicked(){e.set_selection(Selection::Attachment(a));}}});
 rule(ui);title(ui,tr("Draw order"));
 let i=e.project.scene.slots.iter().position(|s|s.id==id).unwrap();let n=e.project.scene.slots.len();
 ui.horizontal(|ui|{ui.add_enabled_ui(i+1<n,|ui|if icon(ui,icons::UP,false,30.,tr("Forward"),"").clicked(){e.edit(true,|p|{p.scene.slots.swap(i,i+1);Ok(())});});ui.add_enabled_ui(i>0,|ui|if icon(ui,icons::DOWN,false,30.,tr("Backward"),"").clicked(){e.edit(true,|p|{p.scene.slots.swap(i,i-1);Ok(())});});});
}
#[cfg(test)]fn mesh_pos(v:&Vertex,world:glam::Affine2,rig:&RigMap,pose:&Pose)->GVec{if v.weights.is_empty(){world.transform_point2(GVec::new(v.x,v.y))}else{v.weights.iter().map(|w|pose.world[rig.by_id[&w.bone]].transform_point2(GVec::new(w.x,w.y))*w.weight).sum()}}
fn weights_for_vertex(project:&mut Project,aid:&str,vertex:usize,bone:&str,value:f32)->Result<()>{
 let rig=project.scene.validate()?;let pose=rig.evaluate(&project.scene,None,0.,false);
 let ai=project.scene.attachments.iter().position(|a|a.id==aid).ok_or("Missing attachment")?;
 let a=&project.scene.attachments[ai];let slot=project.scene.slot(&a.slot).ok_or("Missing slot")?;let world=pose.slot_transform(&rig,slot,a).ok_or("Missing bone")?;
 let vert=a.mesh.as_ref().and_then(|m|m.vertices.get(vertex)).ok_or("Missing vertex")?;
 let mut weights:Vec<_>=vert.weights.iter().filter(|w|w.bone!=bone).map(|w|(w.bone.clone(),w.weight)).collect();
 // An unweighted vertex already follows its slot bone at 100%. Preserve that
 // influence when assigning a fractional weight to another bone, exactly as
 // the brush does. A sole non-slot influence can similarly transfer back to
 // its slot bone, instead of snapping the requested fraction to 100%.
 if weights.is_empty()&&bone!=slot.bone{weights.push((slot.bone.clone(),1.));}
 let sum:f32=weights.iter().map(|(_,w)|*w).sum();let value=value.clamp(0.,1.);
 if value>0.&&weights.is_empty(){weights.push((bone.into(),1.));}else{
  if sum>0.{for (_,w)in &mut weights{*w=*w/sum*(1.-value);}}if value>0.{weights.push((bone.into(),value));}weights.retain(|(_,w)|*w>0.);
 }
 let v=&mut project.scene.attachments[ai].mesh.as_mut().unwrap().vertices[vertex];bind_vertex(v,world,&rig,&pose,&weights)
}
pub(super) fn auto_weights(p:&mut Project,aid:&str,only_slot:bool)->Result<()>{
 if !only_slot{return p.auto_weights(aid).map(|_|())}
 let rig=p.scene.validate()?;let pose=rig.evaluate(&p.scene,None,0.,false);let ai=p.scene.attachments.iter().position(|a|a.id==aid).ok_or("Missing attachment")?;
 let a=&p.scene.attachments[ai];let s=p.scene.slot(&a.slot).unwrap();let world=pose.slot_transform(&rig,s,a).unwrap();let bone=s.bone.clone();
 let mut mesh=a.mesh.clone().ok_or("Create a mesh first")?;for v in &mut mesh.vertices{bind_vertex(v,world,&rig,&pose,&[(bone.clone(),1.)])?;}
 p.scene.attachments[ai].mesh=Some(mesh);Ok(())
}
fn attachment(e:&mut Editor,ui:&mut Ui,id:Id){
 let Some(a)=e.project.scene.attachment(&id)else{return};let(name,w,h,slot,transform,vertices)=(a.name.clone(),a.width,a.height,a.slot.clone(),a.transform,a.mesh.as_ref().map(|m|m.vertices.len()));
 title(ui,&name);note(ui,&format!("{w} × {h}"));
 // A shared source is meaningful, ordinary asset information, not a lesson overlay.
 let sharing=e.project.scene.attachments.iter().filter(|other|other.texture==a.texture).count();
 if sharing>1{let source=std::path::Path::new(&a.texture).file_name().and_then(|s|s.to_str()).unwrap_or(&a.texture);let label=format!("{} · {}",tr("Shared texture"),source);
  ui.add(egui::Label::new(egui::RichText::new(format!("{label} · {sharing}")).font(font(12.)).color(theme().dim)).truncate()).on_hover_text(format!("{label} · {sharing} {}",tr("attachments"))); }
 if e.mode==Mode::Animate{
  if let Some(n)=vertices{title(ui,tr("Mesh deform"));note(ui,&format!("{} · {}",n,tr("Vertices")));
   ui.horizontal(|ui|{if icon(ui,icons::MESH,e.tool==Tool::Mesh,30.,tr("Mesh deform"),"M").clicked(){e.enter_mesh();}if icon(ui,icons::KEY_ADD,false,30.,tr("Key deform"),"K").clicked(){e.key_deform(&id,false);}if icon(ui,icons::SYNC,false,30.,tr("Reset deform"),"").clicked(){e.key_deform(&id,true);}});
   if let Some(vertex)=e.selected_vertex.filter(|&i|i<n){let ai=e.rig.attachment_by_id[&id];let x=e.pose.deforms[ai].get(vertex).copied().unwrap_or_default();note(ui,&format!("{} {} · X {:.2}  Y {:.2}",tr("Vertex"),vertex+1,x.x,x.y));}
  }else{note(ui,tr("Create a mesh in Setup first."));}
  return
 }
 if button_with_key(ui,tr("Edit mesh"),true,"M").clicked(){e.enter_mesh();}
 if let Some(n)=vertices{note(ui,&format!("{n} {}",tr("vertices")));}
 let mut name=name;let r=text_field(ui,tr("Name"),&mut name);if r.changed(){e.edit(false,|p|{p.scene.attachments.iter_mut().find(|a|a.id==id).unwrap().name=name;Ok(())});}
 let mut t=transform;for(prop,v,r)in compact_transform(ui,t){if r.changed(){t.set(prop,v);edit_result(e,&r,false,|p|{p.scene.attachments.iter_mut().find(|a|a.id==id).unwrap().transform=t;Ok(())});}}
 if icon(ui,icons::SLOT,false,30.,tr("Select slot"),"").clicked(){e.set_selection(Selection::Slot(slot));}
}
fn mesh_workspace(e:&mut Editor,ui:&mut Ui,ctx:&Context,id:Id){
 let Some(a)=e.project.scene.attachment(&id)else{return};let(name,w,h,mesh,slot)=(a.name.clone(),a.width,a.height,a.mesh.as_ref().map(|m|(m.vertices.len(),m.triangles.len()/3)),a.slot.clone());
 ui.horizontal(|ui|{glyph(ui,icons::MESH,tr("Mesh"));title(ui,tr("Edit mesh"));ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui|{if icon(ui,icons::X,false,26.,tr("Exit mesh"),"Esc").clicked(){e.set_tool(Tool::Select);}});});
 ui.add(egui::Label::new(egui::RichText::new(&name).font(bold(13.))).truncate()).on_hover_text(&name);
 note(ui,&format!("{w} × {h}"));if let Some((n,t))=mesh{note(ui,&format!("{n} {}  ·  {t} {}",tr("vertices"),tr("triangles")));}
 if let Some(weights)=segment(ui,tr("Edit"),tr("Weights"),e.mesh_op==MeshOp::Weights){if weights{
   // Default to the selected vertex's strongest influence; otherwise slot bone.
   if let Some(i)=e.selected_vertex{e.inspect_mesh_weight(&id,i)}else{e.weight_bone=e.project.scene.slot(&slot).map(|s|s.bone.clone());}
   e.set_mesh_op(MeshOp::Weights);
  }else{e.set_mesh_op(MeshOp::Move);}}
 rule(ui);
 if e.mesh_op==MeshOp::Weights{
  if mesh.is_none(){note(ui,tr("Create a mesh first"));return}
  let opts:Vec<_>=e.project.scene.bones.iter().map(|b|(Some(b.id.clone()),b.name.clone())).collect();
  if e.weight_bone.is_none(){e.weight_bone=e.project.scene.slot(&slot).map(|s|s.bone.clone());}
  ui.horizontal(|ui|{glyph(ui,icons::BONE,tr("Weight bone"));if combo(ui,"paint-bone",&mut e.weight_bone,&opts,ui.available_width()){e.refresh_mesh_weight(&id);}});
  ui.horizontal(|ui|{let size=if ui.available_width()<220.{ui.spacing_mut().item_spacing.x=2.;((ui.available_width()-12.)/7.).clamp(22.,29.)}else{29.};if ui.available_width()<250.{ui.spacing_mut().item_spacing.x=2.;}if icon(ui,icons::POINTER,e.weight_select_only,size,tr("Inspect weights"),"").clicked(){e.weight_select_only=true;}if icon(ui,icons::BRUSH,!e.brush_erase&&!e.brush_smooth&&!e.weight_select_only,size,tr("Paint weight"),"").clicked(){e.brush_erase=false;e.brush_smooth=false;e.weight_select_only=false;}if icon(ui,icons::ERASER,e.brush_erase&&!e.brush_smooth&&!e.weight_select_only,size,tr("Erase weight"),"").clicked(){e.brush_erase=true;e.brush_smooth=false;e.weight_select_only=false;}if icon(ui,icons::SMOOTH,e.brush_smooth&&!e.weight_select_only,size,tr("Smooth weights"),"").on_hover_text(tr("Evens out the bend: rub over a crease until it is soft")).clicked(){e.brush_smooth=true;e.weight_select_only=false;}
   if icon(ui,icons::WEIGHT,false,size,tr("Auto weight"),"").on_hover_text(tr("Ties the mesh to the bones that run through it")).clicked(){e.edit(true,|p|auto_weights(p,&id,false));}if icon(ui,icons::LINK,false,size,tr("Bind to slot"),"").clicked(){e.edit(true,|p|auto_weights(p,&id,true));}if icon(ui,icons::BONE,e.show_bones,size,tr("Show bones"),"").clicked(){e.show_bones=!e.show_bones;}});
  ui.horizontal(|ui|{ui.label(egui::RichText::new("0%").font(font(11.)));let available=(ui.available_width()-32.).max(50.);let (r,_)=ui.allocate_exact_size(vec2(available,10.),egui::Sense::hover());let mut colors=egui::Mesh::default();for i in 0..=16{let u=i as f32/16.;let c=egui::Color32::from_rgb((52.+203.*u)as u8,(123.+58.*u)as u8,(198.-124.*u)as u8);let x=r.left()+r.width()*u;colors.colored_vertex(pos2(x,r.top()),c);colors.colored_vertex(pos2(x,r.bottom()),c);if i>0{let n=i as u32*2;colors.add_triangle(n-2,n-1,n);colors.add_triangle(n,n-1,n+1);}}ui.painter().add(egui::Shape::mesh(colors));ui.label(egui::RichText::new("100%").font(font(11.)));});
  ui.add_enabled_ui(!e.weight_select_only,|ui|{if ui.available_width()<220.{
   note(ui,tr("Radius"));ui.add(egui::Slider::new(&mut e.brush_radius,8.0..=100.));
   note(ui,tr("Strength"));ui.add(egui::Slider::new(&mut e.brush_strength,0.01..=1.));
  }else{ui.add(egui::Slider::new(&mut e.brush_radius,8.0..=100.).text(tr("Radius")));ui.add(egui::Slider::new(&mut e.brush_strength,0.01..=1.).text(tr("Strength")));}});
  if let Some(i)=e.selected_vertex{if let Some(v)=e.project.scene.attachment(&id).and_then(|a|a.mesh.as_ref()).and_then(|m|m.vertices.get(i)).cloned(){
   rule(ui);title(ui,&format!("{} {}",tr("Vertex"),i+1));
   if v.weights.is_empty(){note(ui,tr("Unweighted · follows attachment"))}else{for w in &v.weights{let n=e.project.scene.bone(&w.bone).map(|b|b.name.as_str()).unwrap_or(&w.bone);ui.horizontal(|ui|{ui.add(egui::Label::new(n).truncate());ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui|{ui.label(format!("{:.0}%",w.weight*100.));});});}}
   ui.add(egui::Slider::new(&mut e.weight_value,0.0..=1.).text(tr("Weight")));if button(ui,tr("Set normalized weight"),false).clicked(){if let Some(b)=e.weight_bone.clone(){let w=e.weight_value;if e.edit(true,|p|weights_for_vertex(p,&id,i,&b,w)){e.refresh_mesh_weight(&id);}}}
  }}
  return
 }
 if e.mesh_op==MeshOp::Outline{
  title(ui,tr("Draw outline"));note(ui,tr("Click around the artwork. Enter or click the first point to close."));
  note(ui,&format!("{} {}",e.mesh_outline.len(),tr("vertices")));
  ui.horizontal(|ui|{ui.add_enabled_ui(e.mesh_outline.len()>=3,|ui|if button_with_key(ui,tr("Finish outline"),true,"Enter").clicked(){e.finish_outline()});if button_with_key(ui,tr("Cancel"),false,"Esc").clicked(){e.mesh_outline.clear();e.set_mesh_op(MeshOp::Move);}});
  return
 }
 if mesh.is_some(){let name=match e.mesh_op{MeshOp::Move=>tr("Move vertex"),MeshOp::Insert=>tr("Insert vertex"),MeshOp::Remove=>tr("Remove vertex"),_=>tr("Mesh")};note(ui,name);}
 if let Some(i)=e.selected_vertex{if let Some(v)=e.project.scene.attachment(&id).and_then(|a|a.mesh.as_ref()).and_then(|m|m.vertices.get(i)){note(ui,&format!("{} {} · UV {:.3}, {:.3}",tr("Vertex"),i+1,v.u,v.v));}}
 ui.horizontal(|ui|{if button(ui,tr("Auto-fit mesh"),mesh.is_none()).clicked(){e.auto_fit_mesh(ctx,id.clone());}if button_with_key(ui,tr("Outline"),false,"O").clicked(){e.set_mesh_op(MeshOp::Outline);}});
 ui.horizontal(|ui|{ui.label(tr("Columns"));ui.add(egui::DragValue::new(&mut e.mesh_cols).range(1..=32));ui.label(tr("Rows"));ui.add(egui::DragValue::new(&mut e.mesh_rows).range(1..=32));});
 ui.horizontal(|ui|{if button(ui,tr("Create grid mesh"),false).clicked(){match grid_mesh(w,h,e.mesh_cols,e.mesh_rows){Ok(m)=>e.request_mesh(id.clone(),Some(m)),Err(err)=>e.say(err,true)}}if mesh.is_some()&&icon(ui,icons::TRASH,false,30.,tr("Remove mesh"),"").clicked(){e.request_mesh(id.clone(),None);}});
}
fn skin(e:&mut Editor,ui:&mut Ui,id:Id){
 if e.project.scene.skin_sets.iter().any(|s|s.id==id){skin_set(e,ui,id);return}
 let Some(s)=e.project.scene.skins.iter().find(|s|s.id==id).cloned()else{return};title(ui,&s.name);
 let mut name=s.name.clone();if text_field(ui,tr("Name"),&mut name).changed(){e.edit(false,|p|{p.scene.skins.iter_mut().find(|s|s.id==id).unwrap().name=name;Ok(())});}
 if button(ui,tr("Activate skin"),e.skin.as_deref()==Some(&id)).clicked(){e.set_skin(Some(id.clone()));}
 if button(ui,tr("Set default skin"),e.project.scene.default_skin.as_deref()==Some(&id)).clicked(){e.edit(true,|p|{p.scene.default_skin=Some(id.clone());p.scene.default_skin_set=None;Ok(())});}
 rule(ui);title(ui,tr("Attachment overrides"));let slots=e.project.scene.slots.clone();
 for slot in slots{
  let mut selected=s.slots.get(&slot.id).cloned();
  let mut choices=vec![(None,tr("Use base attachment").into())];choices.extend(e.project.scene.attachments.iter().filter(|a|a.slot==slot.id).map(|a|(Some(a.id.clone()),a.name.clone())));
  ui.push_id(&slot.id,|ui|{note(ui,&slot.name);if combo(ui,"skin-slot",&mut selected,&choices,ui.available_width()){e.edit(true,|p|{let s=p.scene.skins.iter_mut().find(|s|s.id==id).unwrap();if let Some(a)=selected{s.slots.insert(slot.id.clone(),a);}else{s.slots.remove(&slot.id);}Ok(())});}});
 }
 if button(ui,tr("Delete skin"),false).clicked(){e.delete()}
}
fn skin_set(e:&mut Editor,ui:&mut Ui,id:Id){
 let Some(mut set)=e.project.scene.skin_sets.iter().find(|s|s.id==id).cloned()else{return};
 title(ui,tr("Skin set"));
 let mut changed=text_field(ui,tr("Name"),&mut set.name).changed();
 if button(ui,tr("Activate skin set"),e.skin.as_deref()==Some(&id)).clicked(){e.set_skin(Some(id.clone()));}
 if button(ui,tr("Set default skin set"),e.project.scene.default_skin_set.as_deref()==Some(&id)).clicked(){e.edit(true,|p|{p.scene.default_skin_set=if p.scene.default_skin_set.as_deref()==Some(&id){None}else{Some(id.clone())};Ok(())});}
 rule(ui);title(ui,tr("Components"));
 let skins=e.project.scene.skins.iter().map(|s|(s.id.clone(),s.name.clone())).collect::<Vec<_>>();
 let mut remove=None;let mut order=None;let count=set.skins.len();
 for (i,s) in set.skins.iter().enumerate(){ui.push_id(i,|ui|{
  ui.horizontal(|ui|{
   glyph(ui,icons::LAYERS,tr("Skin component"));
   let name=skins.iter().find(|(id,_)|id==s).map(|(_,n)|n.as_str()).unwrap_or(s);
   ui.add_sized([(ui.available_width()-82.).max(50.),25.],egui::Label::new(name).truncate());
   if i>0&&icon(ui,icons::LEFT,false,24.,tr("Move skin earlier"),"").clicked(){order=Some((i,i-1))}
   if i+1<count&&icon(ui,icons::RIGHT,false,24.,tr("Move skin later"),"").clicked(){order=Some((i,i+1))}
   if icon(ui,icons::X,false,24.,tr("Remove skin component"),"").clicked(){remove=Some(i);}
  });
 });}
 if let Some((a,b))=order{set.skins.swap(a,b);changed=true;}
 if let Some(i)=remove{set.skins.remove(i);changed=true;}
 let add=button(ui,tr("Add skin component"),false);
 popup(&add,210.,|ui|{
  for (id,name) in &skins{if !set.skins.contains(id)&&menu_row(ui,name,"",Some(icons::LAYERS)).clicked(){if set.skins.len()<ply::mixing::MAX_LAYERS{set.skins.push(id.clone());changed=true;}ui.close();}}
 });
 note(ui,tr("Later skins override earlier ones."));
 if changed{let id=id.clone();e.edit(true,|p|{*p.scene.skin_sets.iter_mut().find(|s|s.id==id).ok_or("Unknown skin set")?=set;Ok(())});}
 if icon(ui,icons::TRASH,false,28.,tr("Delete skin set"),"").clicked(){e.delete()}
}
fn ik(e:&mut Editor,ui:&mut Ui,id:Id){
 if live_constraint(e,ui,&id){return}
 if let Some(c)=e.project.scene.imported_rig.as_ref().and_then(|r|r.ik.iter().find(|c|c.id==id)).cloned(){
  title(ui,&c.id);
  for (label,bone) in [(tr("Upper"),&c.upper),(tr("Lower"),&c.lower),(tr("Target"),&c.target)]{note(ui,&format!("{label}: {}",e.project.scene.bone(bone).map(|b|b.name.as_str()).unwrap_or(bone)))}
  note(ui,tr("Authored IK"));
  if e.mode==Mode::Setup{
   let mut mix=c.mix;let r=number(ui,tr("Mix"),&mut mix,0.,1.,0.01);edit_result(e,&r,false,|p|{p.scene.imported_rig.as_mut().and_then(|r|r.ik.iter_mut().find(|o|o.id==id)).ok_or("Missing IK")?.mix=mix;Ok(())});
   let mut softness=c.softness;let r=number(ui,tr("Softness"),&mut softness,0.,100000.,0.25);edit_result(e,&r,false,|p|{p.scene.imported_rig.as_mut().and_then(|r|r.ik.iter_mut().find(|o|o.id==id)).ok_or("Missing IK")?.softness=softness;Ok(())});
   if let Some(right)=segment(ui,tr("Bend −"),tr("Bend +"),c.bend>0){e.edit(false,|p|{p.scene.imported_rig.as_mut().and_then(|r|r.ik.iter_mut().find(|o|o.id==id)).ok_or("Missing IK")?.bend=if right{1}else{-1};Ok(())});}
   let mut stretch=c.stretch;if ui.checkbox(&mut stretch,tr("Stretch to target")).changed(){e.edit(false,|p|{p.scene.imported_rig.as_mut().and_then(|r|r.ik.iter_mut().find(|o|o.id==id)).ok_or("Missing IK")?.stretch=stretch;Ok(())});}
   if button(ui,tr("Delete IK"),false).clicked(){e.delete()}
  }else{note(ui,tr("Edit constraints in Setup."));}
  return
 }
 let Some(c)=e.project.scene.constraints.iter().find(|c|c.id==id).cloned()else{return};title(ui,&c.name);
 for (label,id)in [(tr("Upper"),&c.upper),(tr("Lower"),&c.lower),(tr("Target"),&c.target)]{note(ui,&format!("{label}: {}",e.project.scene.bone(id).map(|b|b.name.as_str()).unwrap_or(id)))}
 let mut mix=c.mix;let r=ui.add(egui::Slider::new(&mut mix,0.0..=1.0).text(tr("Mix")));edit_result(e,&r,false,|p|{p.scene.constraints.iter_mut().find(|c|c.id==id).unwrap().mix=mix;Ok(())});
 if let Some(right)=segment(ui,tr("Bend −"),tr("Bend +"),c.bend>0){e.edit(false,|p|{p.scene.constraints.iter_mut().find(|c|c.id==id).unwrap().bend=if right{1}else{-1};Ok(())});}
 if button(ui,tr("Delete IK"),false).clicked(){e.delete()}
}
fn key(e:&mut Editor,ui:&mut Ui,k:KeySelect){
 let Some(aid)=e.anim.clone()else{return};let Some(a)=e.current_animation()else{return};let Some(track)=a.tracks.get(k.track)else{return};let Some(mut value)=track.keys.get(k.key).cloned()else{return};let property=track.property;let bone=track.bone.clone();let dur=a.duration;
 title(ui,&format!("{} · {}",tr("Keyframe"),match property {Property::X=>"X",Property::Y=>"Y",Property::Rotation=>tr("Rotation"),Property::ScaleX=>tr("Scale X"),Property::ScaleY=>tr("Scale Y")}));note(ui,e.project.scene.bone(&bone).map(|b|b.name.as_str()).unwrap_or(&bone));
 let mut t=value.time;let r=number(ui,tr("Time (s)"),&mut t,0.,dur,0.01);if r.changed(){let mut new=None;if e.edit(false,|p|{new=Some(p.scene.animation_mut(&aid).unwrap().move_key(k.track,k.key,t)?);Ok(())}){e.key=new.map(|key|KeySelect{track:k.track,key});e.selected_keys=new.map(|key|vec![TimelineKey{track:TimelineTrack::Bone(k.track),key}]).unwrap_or_default();e.set_time(t);}return}
 let rotation=property==Property::Rotation;let mut v=if rotation{value.value.to_degrees()}else{value.value};
 let r=number(ui,tr("Value"),&mut v,-100000.,100000.,0.1);if r.changed(){value.value=if rotation{v.to_radians()}else{v};let val=value.clone();edit_result(e,&r,false,|p|{p.scene.animation_mut(&aid).unwrap().tracks[k.track].keys[k.key]=val;Ok(())});}
 let opts=vec![(Interpolation::Linear,tr("Linear").into()),(Interpolation::Step,tr("Step").into()),(Interpolation::Bezier,tr("Bezier").into())];let mut interp=value.interpolation;
 note(ui,tr("Interpolation"));if combo(ui,"key-interpolation",&mut interp,&opts,ui.available_width()){value.interpolation=interp;let val=value.clone();e.edit(false,|p|{p.scene.animation_mut(&aid).unwrap().tracks[k.track].keys[k.key]=val;Ok(())});}
 if interp==Interpolation::Bezier{let imported=e.project.scene.imported_rig.is_some();for (i,label)in ["X1","Y1","X2","Y2"].into_iter().enumerate(){let mut v=value.curve[i];let r=number(ui,label,&mut v,if imported{if i%2==0{-0.02}else{-10000.}}else{0.},if imported{if i%2==0{1.02}else{10000.}}else{1.},0.005);if r.changed(){value.curve[i]=v;let val=value.clone();edit_result(e,&r,false,|p|{p.scene.animation_mut(&aid).unwrap().tracks[k.track].keys[k.key]=val;Ok(())});}}}
 if button(ui,tr("Delete key"),false).clicked(){e.delete()}if button(ui,tr("Show graph"),false).clicked(){e.graph=true}
}
fn event(e:&mut Editor,ui:&mut Ui,i:usize){
 let Some(id)=e.anim.clone()else{return};let Some(a)=e.current_animation()else{return};let Some(ev)=a.events.get(i).cloned()else{return};let dur=a.duration;
 title(ui,tr("Event"));let mut name=ev.name.clone();if text_field(ui,tr("Name"),&mut name).changed()&&!name.trim().is_empty(){e.edit(false,|p|{p.scene.animation_mut(&id).unwrap().events[i].name=name;Ok(())});}
 let mut value=ev.value.clone();if text_field(ui,tr("Value"),&mut value).changed(){e.edit(false,|p|{p.scene.animation_mut(&id).unwrap().events[i].value=value;Ok(())});}
 let mut time=ev.time;let r=number(ui,tr("Time (s)"),&mut time,0.,dur,0.01);edit_result(e,&r,false,|p|{p.scene.animation_mut(&id).unwrap().events[i].time=time;Ok(())});
 if button(ui,tr("Delete event"),false).clicked(){e.delete()}
}
fn advanced_key(e:&mut Editor,ui:&mut Ui,k:AdvancedKeyRef){
 let Some(aid)=e.anim.clone()else{return};let Some(a)=e.current_animation()else{return};let Some(mut value)=a.advanced_key_value(k)else{return};let Some(mut time)=a.advanced_key_time(k)else{return};
 let slot=a.advanced_slot(k.track).map(str::to_owned);let attachment=a.advanced_attachment(k.track).map(str::to_owned);let duration=a.duration;
 title(ui,&format!("{} · {}",tr("Keyframe"),tr(k.track.property.label())));
 if let Some(slot)=&slot{note(ui,e.project.scene.slot(slot).map(|s|s.name.as_str()).unwrap_or(slot));}if let Some(id)=&attachment{note(ui,e.project.scene.attachment(id).map(|a|a.name.as_str()).unwrap_or(id));}
 if number(ui,tr("Time (s)"),&mut time,0.,duration,0.01).changed(){let mut next=None;if e.edit(false,|p|{next=Some(p.scene.animation_mut(&aid).unwrap().move_advanced_key(k,time)?);Ok(())}){e.advanced_key=next.map(|key|AdvancedKeyRef{track:k.track,key});e.selected_keys=next.map(|key|vec![TimelineKey{track:TimelineTrack::Advanced(k.track),key}]).unwrap_or_default();e.set_time(time);}return}
 match &mut value{
  AdvancedValue::Visibility(v)=>{if ui.checkbox(v,tr("Visible")).changed(){let v=*v;let id=slot.as_ref().unwrap();e.edit(false,|p|p.scene.animation_mut(&aid).unwrap().set_visibility(id,time,v));}},
  AdvancedValue::Attachment(v)=>{let id=slot.as_ref().unwrap();let mut opts=vec![(None,tr("No attachment").into())];opts.extend(e.project.scene.attachments.iter().filter(|a|a.slot==*id).map(|a|(Some(a.id.clone()),a.name.clone())));if combo(ui,"advanced-key-attachment",v,&opts,ui.available_width()){let v=v.clone();e.edit(false,|p|p.scene.animation_mut(&aid).unwrap().set_attachment(id,time,v));}},
  AdvancedValue::Color(v)=>{
   let mut changed=ui.color_edit_button_rgba_unmultiplied(&mut v.value).changed();
   let opts=vec![(Interpolation::Linear,tr("Linear").into()),(Interpolation::Step,tr("Step").into()),(Interpolation::Bezier,tr("Bezier").into())];
   note(ui,tr("Interpolation"));changed|=combo(ui,"advanced-color-interp",&mut v.interpolation,&opts,ui.available_width());
   if v.interpolation==Interpolation::Bezier{for(i,label)in ["X1","Y1","X2","Y2"].into_iter().enumerate(){changed|=number(ui,label,&mut v.curve[i],if e.project.scene.imported_rig.is_some(){if i%2==0{-0.02}else{-10000.}}else{0.},if e.project.scene.imported_rig.is_some(){if i%2==0{1.02}else{10000.}}else{1.},0.005).changed();}}
   if changed{let v=v.clone();e.edit(false,|p|{p.scene.animation_mut(&aid).unwrap().color_tracks[k.track.track].keys[k.key]=v;Ok(())});}
  },
  AdvancedValue::Deform(v)=>{
   note(ui,&format!("{} · {}",v.value.len(),tr("Vertices")));let opts=vec![(Interpolation::Linear,tr("Linear").into()),(Interpolation::Step,tr("Step").into()),(Interpolation::Bezier,tr("Bezier").into())];let mut changed=combo(ui,"deform-key-interp",&mut v.interpolation,&opts,ui.available_width());
   if v.interpolation==Interpolation::Bezier{for(i,label)in ["X1","Y1","X2","Y2"].into_iter().enumerate(){changed|=number(ui,label,&mut v.curve[i],if e.project.scene.imported_rig.is_some(){if i%2==0{-0.02}else{-10000.}}else{0.},if e.project.scene.imported_rig.is_some(){if i%2==0{1.02}else{10000.}}else{1.},0.005).changed();}}
   if changed{let v=v.clone();e.edit(false,|p|{p.scene.animation_mut(&aid).unwrap().deform_tracks[k.track.track].keys[k.key]=v;Ok(())});}
   if let Some(id)=attachment.clone(){if button(ui,tr("Edit mesh pose"),false).clicked(){e.set_selection(Selection::Attachment(id));e.enter_mesh();}}
  },
  AdvancedValue::DrawOrder(v)=>{note(ui,tr("Back to front"));egui::ScrollArea::vertical().max_height(110.).show(ui,|ui|{for id in v{ui.label(e.project.scene.slot(id).map(|s|s.name.as_str()).unwrap_or(id));}});}
 }
 if button(ui,tr("Delete key"),false).clicked(){e.delete()}
}
fn properties(e:&mut Editor,ui:&mut Ui,ctx:&Context){
 if e.mix_open{
  let compact=ui.clip_rect().height()<150.;if compact{ui.spacing_mut().item_spacing.y=2.;}
  if !compact{title(ui,tr("Mixed pose"));}
  if let Some(id)=e.selected_bone(){if let Some(b)=e.project.scene.bone(&id){
   if compact{ui.add(egui::Label::new(egui::RichText::new(&b.name).font(bold(12.))).truncate()).on_hover_text(tr("Edit source clips to change keys."));}
   else{ui.horizontal(|ui|{glyph(ui,icons::BONE,tr("Bone"));ui.add(egui::Label::new(&b.name).truncate());});}
  }if let Some(t)=e.bone_transform(&id){
   if compact{egui::Grid::new("mixed-pose-values").num_columns(2).spacing([6.,2.]).show(ui,|ui|{for (name,value) in [(tr("Position"),format!("{:.2}, {:.2}",t.x,t.y)),(tr("Rotation"),format!("{:.2}°",t.rotation.to_degrees())),(tr("Scale"),format!("{:.2}, {:.2}",t.scale_x,t.scale_y))]{ui.label(egui::RichText::new(name).font(font(11.)).color(theme().dim));ui.label(egui::RichText::new(value).font(font(11.)));ui.end_row();}});}
   else{for (ico,name,value) in [(icons::MOVE,tr("Position"),format!("X {:.2}  Y {:.2}",t.x,t.y)),(icons::ROTATE,tr("Rotation"),format!("{:.2}°",t.rotation.to_degrees())),(icons::SCALE,tr("Scale"),format!("X {:.2}  Y {:.2}",t.scale_x,t.scale_y))]{ui.horizontal(|ui|{glyph(ui,ico,name);ui.add(egui::Label::new(value).truncate());});}}
  }}
  if !compact{note(ui,tr("Edit source clips to change keys."));}return
 }
 if e.tool==Tool::Mesh&&e.mode==Mode::Setup{if let Some(id)=e.selected_attachment(){mesh_workspace(e,ui,ctx,id);}else{title(ui,tr("Edit mesh"));note(ui,tr("Select an attachment to edit its mesh"));if button(ui,tr("Assets"),false).clicked(){e.tree=Tree::Assets;}}return}
 if e.mode==Mode::Animate{if e.selected_keys.len()>1{title(ui,&format!("{} · {}",tr("Keyframes"),e.selected_keys.len()));note(ui,tr("Drag selected keys together."));if button(ui,tr("Delete keys"),false).clicked(){e.delete()}return}if let Some(k)=e.advanced_key{advanced_key(e,ui,k);return}if let Some(k)=e.key{key(e,ui,k);return}}
 match e.selection.clone(){Selection::Bone(id)=>bone(e,ui,id),Selection::Slot(id)=>slot(e,ui,ctx,id),Selection::Attachment(id)=>attachment(e,ui,id),Selection::Skin(id)=>skin(e,ui,id),Selection::Ik(id)=>ik(e,ui,id),Selection::Event(i)=>event(e,ui,i),Selection::None=>{title(ui,tr("No selection"));note(ui,tr("Select a bone, slot or attachment."));if button(ui,tr("Import image"),false).clicked(){e.import_images(ctx)}}}
}
fn hierarchy(e:&mut Editor,ui:&mut Ui,ctx:&Context){
 // Five small tabs with their names: what the figure is made of.
 let tabs=[(Tree::Bones,icons::BONE,tr("Bones"),tr("The skeleton, from the root outward")),(Tree::Slots,icons::SLOT,tr("Slots"),tr("The pictures on the figure, front to back")),(Tree::Skins,icons::LAYERS,tr("Skins"),tr("Other clothes for the same skeleton")),(Tree::Ik,icons::IK,tr("Rules"),tr("Constraints: feet that stay on the ground, things that follow")),(Tree::Assets,icons::IMAGE,tr("Images"),tr("All pictures of this project and their line to Smock"))];
 let t=theme();let (strip,_)=ui.allocate_exact_size(vec2(ui.available_width(),43.),egui::Sense::hover());let w=(strip.width()-30.)/tabs.len()as f32;
 for (i,(tree,ico,name,what)) in tabs.into_iter().enumerate(){
  let q=Rect::from_min_size(pos2(strip.left()+w*i as f32,strip.top()),vec2(w,43.));let resp=ui.interact(q,egui::Id::unique(("tree-tab",i)),egui::Sense::click());let on=e.tree==tree;
  let m=super::motion::hover(&resp,ui.style().animation_time==0.);
  if on{ui.painter().rect_filled(q.shrink(1.),9.,t.tile(ico.family()));}else if m.hover>0.{ui.painter().rect_filled(q.shrink(1.),9.,t.hover.gamma_multiply(m.hover));}
  ico.live(ui.painter(),&resp,pos2(q.center().x,q.top()+15.),18.,on,t.icon);
  let g=ui.painter().layout_no_wrap(name.into(),if on{bold(10.5)}else{font(10.5)},if on{t.text}else{t.dim});ui.painter().with_clip_rect(q).galley(pos2((q.center().x-g.size().x*0.5).max(q.left()+1.),q.bottom()-15.),g,t.text);
  resp.widget_info(||egui::WidgetInfo::selected(egui::Role::Tab,true,on,name));
  if resp.on_hover_text(what).clicked(){e.tree=tree;if tree==Tree::Ik{e.constraint_reveal=true;}}
 }
 {let mut ui=child(ui,"tree-add",Rect::from_min_max(pos2(strip.right()-28.,strip.top()+7.),pos2(strip.right(),strip.bottom())));let ui=&mut ui;
  {
   let add=ui.add_enabled_ui(!e.mix_open,|ui|icon(ui,icons::PLUS,false,27.,tr("Add"),"")).inner;
   if e.tree==Tree::Skins{popup(&add,190.,|ui|{
    if menu_row(ui,tr("New skin"),"",Some(icons::LAYERS)).clicked(){ui.close();let mut id=None;let n=format!("{} {}",tr("Skin"),e.project.scene.skins.len()+1);if e.edit(true,|p|{id=Some(p.add_skin(&n));Ok(())}){let id=id.unwrap();e.set_skin(Some(id.clone()));e.set_selection(Selection::Skin(id));}}
    if menu_row(ui,tr("New skin set"),"",Some(icons::MERGE)).clicked(){ui.close();let mut id=None;let n=format!("{} {}",tr("Skin set"),e.project.scene.skin_sets.len()+1);if e.edit(true,|p|{let key=p.id("skin-set");p.scene.skin_sets.push(ply::mixing::SkinSet{id:key.clone(),name:n,skins:vec![]});id=Some(key);Ok(())}){let id=id.unwrap();e.set_skin(Some(id.clone()));e.set_selection(Selection::Skin(id));}}
   });}
   else if e.tree==Tree::Ik{popup(&add,210.,|ui|{
    for (kind,name,ico) in [(0,tr("Two-bone IK"),icons::IK),(1,tr("Transform constraint"),icons::LINK),(2,tr("Path constraint"),icons::PATH),(3,tr("Clipping window"),icons::CLIP),(4,tr("Flexible IK"),icons::IK)]{if menu_row(ui,name,"",Some(ico)).clicked(){e.draft_upper=e.selected_bone();e.draft_lower=None;e.draft_target=None;e.dialog=Some(if kind==0{Dialog::Ik}else{Dialog::LiveConstraint(kind-1)});ui.close();}}
   });}
   else if e.tree==Tree::Bones{popup(&add,230.,|ui|{
    if menu_row(ui,tr("Draw a bone"),"B",Some(icons::BONE)).clicked(){ui.close();e.set_mode(Mode::Setup);e.set_tool(Tool::Bone);e.say(tr("Draw a bone on the canvas"),false);}
    rule(ui);
    if menu_row(ui,tr("Skeleton of a person"),"",Some(icons::FIGURE)).clicked(){ui.close();e.lay_skeleton(ply::templates::Template::Person);}
    if menu_row(ui,tr("Skeleton with four legs"),"",Some(icons::PET)).clicked(){ui.close();e.lay_skeleton(ply::templates::Template::Animal);}
    rule(ui);
    if menu_row(ui,tr("Tie loose pictures to bones"),"",Some(icons::LINK)).clicked(){ui.close();e.set_mode(Mode::Setup);e.tie_pictures();}
   });}
   else if add.clicked(){match e.tree{
    Tree::Bones=>{},
    Tree::Slots=>e.import_images(ctx),
    Tree::Skins=>{},
    Tree::Ik=>{e.draft_upper=e.selected_bone();e.draft_lower=None;e.draft_target=None;e.dialog=Some(Dialog::Ik);},
    Tree::Assets=>e.import_images(ctx),
   }}
  }
 }
 rule(ui);
 match e.tree{
 Tree::Bones=>{
  let n=e.project.scene.bones.len();let mut dep=vec![0usize;n];let mut hide=vec![false;n];let mut has_child=vec![false;n];
  for i in 0..n{if let Some(p)=e.rig.parent[i]{dep[i]=dep[p]+1;hide[i]=hide[p]||e.collapsed.contains(&e.project.scene.bones[p].id);has_child[p]=true;}}
  let visible:Vec<_>=(0..n).filter(|i|!hide[*i]).collect();
  egui::ScrollArea::vertical().id_salt("ply-bone-tree").scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysVisible).auto_shrink([false,false]).show_rows(ui,29.,visible.len(),|ui,range|{
   ui.spacing_mut().item_spacing.y=0.;
   for j in range{let i=visible[j];let b=e.project.scene.bones[i].clone();let selected=matches!(&e.selection,Selection::Bone(id)if *id==b.id);
    ui.horizontal(|ui|{ui.spacing_mut().item_spacing.x=2.;ui.add_space((dep[i]*11).min(70)as f32);
     if has_child[i]{let collapsed=e.collapsed.contains(&b.id);if icon(ui,if collapsed{icons::RIGHT}else{icons::DOWN},false,20.,tr("Expand / collapse"),"").clicked(){if !e.collapsed.insert(b.id.clone()){e.collapsed.remove(&b.id);}}}else{ui.add_space(20.)}
     if row(ui,&b.name,0.,selected,Some(icons::BONE),29.).clicked(){e.set_selection(Selection::Bone(b.id.clone()));}
    });
   }
  });
 }
 Tree::Slots=>{
  let order=e.pose.draw_order.clone();let n=order.len();
  egui::ScrollArea::vertical().id_salt("ply-slot-tree").scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysVisible).auto_shrink([false,false]).show_rows(ui,31.,n,|ui,range|{
   ui.spacing_mut().item_spacing.y=0.;for j in range{let i=order[n-1-j];let s=e.project.scene.slots[i].clone();let visible=e.pose.slots[i].visible;ui.horizontal(|ui|{if ui.add_enabled_ui(!e.mix_open,|ui|icon(ui,if visible{icons::EYE}else{icons::EYE_OFF},false,25.,tr("Toggle visibility"),"")).inner.clicked(){e.change_slot(&s.id,AdvancedValue::Visibility(!visible));}
    let selected=matches!(&e.selection,Selection::Slot(id)if *id==s.id);if row(ui,&s.name,0.,selected,Some(icons::SLOT),31.).clicked(){e.set_selection(Selection::Slot(s.id.clone()));}});}
  });
 }
  Tree::Assets=>{if !e.project.links.is_empty(){egui::ScrollArea::vertical().id_salt("ply-links").max_height(120.).show(ui,|ui|{title(ui,tr("Smock links"));let links=e.project.links.clone();for(i,l)in links.iter().enumerate(){ui.push_id(i,|ui|{let name=l.manifest.parent().and_then(|p|p.file_name()).and_then(|n|n.to_str()).unwrap_or("Smock");ui.horizontal(|ui|{glyph(ui,icons::LINK,tr("Smock links"));ui.add(egui::Label::new(name).truncate()).on_hover_text(l.manifest.display().to_string());});ui.horizontal(|ui|{if icon(ui,icons::SYNC,false,29.,tr("Look for a newer drawing"),"").clicked(){e.refresh_link(ctx,i)}if icon(ui,icons::FOLDER,false,29.,tr("Relink Smock source"),"").clicked(){e.relink_smock(ctx,i)}if l.source_project.is_some()&&icon(ui,icons::BRUSH,false,29.,tr("Edit in Smock"),"").clicked(){e.open_smock(i)}if icon(ui,icons::TRASH,false,29.,tr("Unlink, keep textures"),"").clicked(){e.unlink_smock(i)}});});}rule(ui);});}
    let n=e.project.scene.attachments.len();
    let reveal=if e.mesh_reveal_asset{e.selected_attachment().and_then(|id|e.project.scene.attachments.iter().position(|a|a.id==id))}else{None};
    let mut scroll=egui::ScrollArea::vertical().id_salt("ply-assets-virtual").auto_shrink([false,false]).scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysVisible);
    if let Some(i)=reveal{scroll=scroll.vertical_scroll_offset((i.saturating_sub(2)*32)as f32);e.mesh_reveal_asset=false;}
    scroll.show_rows(ui,30.,n,|ui,range|{ui.spacing_mut().item_spacing.y=2.;for i in range{
      let a=&e.project.scene.attachments[i];let(id,name,texture)=(a.id.clone(),a.name.clone(),a.texture.clone());let selected=matches!(&e.selection,Selection::Attachment(s)if *s==id);
      ui.horizontal(|ui|{let(r,_)=ui.allocate_exact_size(vec2(27.,27.),egui::Sense::hover());ui.painter().rect_filled(r,4.,theme().table);
       if let Some((_,texture))=e.textures.get(&texture){let dim=texture.resolution_vec2();let scale=(27./dim.x).min(27./dim.y);ui.painter().image(texture.id(),Rect::from_center_size(r.center(),dim*scale),Rect::from_min_max(pos2(0.,0.),pos2(1.,1.)),egui::Color32::WHITE);}else{icons::IMAGE.paint(ui.painter(),r.center(),12.,false,theme().icon);}
       if row(ui,&name,0.,selected,None,30.).clicked(){e.set_selection(Selection::Attachment(id));}
      });
    }});
  },
 _=>{egui::ScrollArea::vertical().id_salt("ply-other-tree").scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysVisible).auto_shrink([false,false]).show(ui,|ui|match e.tree{
  Tree::Skins=>{let skins=e.project.scene.skins.clone();for s in skins{let selected=e.skin.as_ref()==Some(&s.id);if row(ui,&s.name,0.,selected,Some(icons::LAYERS),30.).clicked(){e.set_skin(Some(s.id.clone()));e.set_selection(Selection::Skin(s.id));}}
    if !e.project.scene.skin_sets.is_empty(){rule(ui);title(ui,tr("Skin sets"));let sets=e.project.scene.skin_sets.clone();for s in sets{let selected=e.skin.as_ref()==Some(&s.id);if row(ui,&s.name,0.,selected,Some(icons::MERGE),30.).clicked(){e.set_skin(Some(s.id.clone()));e.set_selection(Selection::Skin(s.id));}}}},
  Tree::Ik=>{let items:Vec<_>=e.project.scene.constraints.iter().map(|c|(&c.id,&c.name,icons::IK)).chain(e.project.scene.live_ik.iter().map(|c|(&c.id,&c.name,icons::IK))).chain(e.project.scene.transform_constraints.iter().map(|c|(&c.id,&c.name,icons::LINK))).chain(e.project.scene.path_constraints.iter().map(|c|(&c.id,&c.name,icons::PATH))).chain(e.project.scene.clipping.iter().map(|c|(&c.id,&c.name,icons::CLIP))).chain(e.project.scene.imported_rig.iter().flat_map(|r|r.ik.iter()).map(|c|(&c.id,&c.id,icons::IK))).map(|(i,n,ico)|(i.clone(),n.clone(),ico)).collect();for (id,name,ico) in items{let selected=matches!(&e.selection,Selection::Ik(i)if *i==id);let resp=row(ui,&name,0.,selected,Some(ico),30.);if selected&&e.constraint_reveal{resp.scroll_to_me(Some(egui::Align::Center));e.constraint_reveal=false;}if resp.clicked(){e.set_selection(Selection::Ik(id));e.constraint_point=0;e.constraint_follower=0;e.constraint_weight_bone=None;}}},

  _=>{}
 });}
 }
}

#[cfg(test)]mod tests {
 use super::*;
 #[test]fn numeric_weight_splits_implicit_slot_without_moving_art(){
  let mut p=crate::ui::course::File::Finished(crate::ui::course::cast::Cast::SlimeStiff).project().unwrap();
  let id=p.scene.attachments[0].id.clone();let slot=p.scene.slot(&p.scene.attachments[0].slot).unwrap().bone.clone();
  let other=p.scene.bones.iter().find(|b|b.name=="Middle").unwrap().id.clone();
  p.scene.attachments[0].mesh=Some(grid_mesh(p.scene.attachments[0].width,p.scene.attachments[0].height,6,3).unwrap());
  let rig=p.scene.validate().unwrap();let pose=rig.evaluate(&p.scene,None,0.,false);let a=p.scene.attachment(&id).unwrap();let world=pose.slot_transform(&rig,p.scene.slot(&a.slot).unwrap(),a).unwrap();let before=mesh_pos(&a.mesh.as_ref().unwrap().vertices[8],world,&rig,&pose);
  weights_for_vertex(&mut p,&id,8,&other,0.25).unwrap();let v=&p.scene.attachment(&id).unwrap().mesh.as_ref().unwrap().vertices[8];
  assert_eq!(v.weights.len(),2);assert!((v.weights.iter().find(|w|w.bone==slot).unwrap().weight-0.75).abs()<1e-6);assert!((v.weights.iter().find(|w|w.bone==other).unwrap().weight-0.25).abs()<1e-6);assert!(mesh_pos(v,world,&rig,&pose).distance(before)<1e-4);
  weights_for_vertex(&mut p,&id,8,&other,0.).unwrap();let v=&p.scene.attachment(&id).unwrap().mesh.as_ref().unwrap().vertices[8];assert_eq!(v.weights.len(),1);assert_eq!(v.weights[0].bone,slot);assert!(mesh_pos(v,world,&rig,&pose).distance(before)<1e-4);p.validate().unwrap();
 }
}

fn live_constraint_edit(e:&mut Editor,ui:&Ui,clip:bool,op:impl FnOnce(&mut Project)->Result<()>){
 if ui.ctx().dragged_id().is_some()&&ui.input(|i|i.pointer.primary_down()){
  e.begin_gesture();
  let old_clip=clip.then(||e.project.scene.clipping.clone());
  if let Err(err)=op(&mut e.project){e.cancel_gesture(err);return}
  if let Some(old)=old_clip{if e.project.scene.clipping.iter().any(|c|ply::mesh_edit::triangulate_outline(&c.polygon.iter().map(|&q|GVec::from_array(q)).collect::<Vec<_>>()).is_err()){e.project.scene.clipping=old;return}e.draw.rebuild_clips(&e.project.scene,&e.rig);}
  e.pose_dirty=true;
 }else{e.edit(true,op);}
}
fn live_constraint(e:&mut Editor,ui:&mut Ui,id:&str)->bool{
 let bones:Vec<_>=e.project.scene.bones.iter().map(|b|(b.id.clone(),b.name.clone())).collect();
 let slot_choices:Vec<_>=e.project.scene.slots.iter().map(|s|(s.id.clone(),s.name.clone())).collect();
 if let Some(mut c)=e.project.scene.live_ik.iter().find(|c|c.id==id).cloned(){
  title(ui,tr("Flexible IK"));
  ui.add_enabled_ui(e.mode==Mode::Setup,|ui|{
   let mut changed=text_field(ui,tr("Name"),&mut c.name).changed();
   note(ui,tr("Upper"));changed|=combo(ui,"live-ik-upper",&mut c.upper,&bones,ui.available_width());
   let mut lower=vec![(None,tr("Single-bone IK").to_owned())];lower.extend(e.project.scene.bones.iter().filter(|b|b.parent.as_deref()==Some(&c.upper)).map(|b|(Some(b.id.clone()),b.name.clone())));
   note(ui,tr("Lower (optional)"));changed|=combo(ui,"live-ik-lower",&mut c.lower,&lower,ui.available_width());
   note(ui,tr("Target"));changed|=combo(ui,"live-ik-target",&mut c.target,&bones,ui.available_width());
   changed|=number(ui,tr("Mix"),&mut c.mix,0.,1.,0.01).changed();
   if c.lower.is_some(){if let Some(right)=segment(ui,tr("Bend −"),tr("Bend +"),c.bend>0){c.bend=if right{1}else{-1};changed=true}}
   changed|=ui.checkbox(&mut c.stretch,tr("Stretch to target")).changed();
   if c.stretch{changed|=number(ui,tr("Max stretch"),&mut c.max_stretch,1.,4.,0.01).changed();}
   if changed{live_constraint_edit(e,ui,false,|p|{*p.scene.live_ik.iter_mut().find(|c|c.id==id).ok_or("Missing constraint")?=c;Ok(())});}
   if button(ui,tr("Delete constraint"),false).clicked(){e.delete()}
  });return true
 }
 if let Some(mut c)=e.project.scene.transform_constraints.iter().find(|c|c.id==id).cloned(){
  title(ui,tr("Transform constraint"));
  ui.add_enabled_ui(e.mode==Mode::Setup,|ui|{
   let mut changed=text_field(ui,tr("Name"),&mut c.name).changed();
   note(ui,tr("Driven bone"));changed|=combo(ui,"transform-driven",&mut c.bone,&bones,ui.available_width());
   note(ui,tr("Target"));changed|=combo(ui,"transform-target",&mut c.target,&bones,ui.available_width());
   for (label,field) in [(tr("Translation mix"),&mut c.translate_mix),(tr("Rotation mix"),&mut c.rotate_mix),(tr("Scale mix"),&mut c.scale_mix)]{changed|=number(ui,label,field,0.,1.,0.01).changed();}
   note(ui,tr("Offset"));for (property,value,r) in compact_transform(ui,c.offset){if r.changed(){c.offset.set(property,value);changed=true}}
   if changed{live_constraint_edit(e,ui,false,|p|{*p.scene.transform_constraints.iter_mut().find(|c|c.id==id).ok_or("Missing constraint")?=c;Ok(())});}
   if button(ui,tr("Delete constraint"),false).clicked(){e.delete()}
  });return true
 }
 if let Some(mut c)=e.project.scene.path_constraints.iter().find(|c|c.id==id).cloned(){
  title(ui,tr("Path constraint"));note(ui,tr("Drag the path points on the canvas in Setup."));
  ui.add_enabled_ui(e.mode==Mode::Setup,|ui|{
   let mut changed=text_field(ui,tr("Name"),&mut c.name).changed();
   let follower_ids:Vec<_>=c.followers.iter().filter_map(|f|e.rig.by_id.get(&f.bone).copied()).collect();
   let anchor_choices:Vec<_>=bones.iter().filter(|(id,_)|e.rig.by_id.get(id).is_some_and(|&i|!follower_ids.iter().any(|&f|f==i||e.rig.is_descendant(i,f)))).cloned().collect();
   let mut closed=c.closed;if ui.checkbox(&mut closed,tr("Closed path")).changed(){c.closed=closed;if closed{let first=c.points[0].clone();*c.points.last_mut().unwrap()=first;}changed=true}
   let mut choices=vec![(None,tr("No driver").to_owned())];choices.extend(bones.iter().map(|(id,name)|(Some(id.clone()),name.clone())));
   note(ui,tr("Position driver (optional)"));changed|=combo(ui,"path-driver",&mut c.driver,&choices,ui.available_width());
   changed|=number(ui,tr("Path position"),&mut c.position,-1000.,1000.,0.005).changed();
   changed|=number(ui,tr("Translation mix"),&mut c.translate_mix,0.,1.,0.01).changed();changed|=number(ui,tr("Rotation mix"),&mut c.rotate_mix,0.,1.,0.01).changed();
   rule(ui);title(ui,tr("Control points"));let max=c.points.len()-1-usize::from(c.closed);
   e.constraint_point=e.constraint_point.min(max);let points:Vec<_>=(0..=max).map(|i|(i,format!("{} {}",if i%3==0{tr("Anchor")}else{tr("Handle")},i+1))).collect();
   if combo(ui,"control-point",&mut e.constraint_point,&points,ui.available_width()){e.constraint_weight_bone=None;}let point=&mut c.points[e.constraint_point];
   if point.weights.is_empty(){note(ui,tr("Path anchor"));changed|=combo(ui,"point-bone",&mut point.bone,&anchor_choices,ui.available_width());
    changed|=number(ui,"X",&mut point.x,-100000.,100000.,0.5).changed();changed|=number(ui,"Y",&mut point.y,-100000.,100000.,0.5).changed();
   }else{
    // Weighted controls are positioned in setup world coordinates; edits
    // translate every bone-local influence rather than only fallback x/y.
    if let Some(world)=point.world(&e.rig,&e.pose){let mut x=world.x;let mut y=world.y;
     let moved=number(ui,"X",&mut x,-100000.,100000.,0.5).changed()|number(ui,"Y",&mut y,-100000.,100000.,0.5).changed();
     if moved{if let Ok(next)=point.moved(&e.rig,&e.pose,GVec::new(x,y)-world){*point=next;changed=true}}
    }
   }
   rule(ui);title(ui,tr("Path influences"));
   if point.weights.is_empty(){note(ui,&format!("{} · 100%",e.project.scene.bone(&point.bone).map(|b|b.name.as_str()).unwrap_or(&point.bone)));}
   else{for w in &point.weights{ui.horizontal(|ui|{ui.add(egui::Label::new(e.project.scene.bone(&w.bone).map(|b|b.name.as_str()).unwrap_or(&w.bone)).truncate());ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui|{ui.label(format!("{:.0}%",w.weight*100.));});});}}
   let mut opts=vec![(None,tr("Choose bone").to_string())];opts.extend(anchor_choices.iter().map(|(id,name)|(Some(id.clone()),name.clone())));
   if combo(ui,"path-influence-bone",&mut e.constraint_weight_bone,&opts,ui.available_width()){
    if let Some(b)=e.constraint_weight_bone.as_ref(){e.constraint_weight_value=point.weights.iter().find(|w|w.bone==*b).map_or(if point.weights.is_empty()&&point.bone==*b{1.}else{0.5},|w|w.weight);}
   }
   number(ui,tr("Weight"),&mut e.constraint_weight_value,0.,1.,0.01);
   ui.add_enabled_ui(e.constraint_weight_bone.is_some(),|ui|{if button(ui,tr("Set normalized weight"),false).clicked(){if let Some(b)=&e.constraint_weight_bone{match point.with_weight(&e.rig,&e.pose,b,e.constraint_weight_value){Ok(next)=>{*point=next;changed=true},Err(err)=>e.say(err,true)}}}});
   if c.closed{let point=c.points[0].clone();*c.points.last_mut().unwrap()=point;}
   ui.vertical(|ui|{
    if button(ui,tr("Add segment"),false).clicked()&&c.points.len()<ply::constraints::MAX_PATH_POINTS-3{let last=c.points.last().unwrap().clone();let end=if c.closed{c.points.pop().unwrap()}else{last.clone()};if c.closed{let previous=c.points.last().unwrap().clone();c.points.extend([ply::constraints::PathPoint::at(previous.bone.clone(),previous.x+25.,previous.y),ply::constraints::PathPoint::at(previous.bone.clone(),previous.x+50.,previous.y+25.),ply::constraints::PathPoint::at(previous.bone,previous.x+75.,previous.y+25.),end]);}else{for d in [30.,60.,90.]{c.points.push(ply::constraints::PathPoint::at(last.bone.clone(),last.x+d,last.y));}}changed=true;}
    if c.points.len()>4&&button(ui,tr("Remove last segment"),false).clicked(){c.points.truncate(c.points.len()-3);if c.closed{let first=c.points[0].clone();*c.points.last_mut().unwrap()=first;}changed=true;}
   });
   rule(ui);title(ui,tr("Followers"));e.constraint_follower=e.constraint_follower.min(c.followers.len()-1);
   let followers:Vec<_>=c.followers.iter().enumerate().map(|(i,f)|(i,bones.iter().find(|(id,_)|id==&f.bone).map(|(_,n)|n.clone()).unwrap_or_else(||f.bone.clone()))).collect();
   combo(ui,"path-follower",&mut e.constraint_follower,&followers,ui.available_width());
   let f=&mut c.followers[e.constraint_follower];note(ui,tr("Follower"));changed|=combo(ui,"path-follower-bone",&mut f.bone,&bones,ui.available_width());changed|=number(ui,tr("Path position"),&mut f.position,-1000.,1000.,0.005).changed();
   let mut angle=f.rotation_offset.to_degrees();if number(ui,tr("Rotation offset (°)"),&mut angle,-36000.,36000.,0.5).changed(){f.rotation_offset=angle.to_radians();changed=true}
   ui.vertical(|ui|{
    if button(ui,tr("Add follower"),false).clicked(){
     let compatible=|id:&str|{let i=e.rig.by_id[id];let depends=|other:&str|e.rig.by_id.get(other).is_some_and(|&j|i==j||e.rig.is_descendant(j,i));
      !c.followers.iter().any(|f|depends(&f.bone)||e.rig.is_descendant(i,e.rig.by_id[&f.bone]))&&!c.points.iter().any(|p|depends(&p.bone)||p.weights.iter().any(|w|depends(&w.bone)))&&!c.driver.as_ref().is_some_and(|b|depends(b))};
     // The next one is most likely a relative of the last: Wagon 1, then Wagon 2.
     let last=c.followers.last().and_then(|f|e.project.scene.bone(&f.bone));
     let alike=|id:&str|e.project.scene.bone(id).zip(last).map_or(0,|(b,l)|b.name.chars().zip(l.name.chars()).take_while(|(x,y)|x==y).count()*2+usize::from(b.parent==l.parent));
     if let Some((bone,_))=bones.iter().filter(|(id,_)|compatible(id)).min_by_key(|(id,_)|std::cmp::Reverse(alike(id))){c.followers.push(ply::constraints::PathFollower{bone:bone.clone(),position:0.5,rotation_offset:0.});e.constraint_follower=c.followers.len()-1;changed=true}else{e.say(tr("No independent follower bone is available."),true)}
    }
    if c.followers.len()>1&&button(ui,tr("Remove"),false).clicked(){c.followers.remove(e.constraint_follower);e.constraint_follower=0;changed=true}
   });
   if changed{live_constraint_edit(e,ui,false,|p|{*p.scene.path_constraints.iter_mut().find(|c|c.id==id).ok_or("Missing constraint")?=c;Ok(())});}
   if button(ui,tr("Delete constraint"),false).clicked(){e.delete()}
  });return true
 }
 if let Some(mut c)=e.project.scene.clipping.iter().find(|c|c.id==id).cloned(){
  title(ui,tr("Clipping window"));note(ui,tr("Drag polygon vertices in Setup. Only the selected slot range is masked."));
  ui.add_enabled_ui(e.mode==Mode::Setup,|ui|{
   let mut changed=text_field(ui,tr("Name"),&mut c.name).changed();
   note(ui,tr("Mask bone"));changed|=combo(ui,"clip-bone",&mut c.bone,&bones,ui.available_width());
   note(ui,tr("First slot"));changed|=combo(ui,"clip-start",&mut c.start_slot,&slot_choices,ui.available_width());note(ui,tr("Last slot"));changed|=combo(ui,"clip-end",&mut c.end_slot,&slot_choices,ui.available_width());
   e.constraint_point=e.constraint_point.min(c.polygon.len()-1);
   let points:Vec<_>=(0..c.polygon.len()).map(|i|(i,format!("{} {}",tr("Vertex"),i+1))).collect();combo(ui,"clip-point",&mut e.constraint_point,&points,ui.available_width());
   let point=&mut c.polygon[e.constraint_point];changed|=number(ui,"X",&mut point[0],-100000.,100000.,0.5).changed();changed|=number(ui,"Y",&mut point[1],-100000.,100000.,0.5).changed();
   ui.vertical(|ui|{
    if c.polygon.len()<64&&button(ui,tr("Insert vertex"),false).clicked(){let i=e.constraint_point;let a=GVec::from_array(c.polygon[i]);let b=GVec::from_array(c.polygon[(i+1)%c.polygon.len()]);let delta=b-a;let n=GVec::new(-delta.y,delta.x).normalize_or_zero();c.polygon.insert(i+1,((a+b)*0.5+n*4.).to_array());e.constraint_point=i+1;changed=true;}
    if c.polygon.len()>3&&button(ui,tr("Remove vertex"),false).clicked(){c.polygon.remove(e.constraint_point);e.constraint_point=0;changed=true;}
   });
   if changed{live_constraint_edit(e,ui,true,|p|{*p.scene.clipping.iter_mut().find(|c|c.id==id).ok_or("Missing clip window")?=c;Ok(())});}
   if button(ui,tr("Delete constraint"),false).clicked(){e.delete()}
  });return true
 }
 false
}
