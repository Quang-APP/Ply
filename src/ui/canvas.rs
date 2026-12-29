use ply::model::*;
use super::{editor::{Editor,Tool,Mode,Selection,CanvasDrag,EditTarget},theme::*,i18n::tr};
use egui::{Color32,Pos2,Rect,Stroke,Ui,Vec2,pos2,vec2};
use glam::{Affine2,Vec2 as GVec};

struct View{origin:Pos2,zoom:f32}
impl View{
 fn screen(&self,p:GVec)->Pos2{self.origin+vec2(p.x,p.y)*self.zoom}
 fn world(&self,p:Pos2)->GVec{let q=(p-self.origin)/self.zoom;GVec::new(q.x,q.y)}
}
fn view(e:&Editor,r:Rect)->View{
 let c=e.project.scene.canvas;View{origin:r.center()+e.camera.pan-vec2(c.width as f32,c.height as f32)*0.5*e.camera.zoom,zoom:e.camera.zoom}
}
fn dist(a:Pos2,b:Pos2,p:Pos2)->f32{let d=b-a;let t=if d.length_sq()<0.001{0.}else{((p-a).dot(d)/d.length_sq()).clamp(0.,1.)};p.distance(a+d*t)}
fn hit_bone(e:&Editor,v:&View,p:Pos2)->Option<Id>{
 if !e.show_bones{return None}
 e.project.scene.bones.iter().enumerate().map(|(i,b)|{
  let m=e.pose.world[i];let a=v.screen(m.translation);let bpos=v.screen(m.transform_point2(GVec::new(b.length,0.)));(dist(a,bpos,p),b.id.clone())
 }).filter(|(d,_)|*d<=10.).min_by(|a,b|a.0.total_cmp(&b.0)).map(|(_,i)|i)
}
fn point_triangle(p:GVec,a:GVec,b:GVec,c:GVec)->bool{
 let x=(b-a).perp_dot(p-a);let y=(c-b).perp_dot(p-b);let z=(a-c).perp_dot(p-c);
 (x>=0.&&y>=0.&&z>=0.)||(x<=0.&&y<=0.&&z<=0.)
}
fn hit_slot(e:&Editor,v:&View,p:Pos2)->Option<Id>{
 let p=v.world(p);
 for d in e.draw.items.iter().rev(){
  let s=&e.project.scene.slots[d.slot];if !s.visible||s.color[3]<=0.{continue}
  if d.indices.chunks_exact(3).any(|q|point_triangle(p,d.positions[q[0]as usize],d.positions[q[1]as usize],d.positions[q[2]as usize])){return Some(s.id.clone())}
 }None
}
fn draw_art(e:&Editor,p:&egui::Painter,v:&View,draw:&DrawList,ghost:Option<[f32;4]>){
 for d in &draw.items{
  let s=&e.project.scene.slots[d.slot];if !s.visible||s.color[3]<=0.{continue}
  let a=&e.project.scene.attachments[d.attachment];let Some((_,tex))=e.textures.get(&a.texture)else{continue};
  let c=if let Some(g)=ghost{[g[0],g[1],g[2],g[3]*s.color[3]]}else{s.color};let color=Color32::from_rgba_unmultiplied((c[0]*255.)as u8,(c[1]*255.)as u8,(c[2]*255.)as u8,(c[3]*255.)as u8);
  let mut mesh=egui::Mesh::with_texture(tex.id());
  mesh.vertices.extend(d.positions.iter().zip(&d.uv).map(|(&p,&uv)|egui::epaint::Vertex{pos:v.screen(p),uv:pos2(uv.x,uv.y),color}));
  mesh.indices.extend_from_slice(&d.indices);p.add(egui::Shape::mesh(mesh));
 }
}
fn draw_grid(e:&Editor,p:&egui::Painter,r:Rect,v:&View){
 let t=theme();let c=e.project.scene.canvas;let canvas=Rect::from_min_max(v.screen(GVec::ZERO),v.screen(GVec::new(c.width as f32,c.height as f32)));
 let bg=if t.dark{Color32::from_gray(55)}else{Color32::from_gray(212)};
 p.rect_filled(canvas,0.,bg);p.rect_stroke(canvas,0.,Stroke::new(1.,t.line),egui::StrokeKind::Inside);
 if !e.show_grid{return}let mut spacing=32.;while spacing*v.zoom<20.{spacing*=2.;}
 let bounds=canvas.intersect(r);if bounds.is_negative(){return}
 let a=v.world(bounds.min);let b=v.world(bounds.max);
 let mut x=(a.x/spacing).floor()*spacing;let faint=if t.dark{Color32::from_gray(64)}else{Color32::from_gray(198)};
 while x<=b.x&&x<=c.width as f32{if x>=0.{let s=v.screen(GVec::new(x,0.));p.line_segment([pos2(s.x,bounds.top()),pos2(s.x,bounds.bottom())],Stroke::new(0.6,faint));}x+=spacing}
 let mut y=(a.y/spacing).floor()*spacing;while y<=b.y&&y<=c.height as f32{if y>=0.{let s=v.screen(GVec::new(0.,y));p.line_segment([pos2(bounds.left(),s.y),pos2(bounds.right(),s.y)],Stroke::new(0.6,faint));}y+=spacing}
}
fn draw_bones(e:&Editor,p:&egui::Painter,v:&View){
 if !e.show_bones{return}
 // The dark contour and bright inner stroke contrast with arbitrary imported
 // pixels rather than relying on canvas/theme luminance. Geometry stays in
 // screen points, so joints remain targetable even at very small zoom.
 let contour=Color32::from_rgb(27,31,34);
 let ordinary=Color32::from_rgb(173,220,215);
 let selected=Color32::from_rgb(255,232,180);
 let ik=Color32::from_rgb(231,178,102);
 let targets:std::collections::HashSet<_>=e.project.scene.constraints.iter().map(|c|c.target.as_str()).collect();
 for (i,b) in e.project.scene.bones.iter().enumerate(){
  let m=e.pose.world[i];let a=v.screen(m.translation);let z=v.screen(m.transform_point2(GVec::new(b.length,0.)));let on=matches!(&e.selection,Selection::Bone(id)if *id==b.id);
  if targets.contains(b.id.as_str()){
   let c=if on{selected}else{ik};
   for (width,col) in [(4.,contour),(1.7,c)]{
    p.circle_stroke(a,6.5,Stroke::new(width,col));
    p.line_segment([a-vec2(10.,0.),a+vec2(10.,0.)],Stroke::new(width,col));
    p.line_segment([a-vec2(0.,10.),a+vec2(0.,10.)],Stroke::new(width,col));
   }continue
  }
  let color=if on{selected}else{ordinary};
  let delta=z-a;let len=delta.length();
  if len>2.{let d=delta/len;let n=vec2(-d.y,d.x)*if on{5.3}else{3.6};let q=a+d*(len*0.22).min(13.);let pts=vec![a,q+n,z,q-n];
   p.add(egui::Shape::convex_polygon(pts.clone(),color.gamma_multiply(if on{0.20}else{0.11}),Stroke::NONE));
   // Each edge is capped separately: an acute bone tip must never produce
   // the long miter artifacts of a stroked convex polygon.
   for (width,col) in [(if on{4.3}else{3.2},contour),(if on{2.0}else{1.35},color)]{
    for k in 0..4{p.line_segment([pts[k],pts[(k+1)%4]],Stroke::new(width,col));p.circle_filled(pts[k],width*0.5,col);}
   }
  }
  let radius=if on{5.1}else{3.6};
  p.circle_filled(a,radius+1.5,contour);p.circle_stroke(a,radius,Stroke::new(if on{1.9}else{1.25},color));
  if on{
   p.circle_stroke(z,4.5,Stroke::new(3.5,contour));p.circle_stroke(z,4.5,Stroke::new(1.5,color));
   let text=p.layout_no_wrap(b.name.chars().take(48).collect::<String>(),bold(12.),color);
   let at=a+vec2(10.,-18.);let bg=Rect::from_min_size(at-vec2(4.,2.),text.size()+vec2(8.,4.));
   p.rect_filled(bg,4.,contour);p.galley(at,text,color);
  }
 }
}
fn draw_mesh(e:&Editor,p:&egui::Painter,v:&View){
 let Some(aid)=e.selected_attachment()else{return};let Some(d)=e.draw.items.iter().find(|d|e.project.scene.attachments[d.attachment].id==aid)else{return};
 let t=theme();let a=&e.project.scene.attachments[d.attachment];let selected=e.tool==Tool::Mesh;
 if selected&&a.mesh.is_some(){
  for tri in d.indices.chunks_exact(3){let pts=[v.screen(d.positions[tri[0]as usize]),v.screen(d.positions[tri[1]as usize]),v.screen(d.positions[tri[2]as usize])];for (a,b)in [(pts[0],pts[1]),(pts[1],pts[2]),(pts[2],pts[0])]{p.line_segment([a,b],Stroke::new(0.9,Color32::from_rgb(132,206,194)));}}
  for(i,&pt)in d.positions.iter().enumerate(){let pt=v.screen(pt);let sel=e.selected_vertex==Some(i);p.circle_filled(pt,if sel{4.5}else{2.8},if sel{t.on}else{t.panel});p.circle_stroke(pt,if sel{5.2}else{3.6},Stroke::new(1.2,if sel{t.on}else{Color32::from_rgb(132,206,194)}));}
 }else if matches!(e.selection,Selection::Attachment(_)|Selection::Slot(_)){
  let mut min=GVec::splat(f32::INFINITY);let mut max=GVec::splat(f32::NEG_INFINITY);for&pt in&d.positions{min=min.min(pt);max=max.max(pt);}
  if min.is_finite()&&max.is_finite(){p.rect_stroke(Rect::from_min_max(v.screen(min),v.screen(max)),0.,Stroke::new(1.2,t.on),egui::StrokeKind::Outside);}
 }
}
pub fn show(e:&mut Editor,ui:&mut Ui,r:Rect){
 let resized=(e.camera.last_size-r.size()).abs().max_elem()>1.;
 e.camera.last_size=r.size();
 if e.camera.fit||e.camera.auto_fit&&resized{
  e.camera.auto_fit=true;
  let c=e.project.scene.canvas;let canvas_zoom=((r.width()-30.).max(40.)/c.width as f32).min((r.height()-30.).max(40.)/c.height as f32);
  let mut min=GVec::splat(f32::INFINITY);let mut max=GVec::splat(f32::NEG_INFINITY);
  for d in &e.draw.items{if !e.project.scene.slots[d.slot].visible{continue}for &p in &d.positions{min=min.min(p);max=max.max(p);}}
  if min.is_finite()&&max.is_finite()&&max.x>min.x&&max.y>min.y{
   let size=max-min;let z=((r.width()-72.).max(40.)/size.x).min((r.height()-72.).max(40.)/size.y).min(canvas_zoom*1.85).clamp(0.05,20.);
   let center=(min+max)*0.5;let center_canvas=GVec::new(c.width as f32,c.height as f32)*0.5;e.camera.zoom=z;e.camera.pan=vec2(center_canvas.x-center.x,center_canvas.y-center.y)*z;
  }else{e.camera.zoom=canvas_zoom.clamp(0.05,20.);e.camera.pan=Vec2::ZERO;}e.camera.fit=false;
 }
 let resp=ui.interact(r,egui::Id::unique("ply-canvas-input"),egui::Sense::click_and_drag());
 let mut v=view(e,r);
 if resp.hovered()&&ui.is_enabled(){
  let wheel=ui.ctx().input(|i|i.smooth_scroll_delta.y);
  if wheel.abs()>0.001{e.camera.auto_fit=false;let cursor=ui.ctx().input(|i|i.pointer.hover_pos()).unwrap_or(r.center());let before=v.world(cursor);e.camera.zoom=(e.camera.zoom*(wheel*0.0018).exp()).clamp(0.05,20.);let new=view(e,r);e.camera.pan+=cursor-new.screen(before);v=view(e,r);}
 }
 let primary=egui::PointerButton::Primary;let middle=egui::PointerButton::Middle;
 if ui.is_enabled()&&(resp.drag_started_by(primary)||resp.drag_started_by(middle))&&e.canvas_drag.is_none(){
  let p=ui.ctx().input(|i|i.pointer.press_origin()).or(resp.interact_pointer_pos()).unwrap_or(r.center());let w=v.world(p);
  if resp.drag_started_by(middle)||e.tool==Tool::Pan{e.canvas_drag=Some(CanvasDrag::Pan{start:p,pan:e.camera.pan});}
  else{match e.tool{
   Tool::Bone=>{if e.mode==Mode::Setup{e.canvas_drag=Some(CanvasDrag::Draw{start:w,end:w,parent:e.selected_bone()});}else{e.say(tr("Switch to Setup to edit the rig"),true);}}
   Tool::Move|Tool::Rotate=>{
    if let Some(id)=hit_bone(e,&v,p).or_else(||e.selected_bone()){
     if let Some(&i)=e.rig.by_id.get(&id){let original=e.bone_transform(&id).unwrap();let parent=e.rig.parent[i].map(|p|e.pose.world[p]).unwrap_or(Affine2::IDENTITY);let pivot=e.pose.world[i].translation;
      if parent.matrix2.determinant().abs()>1e-6{e.set_selection(Selection::Bone(id.clone()));e.begin_gesture();e.canvas_drag=Some(CanvasDrag::Transform{kind:EditTarget::Bone,id,tool:e.tool,start:w,original,parent,pivot});}}
    }
   }
   Tool::Attachment=>{
    if e.mode==Mode::Animate{e.say(tr("Switch to Setup to edit attachments"),true);}
    else if let Some(sid)=hit_slot(e,&v,p).or_else(||e.selected_slot()){if let Some(s)=e.project.scene.slot(&sid){if let Some(a)=e.project.scene.attachment_for(s,e.skin.as_deref()){
      let id=a.id.clone();let original=a.transform;let parent=e.pose.world[e.rig.by_id[&s.bone]];let pivot=parent.transform_point2(GVec::new(original.x,original.y));
      e.set_selection(Selection::Attachment(id.clone()));e.begin_gesture();e.canvas_drag=Some(CanvasDrag::Transform{kind:EditTarget::Attachment,id,tool:Tool::Move,start:w,original,parent,pivot});
    }}}
   }
   Tool::Mesh=>{
    if e.mode==Mode::Animate{e.say(tr("Switch to Setup to edit the mesh"),true);}
    else{
      let aid=e.selected_attachment().or_else(||hit_slot(e,&v,p).and_then(|sid|e.project.scene.slot(&sid).and_then(|s|e.project.scene.attachment_for(s,e.skin.as_deref())).map(|a|a.id.clone())));
      if let Some(aid)=aid{let mut found=None;if let Some(d)=e.draw.items.iter().find(|d|e.project.scene.attachments[d.attachment].id==aid){
        let a=&e.project.scene.attachments[d.attachment];if let Some(m)=&a.mesh{
         if let Some((i,_))=d.positions.iter().enumerate().map(|(i,p)|(i,v.screen(*p).distance(v.screen(w)))).filter(|(_,d)|*d<12.).min_by(|a,b|a.1.total_cmp(&b.1)){
           found=Some((i,m.vertices[i].clone(),e.pose.world[d.bone]*a.transform.affine()));
         }
        }
      }e.set_selection(Selection::Attachment(aid.clone()));if let Some((index,original,bind))=found{e.selected_vertex=Some(index);e.begin_gesture();e.canvas_drag=Some(CanvasDrag::Vertex{attachment:aid,index,start:w,original,bind});}}
    }
   }
   _=>{}
  }}
 }
 if ui.is_enabled()&&resp.clicked_by(primary)&&e.canvas_drag.is_none(){
  let p=resp.interact_pointer_pos().unwrap_or(r.center());match e.tool{
   Tool::Attachment=>if let Some(id)=hit_slot(e,&v,p){e.set_selection(Selection::Slot(id))},
   Tool::Mesh=>{if let Some(aid)=e.selected_attachment(){if let Some(d)=e.draw.items.iter().find(|d|e.project.scene.attachments[d.attachment].id==aid){if let Some((i,_))=d.positions.iter().enumerate().map(|(i,p0)|(i,v.screen(*p0).distance(p))).filter(|(_,d)|*d<12.).min_by(|a,b|a.1.total_cmp(&b.1)){e.selected_vertex=Some(i);}}}else if let Some(id)=hit_slot(e,&v,p){e.set_selection(Selection::Slot(id));}},
   Tool::Select|Tool::Move|Tool::Rotate=>if let Some(id)=hit_bone(e,&v,p){e.set_selection(Selection::Bone(id))}else if let Some(id)=hit_slot(e,&v,p){e.set_selection(Selection::Slot(id))}else{e.set_selection(Selection::None)},
   _=>{}
  }
 }
 if let Some(d)=e.canvas_drag.clone(){if let Some(pointer)=ui.ctx().input(|i|i.pointer.interact_pos()){
  let w=v.world(pointer);match d{
   CanvasDrag::Pan{start,pan}=>{e.camera.auto_fit=false;e.camera.pan=pan+(pointer-start);v=view(e,r);}
   CanvasDrag::Draw{start,parent,..}=>{e.canvas_drag=Some(CanvasDrag::Draw{start,end:w,parent})}
   CanvasDrag::Transform{kind,id,tool,start,original,parent,pivot}=>{
    if parent.matrix2.determinant().abs()>1e-6{
     let inv=parent.inverse();let mut t=original;
     if tool==Tool::Rotate{let a=inv.transform_point2(start)-inv.transform_point2(pivot);let b=inv.transform_point2(w)-inv.transform_point2(pivot);if a.length()>0.01&&b.length()>0.01{t.rotation=original.rotation+(a.perp_dot(b)).atan2(a.dot(b));}}
     else{let delta=inv.transform_vector2(w-start);t.x=original.x+delta.x;t.y=original.y+delta.y;}
     match kind{EditTarget::Bone=>e.set_bone_transform(&id,t,if tool==Tool::Rotate{&[Property::Rotation][..]}else{&[Property::X,Property::Y][..]}),
      EditTarget::Attachment=>{if let Some(a)=e.project.scene.attachments.iter_mut().find(|a|a.id==id){a.transform=t;e.pose_dirty=true;}}}
    }
   }
   CanvasDrag::Vertex{attachment,index,start,original,bind}=>{
    let delta=w-start;let mut vertex=original;
    if vertex.weights.is_empty(){let d=bind.inverse().transform_vector2(delta);vertex.x+=d.x;vertex.y+=d.y;}
    else{for weight in&mut vertex.weights{if let Some(&i)=e.rig.by_id.get(&weight.bone){let m=e.pose.world[i];if m.matrix2.determinant().abs()>1e-6{let d=m.inverse().transform_vector2(delta);weight.x+=d.x;weight.y+=d.y;}}}}
    if let Some(a)=e.project.scene.attachments.iter_mut().find(|a|a.id==attachment){if let Some(m)=&mut a.mesh{if index<m.vertices.len(){m.vertices[index]=vertex;e.draw=DrawList::new(&e.project.scene,&e.rig,e.skin.as_deref());e.pose_dirty=true;}}}
   }
  }
 }}
 if ui.ctx().input(|i|i.pointer.any_released()){
  if let Some(d)=e.canvas_drag.take(){match d{
   CanvasDrag::Draw{start,end,parent}=>{if start.distance(end)>1.{let mut id=None;let name=format!("Bone {}",e.project.scene.bones.len()+1);if e.edit(true,|p|{id=Some(p.add_bone(name,parent,start,end)?);Ok(())}){if let Some(id)=id{e.set_selection(Selection::Bone(id));}}}},
   CanvasDrag::Pan{..}=>{},_=>e.finish_gesture(),
  }}
 }
 e.ensure_pose();let p=ui.painter().with_clip_rect(r);draw_grid(e,&p,r,&v);
 if e.onion&&e.mode==Mode::Animate&&!e.playing{
  if e.onion_cache.as_ref().is_none_or(|(epoch,_,_)|*epoch!=e.pose_epoch){
   if let Some(a)=e.current_animation(){let dt=1./e.fps.max(1)as f32;let mut prev=e.draw.clone();let mut next=e.draw.clone();let pa=e.rig.evaluate(&e.project.scene,Some(a),(e.time-dt).clamp(0.,a.duration),false);let pb=e.rig.evaluate(&e.project.scene,Some(a),(e.time+dt).clamp(0.,a.duration),false);prev.deform(&e.project.scene,&pa);next.deform(&e.project.scene,&pb);e.onion_cache=Some((e.pose_epoch,prev,next));}
  }
  if let Some((_,a,b))=&e.onion_cache{draw_art(e,&p,&v,a,Some([0.95,0.45,0.45,0.20]));draw_art(e,&p,&v,b,Some([0.45,0.82,0.86,0.19]));}
 }else{e.onion_cache=None;}

 draw_art(e,&p,&v,&e.draw,None);draw_bones(e,&p,&v);draw_mesh(e,&p,&v);
 if let Some(CanvasDrag::Draw{start,end,..})=&e.canvas_drag{let a=v.screen(*start);let b=v.screen(*end);p.line_segment([a,b],Stroke::new(2.,theme().on));p.circle_stroke(a,4.,Stroke::new(1.5,theme().on));p.circle_stroke(b,4.,Stroke::new(1.5,theme().on));}
 let t=theme();p.text(r.left_bottom()+vec2(10.,-10.),egui::Align2::LEFT_BOTTOM,format!("{}×{} · {}%",e.project.scene.canvas.width,e.project.scene.canvas.height,(e.camera.zoom*100.).round()as i32),font(12.),t.dim);
 if e.pose.skipped_ik>0{p.text(r.right_top()+vec2(-12.,10.),egui::Align2::RIGHT_TOP,format!("{} {}",e.pose.skipped_ik,tr("IK skipped")),font(12.),t.bad);}
}
