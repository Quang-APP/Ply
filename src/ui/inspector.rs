use ply::{model::*,document::Project};
use super::{editor::{Editor,Mode,Selection,Tree,Tool,Dialog,KeySelect},icons,i18n::tr,theme::*,widgets::*};
use egui::{Context,Rect,Stroke,Ui,pos2,vec2};
use glam::Vec2 as GVec;

pub fn show(e:&mut Editor,ui:&mut Ui,r:Rect,ctx:&Context){
 let h=r.height();let mid=r.top()+(h*e.inspector_split).clamp(90.,(h-90.).max(90.));
 let a=Rect::from_min_max(r.min,pos2(r.right(),mid-4.));let b=Rect::from_min_max(pos2(r.left(),mid+4.),r.max);
 {let mut p=child(ui,"props",a);title(&mut p,tr("Properties"));rule(&mut p);egui::ScrollArea::vertical().id_salt("ply-properties-scroll").auto_shrink([false,false]).show(&mut p,|ui|properties(e,ui,ctx));}
 let grip=Rect::from_min_max(pos2(r.left(),mid-3.),pos2(r.right(),mid+3.));let response=ui.interact(grip,egui::Id::unique("ply-inspector-split"),egui::Sense::drag());ui.painter().hline(grip.x_range(),grip.center().y,Stroke::new(if response.hovered(){2.}else{1.},theme().line));if response.dragged(){e.inspector_split=(e.inspector_split+response.drag_delta().y/h.max(1.)).clamp(0.30,0.70)}if response.double_clicked(){e.inspector_split=0.55}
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
  let mut name=b.name.clone();let r=ui.add(egui::TextEdit::singleline(&mut name).desired_width(ui.available_width()).hint_text(tr("Name")));if r.changed(){e.edit(false,|p|{p.scene.bones.iter_mut().find(|b|b.id==id).unwrap().name=name;Ok(())});}
  let mut parent=b.parent.clone();let bi=e.rig.by_id[&id];let mut opts=vec![(None,tr("No parent").into())];opts.extend(e.project.scene.bones.iter().enumerate().filter(|(i,_)|*i!=bi&&!e.rig.is_descendant(*i,bi)).map(|(_,b)|(Some(b.id.clone()),b.name.clone())));
  ui.horizontal(|ui|{glyph(ui,icons::LINK,tr("Parent"));if combo(ui,"bone-parent",&mut parent,&opts,ui.available_width()){e.edit(true,|p|p.reparent(&id,parent));}});
  let mut len=b.length;let r=ui.horizontal(|ui|{glyph(ui,icons::BONE,tr("Length"));ui.label(egui::RichText::new(tr("Length")).color(theme().dim).font(font(12.)));ui.add_sized([ui.available_width(),25.],egui::DragValue::new(&mut len).range(0.0..=100000.0).speed(0.5).max_decimals(2))}).inner;edit_result(e,&r,false,|p|{p.scene.bones.iter_mut().find(|b|b.id==id).unwrap().length=len;Ok(())});rule(ui);
 }
 title(ui,if e.mode==Mode::Animate{tr("Pose")}else{tr("Rest transform")});
 let mut t=e.bone_transform(&id).unwrap_or(b.rest);
 for (prop,v,r) in compact_transform(ui,t){
  if r.changed(){e.begin_gesture();t.set(prop,v);e.set_bone_transform(&id,t,&[prop]);if !r.dragged()&&!r.drag_started(){e.finish_gesture();}}
 }
}
fn slot(e:&mut Editor,ui:&mut Ui,ctx:&Context,id:Id){
 let Some(s)=e.project.scene.slot(&id).cloned()else{return};
 ui.horizontal(|ui|{glyph(ui,icons::SLOT,tr("Slot"));title(ui,&s.name);ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui|{if e.mode==Mode::Setup&&icon(ui,icons::TRASH,false,24.,tr("Delete slot"),"Delete").clicked(){e.delete();}
 if icon(ui,if s.visible{icons::EYE}else{icons::EYE_OFF},false,24.,tr("Toggle visibility"),"").clicked(){let visible=!s.visible;e.edit(false,|p|{p.scene.slots.iter_mut().find(|s|s.id==id).unwrap().visible=visible;Ok(())});}});});
 let mut color=s.color;ui.horizontal(|ui|{glyph(ui,icons::PALETTE,tr("Tint"));if ui.color_edit_button_rgba_unmultiplied(&mut color).changed(){e.edit(false,|p|{p.scene.slots.iter_mut().find(|s|s.id==id).unwrap().color=color;Ok(())});}});
 if e.mode==Mode::Animate{note(ui,tr("Slot bindings are edited in Setup."));return}
 let mut name=s.name.clone();let r=text_field(ui,tr("Name"),&mut name);if r.changed(){e.edit(false,|p|{p.scene.slots.iter_mut().find(|s|s.id==id).unwrap().name=name;Ok(())});}
 let mut bone=s.bone.clone();let opts:Vec<_>=e.project.scene.bones.iter().map(|b|(b.id.clone(),b.name.clone())).collect();ui.horizontal(|ui|{glyph(ui,icons::BONE,tr("Bind to bone"));if combo(ui,"slot-bone",&mut bone,&opts,ui.available_width()){e.edit(true,|p|p.rebind_slot(&id,&bone));}});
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
fn mesh_pos(v:&Vertex,world:glam::Affine2,rig:&RigMap,pose:&Pose)->GVec{if v.weights.is_empty(){world.transform_point2(GVec::new(v.x,v.y))}else{v.weights.iter().map(|w|pose.world[rig.by_id[&w.bone]].transform_point2(GVec::new(w.x,w.y))*w.weight).sum()}}
fn weights_for_vertex(project:&mut Project,aid:&str,vertex:usize,bone:&str,value:f32)->Result<()>{
 let rig=project.scene.validate()?;let pose=rig.evaluate(&project.scene,None,0.,false);
 let ai=project.scene.attachments.iter().position(|a|a.id==aid).ok_or("Missing attachment")?;
 let a=&project.scene.attachments[ai];let slot=project.scene.slot(&a.slot).ok_or("Missing slot")?;let world=pose.slot_transform(&rig,slot,a).ok_or("Missing bone")?;
 let vert=a.mesh.as_ref().and_then(|m|m.vertices.get(vertex)).ok_or("Missing vertex")?;
 let mut weights:Vec<_>=vert.weights.iter().filter(|w|w.bone!=bone).map(|w|(w.bone.clone(),w.weight)).collect();
 let sum:f32=weights.iter().map(|(_,w)|*w).sum();let value=value.clamp(0.,1.);
 if value>0.&&weights.is_empty(){weights.push((bone.into(),1.));}else{
  if sum>0.{for (_,w)in &mut weights{*w=*w/sum*(1.-value);}}if value>0.{weights.push((bone.into(),value));}weights.retain(|(_,w)|*w>0.);
 }
 let v=&mut project.scene.attachments[ai].mesh.as_mut().unwrap().vertices[vertex];bind_vertex(v,world,&rig,&pose,&weights)
}
fn auto_weights(p:&mut Project,aid:&str,only_slot:bool)->Result<()>{
 let rig=p.scene.validate()?;let pose=rig.evaluate(&p.scene,None,0.,false);let ai=p.scene.attachments.iter().position(|a|a.id==aid).ok_or("Missing attachment")?;
 let a=&p.scene.attachments[ai];let s=p.scene.slot(&a.slot).unwrap();let world=pose.slot_transform(&rig,s,a).unwrap();let slot_bone=s.bone.clone();
 let mut mesh=a.mesh.clone().ok_or("Create a mesh first")?;
 let exclude:std::collections::HashSet<_>=p.scene.constraints.iter().map(|c|c.target.clone()).collect();
 for v in &mut mesh.vertices{
  let pt=mesh_pos(v,world,&rig,&pose);
  let mut nearest=vec![];for (i,b)in p.scene.bones.iter().enumerate(){if b.length<=0.||exclude.contains(&b.id){continue}let a=pose.world[i].translation;let z=pose.world[i].transform_point2(GVec::new(b.length,0.));let delta=z-a;let u=((pt-a).dot(delta)/delta.length_squared().max(0.0001)).clamp(0.,1.);nearest.push((pt.distance(a+delta*u),b.id.clone()));}
  nearest.sort_by(|a,b|a.0.total_cmp(&b.0));
  let weights=if only_slot||nearest.is_empty(){vec![(slot_bone.clone(),1.)]}else{nearest.into_iter().take(2).map(|(d,id)|(id,1./(d*d+12.))).collect()};
  bind_vertex(v,world,&rig,&pose,&weights)?;
 }
 p.scene.attachments[ai].mesh=Some(mesh);Ok(())
}
fn attachment(e:&mut Editor,ui:&mut Ui,id:Id){
 let Some(a)=e.project.scene.attachment(&id).cloned()else{return};title(ui,&a.name);note(ui,&format!("{} × {}",a.width,a.height));
 if e.mode==Mode::Animate{note(ui,tr("Attachment geometry is edited in Setup."));return}
 let mut name=a.name.clone();let r=text_field(ui,tr("Name"),&mut name);if r.changed(){e.edit(false,|p|{p.scene.attachments.iter_mut().find(|a|a.id==id).unwrap().name=name;Ok(())});}
 let mut t=a.transform;for(prop,v,r)in compact_transform(ui,t){if r.changed(){t.set(prop,v);edit_result(e,&r,false,|p|{p.scene.attachments.iter_mut().find(|a|a.id==id).unwrap().transform=t;Ok(())});}}
 rule(ui);title(ui,tr("Mesh"));
 if let Some(m)=&a.mesh{note(ui,&format!("{} {} · {} {}",m.vertices.len(),tr("vertices"),m.triangles.len()/3,tr("triangles")));
  ui.horizontal(|ui|{if icon(ui,icons::WEIGHT,false,30.,tr("Auto weight"),"").on_hover_text(tr("Bind vertices to the nearest two bones")).clicked(){e.edit(true,|p|auto_weights(p,&id,false));}if icon(ui,icons::LINK,false,30.,tr("Bind to slot"),"").clicked(){e.edit(true,|p|auto_weights(p,&id,true));}if icon(ui,icons::MESH,e.tool==Tool::Mesh,30.,tr("Edit vertices"),"M").clicked(){e.tool=Tool::Mesh}
 if icon(ui,icons::TRASH,false,30.,tr("Remove mesh"),"").clicked(){e.edit(true,|p|{p.scene.attachments.iter_mut().find(|a|a.id==id).unwrap().mesh=None;Ok(())});e.selected_vertex=None;}});
  if let Some(i)=e.selected_vertex.filter(|i|*i<m.vertices.len()){
   let v=&m.vertices[i];rule(ui);title(ui,&format!("{} {}",tr("Vertex"),i));note(ui,&format!("UV {:.3}, {:.3}",v.u,v.v));
   if v.weights.is_empty(){note(ui,tr("Unweighted · follows attachment"))}else{for w in &v.weights{let n=e.project.scene.bone(&w.bone).map(|b|b.name.as_str()).unwrap_or(&w.bone);ui.label(format!("{n}: {:.1}%",w.weight*100.));}}
   let opts:Vec<_>=e.project.scene.bones.iter().map(|b|(Some(b.id.clone()),b.name.clone())).collect();if e.weight_bone.is_none(){e.weight_bone=opts.first().map(|x|x.0.clone()).flatten();}
   note(ui,tr("Weight bone"));combo(ui,"vertex-weight-bone",&mut e.weight_bone,&opts,ui.available_width());
   ui.add(egui::Slider::new(&mut e.weight_value,0.0..=1.).text(tr("Weight")).show_value(true));
   if button(ui,tr("Set normalized weight"),true).clicked(){if let Some(b)=e.weight_bone.clone(){let w=e.weight_value;e.edit(true,|p|weights_for_vertex(p,&id,i,&b,w));}}
  }
 }else{
  ui.horizontal(|ui|{ui.label(tr("Columns"));ui.add(egui::DragValue::new(&mut e.mesh_cols).range(1..=32));ui.label(tr("Rows"));ui.add(egui::DragValue::new(&mut e.mesh_rows).range(1..=32));});
  if button(ui,tr("Create grid mesh"),true).clicked(){let (c,r)=(e.mesh_cols,e.mesh_rows);e.edit(true,|p|{let a=p.scene.attachments.iter_mut().find(|a|a.id==id).unwrap();a.mesh=Some(grid_mesh(a.width,a.height,c,r)?);Ok(())});e.tool=Tool::Mesh;}
 }
 if icon(ui,icons::SLOT,false,30.,tr("Select slot"),"").clicked(){e.set_selection(Selection::Slot(a.slot));}
}
fn skin(e:&mut Editor,ui:&mut Ui,id:Id){
 let Some(s)=e.project.scene.skins.iter().find(|s|s.id==id).cloned()else{return};title(ui,&s.name);
 let mut name=s.name.clone();if text_field(ui,tr("Name"),&mut name).changed(){e.edit(false,|p|{p.scene.skins.iter_mut().find(|s|s.id==id).unwrap().name=name;Ok(())});}
 if button(ui,tr("Activate skin"),e.skin.as_deref()==Some(&id)).clicked(){e.set_skin(Some(id.clone()));}
 if button(ui,tr("Set default skin"),e.project.scene.default_skin.as_deref()==Some(&id)).clicked(){e.edit(true,|p|{p.scene.default_skin=Some(id.clone());Ok(())});}
 rule(ui);title(ui,tr("Attachment overrides"));let slots=e.project.scene.slots.clone();
 for slot in slots{
  let mut selected=s.slots.get(&slot.id).cloned();
  let mut choices=vec![(None,tr("Use base attachment").into())];choices.extend(e.project.scene.attachments.iter().filter(|a|a.slot==slot.id).map(|a|(Some(a.id.clone()),a.name.clone())));
  ui.push_id(&slot.id,|ui|{note(ui,&slot.name);if combo(ui,"skin-slot",&mut selected,&choices,ui.available_width()){e.edit(true,|p|{let s=p.scene.skins.iter_mut().find(|s|s.id==id).unwrap();if let Some(a)=selected{s.slots.insert(slot.id.clone(),a);}else{s.slots.remove(&slot.id);}Ok(())});}});
 }
 if button(ui,tr("Delete skin"),false).clicked(){e.delete()}
}
fn ik(e:&mut Editor,ui:&mut Ui,id:Id){
 let Some(c)=e.project.scene.constraints.iter().find(|c|c.id==id).cloned()else{return};title(ui,&c.name);
 for (label,id)in [(tr("Upper"),&c.upper),(tr("Lower"),&c.lower),(tr("Target"),&c.target)]{note(ui,&format!("{label}: {}",e.project.scene.bone(id).map(|b|b.name.as_str()).unwrap_or(id)))}
 let mut mix=c.mix;let r=ui.add(egui::Slider::new(&mut mix,0.0..=1.0).text(tr("Mix")));edit_result(e,&r,false,|p|{p.scene.constraints.iter_mut().find(|c|c.id==id).unwrap().mix=mix;Ok(())});
 if let Some(right)=segment(ui,tr("Bend −"),tr("Bend +"),c.bend>0){e.edit(false,|p|{p.scene.constraints.iter_mut().find(|c|c.id==id).unwrap().bend=if right{1}else{-1};Ok(())});}
 if button(ui,tr("Delete IK"),false).clicked(){e.delete()}
}
fn key(e:&mut Editor,ui:&mut Ui,k:KeySelect){
 let Some(aid)=e.anim.clone()else{return};let Some(a)=e.current_animation()else{return};let Some(track)=a.tracks.get(k.track).cloned()else{return};let Some(mut value)=track.keys.get(k.key).cloned()else{return};let dur=a.duration;
 title(ui,&format!("{} · {}",tr("Keyframe"),match track.property {Property::X=>"X",Property::Y=>"Y",Property::Rotation=>tr("Rotation"),Property::ScaleX=>tr("Scale X"),Property::ScaleY=>tr("Scale Y")}));note(ui,e.project.scene.bone(&track.bone).map(|b|b.name.as_str()).unwrap_or(&track.bone));
 let mut t=value.time;let r=number(ui,tr("Time (s)"),&mut t,0.,dur,0.01);if r.changed(){let mut new=None;if e.edit(false,|p|{new=Some(p.scene.animation_mut(&aid).unwrap().move_key(k.track,k.key,t)?);Ok(())}){e.key=new.map(|key|KeySelect{track:k.track,key});e.set_time(t);}return}
 let rotation=track.property==Property::Rotation;let mut v=if rotation{value.value.to_degrees()}else{value.value};
 let r=number(ui,tr("Value"),&mut v,-100000.,100000.,0.1);if r.changed(){value.value=if rotation{v.to_radians()}else{v};let val=value.clone();edit_result(e,&r,false,|p|{p.scene.animation_mut(&aid).unwrap().tracks[k.track].keys[k.key]=val;Ok(())});}
 let opts=vec![(Interpolation::Linear,tr("Linear").into()),(Interpolation::Step,tr("Step").into()),(Interpolation::Bezier,tr("Bezier").into())];let mut interp=value.interpolation;
 note(ui,tr("Interpolation"));if combo(ui,"key-interpolation",&mut interp,&opts,ui.available_width()){value.interpolation=interp;let val=value.clone();e.edit(false,|p|{p.scene.animation_mut(&aid).unwrap().tracks[k.track].keys[k.key]=val;Ok(())});}
 if interp==Interpolation::Bezier{for (i,label)in ["X1","Y1","X2","Y2"].into_iter().enumerate(){let mut v=value.curve[i];let r=number(ui,label,&mut v,0.,1.,0.005);if r.changed(){value.curve[i]=v;let val=value.clone();edit_result(e,&r,false,|p|{p.scene.animation_mut(&aid).unwrap().tracks[k.track].keys[k.key]=val;Ok(())});}}}
 if button(ui,tr("Delete key"),false).clicked(){e.delete()}if button(ui,tr("Show graph"),false).clicked(){e.graph=true}
}
fn event(e:&mut Editor,ui:&mut Ui,i:usize){
 let Some(id)=e.anim.clone()else{return};let Some(a)=e.current_animation()else{return};let Some(ev)=a.events.get(i).cloned()else{return};let dur=a.duration;
 title(ui,tr("Event"));let mut name=ev.name.clone();if text_field(ui,tr("Name"),&mut name).changed()&&!name.trim().is_empty(){e.edit(false,|p|{p.scene.animation_mut(&id).unwrap().events[i].name=name;Ok(())});}
 let mut value=ev.value.clone();if text_field(ui,tr("Value"),&mut value).changed(){e.edit(false,|p|{p.scene.animation_mut(&id).unwrap().events[i].value=value;Ok(())});}
 let mut time=ev.time;let r=number(ui,tr("Time (s)"),&mut time,0.,dur,0.01);edit_result(e,&r,false,|p|{p.scene.animation_mut(&id).unwrap().events[i].time=time;Ok(())});
 if button(ui,tr("Delete event"),false).clicked(){e.delete()}
}
fn properties(e:&mut Editor,ui:&mut Ui,ctx:&Context){
 if e.mode==Mode::Animate{if let Some(k)=e.key{key(e,ui,k);return}}
 match e.selection.clone(){Selection::Bone(id)=>bone(e,ui,id),Selection::Slot(id)=>slot(e,ui,ctx,id),Selection::Attachment(id)=>attachment(e,ui,id),Selection::Skin(id)=>skin(e,ui,id),Selection::Ik(id)=>ik(e,ui,id),Selection::Event(i)=>event(e,ui,i),Selection::None=>{title(ui,tr("No selection"));note(ui,tr("Select a bone, slot or attachment."));if button(ui,tr("Import image"),false).clicked(){e.import_image(ctx,false)}}}
}
fn hierarchy(e:&mut Editor,ui:&mut Ui,ctx:&Context){
 ui.horizontal(|ui|{
  for (tree,ico,name)in [(Tree::Bones,icons::BONE,tr("Bones")),(Tree::Slots,icons::SLOT,tr("Slots")),(Tree::Skins,icons::LAYERS,tr("Skins")),(Tree::Ik,icons::IK,"IK"),(Tree::Assets,icons::IMAGE,tr("Assets"))]{
   if icon(ui,ico,e.tree==tree,29.,name,"").clicked(){e.tree=tree;}
  }
  ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui|{
   if icon(ui,icons::PLUS,false,26.,tr("Add"),"").clicked(){match e.tree{
    Tree::Bones=>{e.set_mode(Mode::Setup);e.tool=Tool::Bone;e.say(tr("Draw a bone on the canvas"),false);},
    Tree::Slots=>e.import_image(ctx,false),
    Tree::Skins=>{let mut id=None;let n=format!("Skin {}",e.project.scene.skins.len()+1);if e.edit(true,|p|{id=Some(p.add_skin(&n));Ok(())}){let id=id.unwrap();e.set_skin(Some(id.clone()));e.set_selection(Selection::Skin(id));}},
    Tree::Ik=>{e.draft_upper=e.selected_bone();e.draft_lower=None;e.draft_target=None;e.dialog=Some(Dialog::Ik);},
    Tree::Assets=>e.import_image(ctx,false),
   }}
  });
 });
 rule(ui);
 match e.tree{
 Tree::Bones=>{
  let n=e.project.scene.bones.len();let mut dep=vec![0usize;n];let mut hide=vec![false;n];let mut has_child=vec![false;n];
  for i in 0..n{if let Some(p)=e.rig.parent[i]{dep[i]=dep[p]+1;hide[i]=hide[p]||e.collapsed.contains(&e.project.scene.bones[p].id);has_child[p]=true;}}
  let visible:Vec<_>=(0..n).filter(|i|!hide[*i]).collect();
  egui::ScrollArea::vertical().id_salt("ply-bone-tree").auto_shrink([false,false]).show_rows(ui,29.,visible.len(),|ui,range|{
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
  let n=e.project.scene.slots.len();
  egui::ScrollArea::vertical().id_salt("ply-slot-tree").auto_shrink([false,false]).show_rows(ui,31.,n,|ui,range|{
   ui.spacing_mut().item_spacing.y=0.;for j in range{let s=e.project.scene.slots[n-1-j].clone();ui.horizontal(|ui|{if icon(ui,if s.visible{icons::EYE}else{icons::EYE_OFF},false,25.,tr("Toggle visibility"),"").clicked(){let id=s.id.clone();e.edit(false,|p|{p.scene.slots.iter_mut().find(|s|s.id==id).unwrap().visible=!s.visible;Ok(())});}
    let selected=matches!(&e.selection,Selection::Slot(id)if *id==s.id);if row(ui,&s.name,0.,selected,Some(icons::SLOT),31.).clicked(){e.set_selection(Selection::Slot(s.id.clone()));}});}
  });
 }
 _=>{egui::ScrollArea::vertical().id_salt("ply-other-tree").auto_shrink([false,false]).show(ui,|ui|match e.tree{
  Tree::Skins=>{let skins=e.project.scene.skins.clone();for s in skins{let selected=e.skin.as_ref()==Some(&s.id);if row(ui,&s.name,0.,selected,Some(icons::LAYERS),30.).clicked(){e.set_skin(Some(s.id.clone()));e.set_selection(Selection::Skin(s.id));}}},
  Tree::Ik=>{let constraints=e.project.scene.constraints.clone();for c in constraints{let selected=matches!(&e.selection,Selection::Ik(id)if *id==c.id);if row(ui,&c.name,0.,selected,Some(icons::IK),30.).clicked(){e.set_selection(Selection::Ik(c.id));}}},
  Tree::Assets=>{if !e.project.links.is_empty(){title(ui,tr("Smock links"));let links=e.project.links.clone();for(i,l)in links.iter().enumerate(){ui.push_id(i,|ui|{let name=l.manifest.parent().and_then(|p|p.file_name()).and_then(|n|n.to_str()).unwrap_or("Smock");ui.horizontal(|ui|{glyph(ui,icons::LINK,tr("Smock links"));ui.add(egui::Label::new(name).truncate()).on_hover_text(l.manifest.display().to_string());});ui.horizontal(|ui|{if icon(ui,icons::SYNC,false,29.,tr("Refresh textures"),"").clicked(){e.refresh_link(ctx,i,false)}if icon(ui,icons::SCALE,false,29.,tr("Accept resized textures"),"").clicked(){e.dialog=Some(Dialog::RefreshResize(i))}if l.source_project.is_some()&&icon(ui,icons::BRUSH,false,29.,tr("Edit in Smock"),"").clicked(){e.open_smock(i)}});});}rule(ui);}
    let assets=e.project.scene.attachments.clone();for a in assets{let selected=matches!(&e.selection,Selection::Attachment(id)if *id==a.id);
      ui.horizontal(|ui|{if let Some((_,texture))=e.textures.get(&a.texture){let(r,_)=ui.allocate_exact_size(vec2(27.,27.),egui::Sense::hover());let dim=texture.resolution_vec2();let scale=(27./dim.x).min(27./dim.y);ui.painter().rect_filled(r,4.,theme().table);ui.painter().image(texture.id(),Rect::from_center_size(r.center(),dim*scale),Rect::from_min_max(pos2(0.,0.),pos2(1.,1.)),egui::Color32::WHITE);}
       if row(ui,&a.name,0.,selected,None,30.).clicked(){e.set_selection(Selection::Attachment(a.id.clone()));}});
    }
  },
  _=>{}
 });}
 }
}
