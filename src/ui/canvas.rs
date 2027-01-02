use ply::{mesh_edit,model::*};
use super::{editor::{Editor,Tool,Mode,Selection,CanvasDrag,EditTarget,MeshOp},theme::*,i18n::tr,icons,widgets::{child,icon}};
use egui::{Color32,Pos2,Rect,Stroke,Ui,Vec2,pos2,vec2};
use glam::{Affine2,Vec2 as GVec};
use std::sync::Arc;

/// What of a bone the pointer is on. Art: the picture that hangs on it.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum Part{Joint,Tip,Shaft,Art}
struct View{origin:Pos2,zoom:f32}
impl View{
 fn screen(&self,p:GVec)->Pos2{self.origin+vec2(p.x,p.y)*self.zoom}
 fn world(&self,p:Pos2)->GVec{let q=(p-self.origin)/self.zoom;GVec::new(q.x,q.y)}
}
fn view(e:&Editor,r:Rect)->View{
 let c=e.project.scene.canvas;View{origin:r.center()+e.camera.pan-vec2(c.width as f32,c.height as f32)*0.5*e.camera.zoom,zoom:e.camera.zoom}
}
fn dist(a:Pos2,b:Pos2,p:Pos2)->f32{let d=b-a;let t=if d.length_sq()<0.001{0.}else{((p-a).dot(d)/d.length_sq()).clamp(0.,1.)};p.distance(a+d*t)}
fn pick_ik_target<'a>(targets:impl Iterator<Item=(&'a str,Pos2)>,selected:Option<&str>,p:Pos2)->Option<&'a str>{
 targets.filter_map(|(id,at)|{let d=at.distance(p);(d<=10.).then_some((selected!=Some(id),d,id))}).min_by(|a,b|a.0.cmp(&b.0).then(a.1.total_cmp(&b.1))).map(|(_,_,id)|id)
}
fn hit_bone(e:&Editor,v:&View,p:Pos2)->Option<Id>{
 if !e.show_bones{return None}
 // IK targets intentionally coincide with the solved chain tip. Their
 // green crosshair must win over a segment at the same pixel; otherwise
 // dragging a visible target can accidentally move the authored chain.
 let targets=e.project.scene.constraints.iter().map(|c|c.target.as_str()).chain(e.project.scene.live_ik.iter().map(|c|c.target.as_str())).chain(e.project.scene.imported_rig.iter().flat_map(|r|r.ik.iter()).map(|c|c.target.as_str()));
 let selected=e.selected_bone();
 if let Some(id)=pick_ik_target(targets.filter_map(|id|{let &i=e.rig.by_id.get(id)?;Some((id,v.screen(e.pose.world[i].translation)))}),selected.as_deref(),p){return Some(id.to_owned())}
 e.project.scene.bones.iter().enumerate().map(|(i,b)|{
  let m=e.pose.world[i];let a=v.screen(m.translation);let bpos=v.screen(m.transform_point2(GVec::new(b.length,0.)));(dist(a,bpos,p),b.id.as_str())
 }).filter(|(d,_)|*d<=10.).min_by(|a,b|a.0.total_cmp(&b.0)).map(|(_,i)|i.to_owned())
}
/// What lies under the pointer for the Select tool: the ends of a bone before its shaft, bones before pictures.
fn touch(e:&Editor,v:&View,p:Pos2)->Option<(Selection,Part)>{
 // Just changed: the new pose comes with the next frame.
 if e.pose_dirty||e.pose.world.len()!=e.project.scene.bones.len(){return None}
 if e.show_bones{
  let ends=|i:usize,b:&Bone|{let m=e.pose.world[i];(v.screen(m.translation),v.screen(m.transform_point2(GVec::new(b.length,0.))))};
  let chosen=e.selected_bone();let bones=&e.project.scene.bones;
  let mut best:Option<(f32,&Bone,Part)>=None;
  for (i,b) in bones.iter().enumerate(){let (a,z)=ends(i,b);let on=chosen.as_ref()==Some(&b.id)&&matches!(e.selection,Selection::Bone(_));
   let less=if on{4.}else{0.};let d=a.distance(p);if d<=9.5+less&&best.as_ref().is_none_or(|(k,..)|d-less<*k){best=Some((d-less,b,Part::Joint));}
   if on&&e.mode==Mode::Setup&&b.length>0.{let d=z.distance(p);if d<=9.5&&a.distance(z)>14.&&best.as_ref().is_none_or(|(k,..)|d-2.<*k){best=Some((d-2.,b,Part::Tip));}}
  }
  if let Some((_,b,part))=best{return Some((Selection::Bone(b.id.clone()),part))}
  if let Some(id)=hit_bone(e,v,p){return Some((Selection::Bone(id),Part::Shaft))}
 }
 hit_slot(e,v,p).map(|id|(Selection::Slot(id),Part::Art))
}
/// A joint is the end of the bone above it: an elbow that is pulled turns the upper arm, a neck leans the chest.
fn above_joint(e:&Editor,v:&View,p:Pos2,hit:&Selection,part:Part,shift:bool)->Option<Selection>{
 let Selection::Bone(id)=hit else{return None};let &i=e.rig.by_id.get(id)?;let up=&e.project.scene.bones[e.rig.parent[i]?];
 let close=part==Part::Joint||v.screen(e.pose.world[i].translation).distance(p)<7.;
 (close&&!shift&&up.length>0.&&!is_goal(e,id)).then(||Selection::Bone(up.id.clone()))
}
fn is_goal(e:&Editor,id:&str)->bool{let s=&e.project.scene;s.constraints.iter().any(|c|c.target==id)||s.live_ik.iter().any(|c|c.target==id)||s.imported_rig.iter().flat_map(|r|r.ik.iter()).any(|c|c.target==id)}
fn ends(p:&ply::document::Project,id:&str)->Option<(GVec,GVec)>{
 let rig=RigMap::new(&p.scene.bones).ok()?;let &i=rig.by_id.get(id)?;let m=rig.evaluate(&p.scene,None,0.,false).world[i];
 Some((m.translation,m.transform_point2(GVec::new(p.scene.bones[i].length.max(1.),0.))))
}
fn near_turn(a:f32)->f32{(a+std::f32::consts::PI).rem_euclid(std::f32::consts::TAU)-std::f32::consts::PI}
fn triangle_uv(p:GVec,a:GVec,b:GVec,c:GVec,uv:[GVec;3])->Option<GVec>{
 let det=(b-a).perp_dot(c-a);if det.abs()<1e-8{return None}
 let u=(p-a).perp_dot(c-a)/det;let v=(b-a).perp_dot(p-a)/det;let w=1.-u-v;
 if u>=-1e-5&&v>=-1e-5&&w>=-1e-5{Some(uv[0]*w+uv[1]*u+uv[2]*v)}else{None}
}
fn hit_slot(e:&Editor,v:&View,p:Pos2)->Option<Id>{
 let p=v.world(p);
 for d in e.draw.items.iter().rev(){
  let s=&e.project.scene.slots[d.slot];if !d.visible||d.color[3]<=0.{continue}
  let texture=&e.project.scene.attachments[d.attachment].texture;if !e.textures.contains_key(texture){continue}
  let (positions,uv,indices)=d.render_geometry();for q in indices.chunks_exact(3){let(i,j,k)=(q[0]as usize,q[1]as usize,q[2]as usize);if let Some(uv)=triangle_uv(p,positions[i],positions[j],positions[k],[uv[i],uv[j],uv[k]]){if e.alpha_masks.get(texture).is_none_or(|mask|mask.covered_uv(uv)){return Some(s.id.clone())}}}
 }None
}
fn draw_attachment(e:&Editor,p:&egui::Painter,v:&View,d:&PreparedDraw,ghost:Option<[f32;4]>){
 if !d.visible||d.color[3]<=0.{return}
 let a=&e.project.scene.attachments[d.attachment];let Some((_,tex))=e.textures.get(&a.texture)else{return};
 let c=if let Some(g)=ghost{[g[0],g[1],g[2],g[3]*d.color[3]]}else{d.color};let color=Color32::from_rgba_unmultiplied((c[0]*255.)as u8,(c[1]*255.)as u8,(c[2]*255.)as u8,(c[3]*255.)as u8);
 let mut mesh=egui::Mesh::with_texture(tex.id());
 let (positions,uv,indices)=d.render_geometry();
 mesh.vertices.extend(positions.iter().zip(uv).map(|(&p,&uv)|egui::epaint::Vertex{pos:v.screen(p),uv:pos2(uv.x,uv.y),color}));
 mesh.indices.extend_from_slice(indices);p.add(egui::Shape::mesh(mesh));
}
fn draw_art(e:&Editor,p:&egui::Painter,v:&View,draw:&DrawList,ghost:Option<[f32;4]>){
 for d in &draw.items{draw_attachment(e,p,v,d,ghost)}
}

fn constraint_points(e:&Editor)->Option<(Id,bool,Vec<(usize,GVec,GVec,Affine2)>)>{
 let Selection::Ik(id)=&e.selection else{return None};
 if let Some(c)=e.project.scene.path_constraints.iter().find(|c|c.id==*id){
  return Some((id.clone(),false,c.points.iter().enumerate().take(c.points.len()-usize::from(c.closed)).filter_map(|(i,q)|{let &bone=e.rig.by_id.get(&q.bone)?;let m=e.pose.world[bone];let local=GVec::new(q.x,q.y);Some((i,q.world(&e.rig,&e.pose)?,local,m))}).collect()))
 }
 if let Some(c)=e.project.scene.clipping.iter().find(|c|c.id==*id){let m=e.pose.world[*e.rig.by_id.get(&c.bone)?];return Some((id.clone(),true,c.polygon.iter().enumerate().map(|(i,&q)|{let local=GVec::from_array(q);(i,m.transform_point2(local),local,m)}).collect()))}
 None
}
fn hit_constraint(e:&Editor,v:&View,p:Pos2)->Option<(Id,bool,usize,GVec,Affine2)>{
 if e.mode!=Mode::Setup||!matches!(e.tool,Tool::Select|Tool::Move){return None}
 let (id,clip,points)=constraint_points(e)?;let (i,_,original,m)=points.into_iter().filter(|(_,q,_,m)|m.is_finite()&&m.matrix2.determinant().abs()>1e-6&&v.screen(*q).distance(p)<10.).min_by(|a,b|v.screen(a.1).distance(p).total_cmp(&v.screen(b.1).distance(p)))?;
 Some((id,clip,i,original,m.inverse()))
}
fn draw_constraints(e:&Editor,p:&egui::Painter,v:&View){
 let Selection::Ik(ref id)=e.selection else{return};
 let c=super::sheets::Family::Motion.front(true);let warm=super::sheets::Family::Time.front(true);let contour=Color32::from_rgb(26,31,34);
 let line=|a:GVec,b:GVec,color:Color32,w:f32|{let pts=[v.screen(a),v.screen(b)];p.line_segment(pts,Stroke::new(w+2.,contour));p.line_segment(pts,Stroke::new(w,color));};
 if let Some(path)=e.project.scene.path_constraints.iter().find(|c|c.id==*id){
  let pts:Vec<_>=path.points.iter().filter_map(|q|q.world(&e.rig,&e.pose)).collect();
  for q in pts.windows(4).step_by(3){
   line(q[0],q[1],c.gamma_multiply(0.55),1.);line(q[2],q[3],c.gamma_multiply(0.55),1.);
   let mut prev=q[0];for j in 1..=32{let t=j as f32/32.;let s=1.-t;let pt=q[0]*(s*s*s)+q[1]*(3.*s*s*t)+q[2]*(3.*s*t*t)+q[3]*(t*t*t);line(prev,pt,c,1.6);prev=pt;}
  }
 }else if let Some(clip)=e.project.scene.clipping.iter().find(|c|c.id==*id){
  let m=e.pose.world[e.rig.by_id[&clip.bone]];let pts:Vec<_>=clip.polygon.iter().map(|&q|m.transform_point2(GVec::from_array(q))).collect();
  for i in 0..pts.len(){line(pts[i],pts[(i+1)%pts.len()],c,1.6);}
 }else if let Some(t)=e.project.scene.transform_constraints.iter().find(|c|c.id==*id){
  let a=e.pose.world[e.rig.by_id[&t.bone]].translation;let b=e.pose.world[e.rig.by_id[&t.target]].translation;line(a,b,c,1.6);p.circle_stroke(v.screen(b),7.,Stroke::new(2.,c));
 }
 if let Some((_,_,pts))=constraint_points(e){for (i,q,_,_) in pts{let q=v.screen(q);let selected=i==e.constraint_point;let color=if selected{warm}else{c};if !p.clip_rect().expand(8.).contains(q){continue}p.circle_filled(q,if selected{6.5}else{4.5},contour);p.circle_stroke(q,if selected{5.3}else{3.5},Stroke::new(1.5,color));}}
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
 use super::sheets::Family;
 // Like the icon: two sheets, one bright, one dark, with a dark edge that stands out on any picture. Sizes are
 // in points of the screen, so joints can be grabbed at any zoom.
 let edge=Color32::from_rgb(16,26,28);let (front,back)=Family::Bones.colours(true);let (goal,_)=Family::Motion.colours(true);let paper=Color32::from_rgb(250,247,240);
 let s=&e.project.scene;
 let targets:std::collections::HashSet<_>=s.constraints.iter().map(|c|c.target.as_str()).chain(s.live_ik.iter().map(|c|c.target.as_str())).chain(s.imported_rig.iter().flat_map(|r|r.ik.iter()).map(|c|c.target.as_str())).collect();
 let chosen=match &e.selection{Selection::Bone(id)=>Some(id.as_str()),_=>None};
 let under=e.hover.as_ref().and_then(|(h,part)|match h{Selection::Bone(id)=>Some((id.as_str(),*part)),_=>None});
 // Pictures chosen or under the pointer light up their bone a little.
 let quiet=!matches!(e.tool,Tool::Bone|Tool::Move|Tool::Rotate|Tool::Select);
 let mut order:Vec<usize>=(0..s.bones.len()).collect();order.sort_by_key(|&i|(chosen==Some(s.bones[i].id.as_str()),under.is_some_and(|u|u.0==s.bones[i].id)));
 for i in order{let b=&s.bones[i];
  let m=e.pose.world[i];let a=v.screen(m.translation);let z=v.screen(m.transform_point2(GVec::new(b.length,0.)));let on=chosen==Some(b.id.as_str());let hot=under.filter(|u|u.0==b.id).map(|u|u.1);
  let k=if quiet&&!on{0.45}else{1.};
  if targets.contains(b.id.as_str()){
   let c=if on{paper}else{goal};for (w,c) in [(5.,edge),(2.2,c)]{let r=if hot.is_some(){8.}else{6.5};p.circle_stroke(a,r,Stroke::new(w,c));for d in [vec2(1.,0.),vec2(0.,1.)]{p.line_segment([a-d*(r+4.),a-d*(r-2.)],Stroke::new(w,c));p.line_segment([a+d*(r-2.),a+d*(r+4.)],Stroke::new(w,c));}}
   continue
  }
  let delta=z-a;let len=delta.length();
  if len>3.&&b.length>0.{
   let d=delta/len;let wide=(len*0.085).clamp(2.6,if on{7.5}else{6.})*if hot.is_some(){1.18}else{1.};let n=vec2(-d.y,d.x)*wide;let q=a+d*(len*0.2).min(16.);
   let rim=if on{paper}else{edge};
   for (w,c) in [(if on{5.}else{3.2},edge.gamma_multiply(k*0.9)),(if on{2.}else{0.},rim)]{if w>0.{for (x,y) in [(a,q+n),(q+n,z+n*0.22),(z+n*0.22,z-n*0.22),(z-n*0.22,q-n),(q-n,a)]{p.line_segment([x,y],Stroke::new(w,c));p.circle_filled(x,w*0.5,c);}}}
   p.add(egui::Shape::convex_polygon(vec![a,q+n,z+n*0.22,z],front.gamma_multiply(k),Stroke::NONE));p.add(egui::Shape::convex_polygon(vec![a,z,z-n*0.22,q-n],back.gamma_multiply(k),Stroke::NONE));
  }
  let big=if on{6.}else{4.6}+if hot==Some(Part::Joint){1.6}else{0.};
  p.circle_filled(a,big+1.5,edge.gamma_multiply(k));p.circle_filled(a,big,if on{paper}else{front.gamma_multiply(k)});p.circle_filled(a,big*0.42,edge.gamma_multiply(k));
  if on&&e.mode==Mode::Setup&&b.length>0.{let big=if hot==Some(Part::Tip){6.2}else{4.8};p.circle_filled(z,big+1.4,edge);p.circle_filled(z,big,paper);p.circle_filled(z,big-1.9,back);}
 }
 // The name of what is chosen or under the pointer.
 if let Some((id,colour))=under.map(|u|(u.0,front)).filter(|u|Some(u.0)!=chosen).or(chosen.map(|c|(c,paper))){if let Some(&i)=e.rig.by_id.get(id){
  let clip=p.clip_rect().shrink(2.);let a=v.screen(e.pose.world[i].translation);
  if clip.contains(a){
   let text=p.layout_no_wrap(s.bones[i].name.chars().take(48).collect::<String>(),bold(12.),colour);let size=text.size()+vec2(12.,6.);
   if size.x<=clip.width()&&size.y<=clip.height(){let want=a+vec2(9.,-28.);let at=pos2(want.x.clamp(clip.left(),clip.right()-size.x),want.y.clamp(clip.top(),clip.bottom()-size.y));p.rect_filled(Rect::from_min_size(at,size),7.,edge.gamma_multiply(0.94));p.galley(at+vec2(6.,3.),text,colour);}
  }
 }}
 // How far something is being turned.
 if let Some(CanvasDrag::Transform{kind:EditTarget::Bone,tool:Tool::Rotate,pivot,turned,last,id,..})=&e.canvas_drag{
  let a=v.screen(*pivot);let to=v.screen(*last);let time=Family::Time.front(true);let now=(to-a).angle();let from=now-turned;let n=((turned.abs()*12.)as usize).clamp(2,240);let r=34.;
  let arc:Vec<Pos2>=(0..=n).map(|i|a+Vec2::angled(from+turned*i as f32/n as f32)*r).collect();p.add(egui::Shape::line(arc.clone(),Stroke::new(5.,edge)));p.add(egui::Shape::line(arc,Stroke::new(2.4,time)));
  let deg=e.bone_transform(id).map_or(0.,|t|t.rotation.to_degrees());let g=p.layout_no_wrap(format!("{:+.0}°",turned.to_degrees()),bold(13.),time);let size=g.size()+vec2(12.,6.);let at=a+Vec2::angled(now)*(r+24.)-size*0.5;let _=deg;
  p.rect_filled(Rect::from_min_size(at,size),7.,edge);p.galley(at+vec2(6.,3.),g,time);
 }
}
fn draw_mesh(e:&Editor,p:&egui::Painter,v:&View){
 let Some(aid)=e.selected_attachment()else{return};let d=if e.mesh_active(){e.mesh_preview.as_ref().map(|(_,_,d)|d)}else{e.draw.items.iter().find(|d|e.project.scene.attachments[d.attachment].id==aid)};
 let Some(d)=d else{return};let t=theme();let a=&e.project.scene.attachments[d.attachment];let selected=e.tool==Tool::Mesh;
 if selected&&a.mesh.is_some()&&(!e.mesh_active()||e.mesh_op!=MeshOp::Outline){
  let contour=Color32::from_rgb(27,31,34);let c=super::sheets::Family::Cuts.front(true);let warm=super::sheets::Family::Time.front(true);
  // Cached triangle indices; no topology work during a redraw. Draw thin
  // internal edges and high contrast control points at stable screen sizes.
  let draw_edge=|a:Pos2,b:Pos2,boundary:bool|{if !p.clip_rect().expand(4.).intersects(Rect::from_two_pos(a,b).expand(1.)){return}p.line_segment([a,b],Stroke::new(if boundary{3.1}else{2.3},contour));p.line_segment([a,b],Stroke::new(if boundary{1.7}else{0.85},c));};
  if e.mesh_active(){if let Some((_,edges))=&e.mesh_edges{let stride=(edges.len()/40000).max(1);for (n,&(a,b,boundary))in edges.iter().enumerate(){if !boundary&&n%stride!=0{continue}draw_edge(v.screen(d.positions[a as usize]),v.screen(d.positions[b as usize]),boundary);}}}
  else{for tri in d.indices.chunks_exact(3){let pts=[v.screen(d.positions[tri[0]as usize]),v.screen(d.positions[tri[1]as usize]),v.screen(d.positions[tri[2]as usize])];for (a,b)in [(pts[0],pts[1]),(pts[1],pts[2]),(pts[2],pts[0])]{draw_edge(a,b,false)}}}
  let weights=e.mesh_active()&&e.mesh_op==MeshOp::Weights;
  for(i,&pt)in d.positions.iter().enumerate(){
   let pt=v.screen(pt);let sel=e.selected_vertex==Some(i);if !p.clip_rect().expand(6.).contains(pt)||!sel&&i%(d.positions.len()/20000).max(1)!=0{continue}let radius=if sel{5.2}else{3.6};
   let fill=if weights{let m=a.mesh.as_ref().unwrap();let vertex=&m.vertices[i];let w=e.weight_bone.as_ref().map_or(0.,|bone|if vertex.weights.is_empty(){if e.project.scene.slots[d.slot].bone==*bone{1.}else{0.}}else{vertex.weights.iter().find(|w|w.bone==*bone).map_or(0.,|w|w.weight)});Color32::from_rgb((52.+203.*w)as u8,(123.+58.*w)as u8,(198.-124.*w)as u8)}else if sel{warm}else{contour};
   p.circle_filled(pt,radius+1.4,contour);p.circle_filled(pt,radius-0.6,fill);p.circle_stroke(pt,radius,Stroke::new(if sel{1.65}else{1.15},if sel{warm}else{c}));
  }
 }else if matches!(e.selection,Selection::Attachment(_)|Selection::Slot(_))&&!e.mesh_active(){
  let mut min=GVec::splat(f32::INFINITY);let mut max=GVec::splat(f32::NEG_INFINITY);for&pt in&d.positions{min=min.min(pt);max=max.max(pt);}
  if min.is_finite()&&max.is_finite(){let r=Rect::from_min_max(v.screen(min),v.screen(max)).expand(3.);p.rect_stroke(r,5.,Stroke::new(3.2,Color32::from_black_alpha(120)),egui::StrokeKind::Middle);p.rect_stroke(r,5.,Stroke::new(1.5,super::sheets::Family::Files.front(true)),egui::StrokeKind::Middle);let _=t;}
 }
}
fn nearest_vertex(d:&PreparedDraw,v:&View,p:Pos2)->Option<usize>{d.positions.iter().enumerate().map(|(i,p0)|(i,v.screen(*p0).distance(p))).filter(|(_,d)|*d<12.).min_by(|a,b|a.1.total_cmp(&b.1)).map(|(i,_)|i)}
fn mesh_outline_draw(e:&Editor,p:&egui::Painter,v:&View,pointer:Option<Pos2>){
 let Some((_,_,d))=&e.mesh_preview else{return};let a=&e.project.scene.attachments[d.attachment];let m=e.pose.world[d.bone]*a.transform.affine();let c=super::sheets::Family::Cuts.front(true);let warm=super::sheets::Family::Time.front(true);let dark=Color32::from_rgb(27,31,34);
 let pts=e.mesh_outline.iter().map(|&q|v.screen(m.transform_point2(q))).collect::<Vec<_>>();
 for pair in pts.windows(2){p.line_segment([pair[0],pair[1]],Stroke::new(3.,dark));p.line_segment([pair[0],pair[1]],Stroke::new(1.5,c));}
 if let (Some(&last),Some(cursor))=(pts.last(),pointer){p.line_segment([last,cursor],Stroke::new(1.2,c));}
 for (i,&pt) in pts.iter().enumerate(){p.circle_filled(pt,5.,dark);p.circle_stroke(pt,3.8,Stroke::new(1.6,if i==0{warm}else{c}));}
}
pub fn show(e:&mut Editor,ui:&mut Ui,r:Rect){
 e.ensure_mesh_preview();
 let mesh_active=e.mesh_active();let count=if e.mesh_preview.as_ref().is_some_and(|(_,_,d)|e.project.scene.attachments[d.attachment].mesh.is_some()){6}else{4};let overlay=Rect::from_min_size(r.left_top()+vec2(12.,12.),vec2(count as f32*31.+6.,34.));
 let cursor_in_overlay=mesh_active&&ui.ctx().input(|i|i.pointer.hover_pos().is_some_and(|p|overlay.contains(p)));
 let resized=(e.camera.last_size-r.size()).abs().max_elem()>1.;if resized&&mesh_active{e.mesh_reveal_asset=true;}
 e.camera.last_size=r.size();
 if e.camera.fit||e.camera.auto_fit&&resized{
  e.camera.auto_fit=true;
  let c=e.project.scene.canvas;let canvas_zoom=((r.width()-30.).max(40.)/c.width as f32).min((r.height()-30.).max(40.)/c.height as f32);
  // Imported artist samples carry authored canvas bounds covering the entire
  // clip. Fit their canvas *and* any current art outside it; fitting only the
  // Setup silhouette clips moving limbs when the course switches to Animate.
  // Do not follow every animated frame: that would visibly shift the camera.
  let imported=e.project.scene.imported_rig.is_some()&&!mesh_active;
  let mut min=if imported{GVec::ZERO}else{GVec::splat(f32::INFINITY)};
  let mut max=if imported{GVec::new(c.width as f32,c.height as f32)}else{GVec::splat(f32::NEG_INFINITY)};
  if let Some([a,b,x,y])=e.camera.room.filter(|_|!mesh_active){min=min.min(GVec::new(a,b));max=max.max(GVec::new(x,y));}
  if let Some((_,_,d))=&e.mesh_preview{for &p in &d.positions{min=min.min(p);max=max.max(p);}}
  else{for d in &e.draw.items{if !d.visible||d.color[3]<=0.{continue}for &p in &d.positions{min=min.min(p);max=max.max(p);}}}
  if min.is_finite()&&max.is_finite()&&max.x>min.x&&max.y>min.y{
   let size=max-min;
   // The floating mesh toolbar must never cover fitted control points even
   // at the minimum window size. A larger top margin is an intentional view
   // fit, not a layout allocation or reflow when opening tools.
   let fit=if mesh_active{Rect::from_min_max(r.min+vec2(36.,64.),r.max-vec2(36.,36.))}else{r.shrink(36.)};
   let z=(fit.width().max(40.)/size.x).min(fit.height().max(40.)/size.y).min(if mesh_active{20.}else{canvas_zoom*1.85}).clamp(0.05,20.);
   let center=(min+max)*0.5;let center_canvas=GVec::new(c.width as f32,c.height as f32)*0.5;e.camera.zoom=z;e.camera.pan=vec2(center_canvas.x-center.x,center_canvas.y-center.y)*z+(fit.center()-r.center());
  }else{e.camera.zoom=canvas_zoom.clamp(0.05,20.);e.camera.pan=Vec2::ZERO;}e.camera.fit=false;
 }
 let resp=ui.interact(r,egui::Id::unique("ply-canvas-input"),egui::Sense::click_and_drag());if !cursor_in_overlay&&(resp.clicked()||resp.drag_started()){resp.request_focus();}
 let mut v=view(e,r);
 if resp.hovered()&&ui.is_enabled()&&!cursor_in_overlay{
  let wheel=ui.ctx().input(|i|i.smooth_scroll_delta.y);
  if wheel.abs()>0.001{e.camera.auto_fit=false;let cursor=ui.ctx().input(|i|i.pointer.hover_pos()).unwrap_or(r.center());let before=v.world(cursor);e.camera.zoom=(e.camera.zoom*(wheel*0.0018).exp()).clamp(0.05,20.);let new=view(e,r);e.camera.pan+=cursor-new.screen(before);v=view(e,r);}
 }
 let primary=egui::PointerButton::Primary;let middle=egui::PointerButton::Middle;
 if resp.is_pointer_button_down_on(){e.calm();}
 if ui.is_enabled()&&!cursor_in_overlay&&(resp.drag_started_by(primary)||resp.drag_started_by(middle))&&e.canvas_drag.is_none(){
  let p=ui.ctx().input(|i|i.pointer.press_origin()).or(resp.interact_pointer_pos()).unwrap_or(r.center());let w=v.world(p);
  if resp.drag_started_by(middle)||e.tool==Tool::Pan{e.canvas_drag=Some(CanvasDrag::Pan{start:p,pan:e.camera.pan});}
  else if let Some((id,clip,index,original,inverse))=hit_constraint(e,&v,p){e.constraint_point=index;e.constraint_weight_bone=None;let path_original=if clip{None}else{e.project.scene.path_constraints.iter().find(|c|c.id==id).map(|c|c.points[index].clone())};e.begin_gesture();e.canvas_drag=Some(CanvasDrag::ConstraintPoint{id,index,clip,start:w,original,inverse,path_original});}
  else{match e.tool{
   Tool::Bone=>{if e.mode==Mode::Setup{e.canvas_drag=Some(CanvasDrag::Draw{start:w,end:w,parent:e.selected_bone()});}else{e.say(tr("Switch to Setup to edit the rig"),true);}}
   Tool::Move|Tool::Rotate=>{
    if let Some(id)=hit_bone(e,&v,p).or_else(||e.selected_bone()){
     if let Some(&i)=e.rig.by_id.get(&id){let original=e.bone_transform(&id).unwrap();let parent=e.rig.parent[i].map(|p|e.pose.world[p]).unwrap_or(Affine2::IDENTITY);let pivot=e.pose.world[i].translation;
      if parent.matrix2.determinant().abs()>1e-6{e.set_selection(Selection::Bone(id.clone()));e.begin_gesture();e.canvas_drag=Some(CanvasDrag::Transform{kind:EditTarget::Bone,id,tool:e.tool,start:w,original,parent,pivot,turned:0.,last:w});}}
    }
   }
   Tool::Attachment=>{
    if e.mode==Mode::Animate{e.say(tr("Switch to Setup to edit attachments"),true);}
    else if let Some(sid)=hit_slot(e,&v,p).or_else(||e.selected_slot()){if let Some(s)=e.project.scene.slot(&sid){if let Some(a)=e.project.scene.attachment_for(s,e.skin.as_deref()){
      let id=a.id.clone();let original=a.transform;let parent=e.pose.world[e.rig.by_id[&s.bone]];let pivot=parent.transform_point2(GVec::new(original.x,original.y));
      e.set_selection(Selection::Attachment(id.clone()));e.begin_gesture();e.canvas_drag=Some(CanvasDrag::Transform{kind:EditTarget::Attachment,id,tool:Tool::Move,start:w,original,parent,pivot,turned:0.,last:w});
    }}}
   }
   Tool::Mesh=>{
    if e.mesh_active(){
     if let Some((aid,_,d))=&e.mesh_preview{
      let aid=aid.clone();let a=&e.project.scene.attachments[d.attachment];let found=nearest_vertex(d,&v,p);
      if a.mesh.is_some(){match e.mesh_op{
       MeshOp::Move=>if let Some(index)=found{let original=a.mesh.as_ref().unwrap().vertices[index].clone();let bind=e.pose.world[d.bone]*a.transform.affine();let incident=Arc::new(mesh_edit::incident_triangles(a.mesh.as_ref().unwrap(),index));e.selected_vertex=Some(index);e.begin_gesture();e.canvas_drag=Some(CanvasDrag::Vertex{attachment:aid,index,start:w,original,bind,incident});},
       MeshOp::Weights=>{if e.weight_select_only{if let Some(i)=found{e.inspect_mesh_weight(&aid,i);}}else{let radius=e.brush_radius/v.zoom;e.begin_gesture();e.paint_mesh_weights(&aid,&[w],radius);e.canvas_drag=Some(CanvasDrag::WeightBrush{attachment:aid,last:w});}},
       _=>{}
      }}
     }
    }else{
     let aid=e.selected_attachment().or_else(||hit_slot(e,&v,p).and_then(|sid|e.slot_attachment(&sid)));
     if let Some(aid)=aid{let mut deform=None;
      if let Some(d)=e.draw.items.iter().find(|d|e.project.scene.attachments[d.attachment].id==aid){if e.project.scene.attachments[d.attachment].mesh.is_some(){if let Some(i)=nearest_vertex(d,&v,p){deform=d.deform_basis(&e.project.scene,&e.pose,i).map(|basis|(i,basis));}}}
      e.set_selection(Selection::Attachment(aid.clone()));
      if let Some((index,basis))=deform{e.selected_vertex=Some(index);if let Some((key,origin))=e.begin_deform_vertex(&aid,index){e.canvas_drag=Some(CanvasDrag::Deform{index,start:w,origin,basis,key});}}
     }
    }
   }

   Tool::Select if !e.mix_open=>{match touch(e,&v,p){
    None=>{e.canvas_drag=Some(CanvasDrag::Pan{start:p,pan:e.camera.pan});}
    Some((Selection::Bone(id),part)) if e.mode==Mode::Setup=>{e.set_selection(Selection::Bone(id.clone()));e.begin_gesture();e.canvas_drag=Some(CanvasDrag::Bone{id,part,start:w});}
    Some((hit,_)) if e.mode==Mode::Setup=>{e.set_selection(hit.clone());
     if let Selection::Slot(sid)=hit{if let Some(a)=e.project.scene.slot(&sid).and_then(|s|e.project.scene.attachment_for(s,e.skin.as_deref())).cloned(){
      // A picture from Smock lies where it was drawn; only loose ones are for placing.
      if e.project.links.iter().any(|l|l.assets.iter().any(|x|x.attachment==a.id)){e.say(tr("This picture comes from Smock and keeps its place. Press Animate to move the figure."),false);}
      else{let bone=e.project.scene.slot(&sid).unwrap().bone.clone();let parent=e.pose.world[e.rig.by_id[&bone]];let pivot=parent.transform_point2(GVec::new(a.transform.x,a.transform.y));
       e.begin_gesture();e.canvas_drag=Some(CanvasDrag::Transform{kind:EditTarget::Attachment,id:a.id,tool:Tool::Move,start:w,original:a.transform,parent,pivot,turned:0.,last:w});}
     }}
    }
    Some((hit,part))=>{
     if e.anim.is_none(){e.dialog=Some(super::editor::Dialog::Animation);e.draft_name="Idle".into();e.draft_duration=2.;}
     else{
      let above=above_joint(e,&v,p,&hit,part,ui.ctx().input(|i|i.modifiers.shift));let pulled=above.is_some();
      e.set_selection(above.unwrap_or(hit));if let Some(id)=e.selected_bone(){if let Some(&i)=e.rig.by_id.get(&id){
       let original=e.bone_transform(&id).unwrap();let parent=e.rig.parent[i].map(|p|e.pose.world[p]).unwrap_or(Affine2::IDENTITY);let pivot=e.pose.world[i].translation;
       let shift=ui.ctx().input(|i|i.modifiers.shift);let bone=&e.project.scene.bones[i];
       let goal=is_goal(e,&id);
       // Turning is what limbs do. The root and the goal of an IK are moved, and anything else with Shift.
       let tool=if goal||shift||bone.length<=0.||!pulled&&(part==Part::Joint||v.screen(pivot).distance(p)<7.){Tool::Move}else{Tool::Rotate};
       if parent.matrix2.determinant().abs()>1e-6{e.playing=false;e.begin_gesture();e.canvas_drag=Some(CanvasDrag::Transform{kind:EditTarget::Bone,id,tool,start:w,original,parent,pivot,turned:0.,last:w});}
      }}
     }
    }
   }}
   _=>{}
  }}
 }
 if ui.is_enabled()&&!cursor_in_overlay&&e.mode==Mode::Setup&&e.tool==Tool::Select&&resp.double_clicked_by(primary){if let Some(p)=resp.interact_pointer_pos(){if let Some((Selection::Bone(id),Part::Shaft))=touch(e,&v,p){let at=v.world(p);e.add_joint(&id,at);e.ensure_pose();}}}
 if ui.is_enabled()&&!cursor_in_overlay&&resp.clicked_by(primary)&&e.canvas_drag.is_none(){
  let p=resp.interact_pointer_pos().unwrap_or(r.center());if let Some((_,_,index,_,_))=hit_constraint(e,&v,p){e.constraint_point=index;e.constraint_weight_bone=None;}else{match e.tool{
   Tool::Attachment=>if let Some(id)=hit_slot(e,&v,p){e.set_selection(Selection::Slot(id))},
   Tool::Mesh=>{
    if e.mesh_active(){if let Some((aid,_,d))=&e.mesh_preview{
     let aid=aid.clone();let a=&e.project.scene.attachments[d.attachment];let world=e.pose.world[d.bone]*a.transform.affine();
     match e.mesh_op{
      MeshOp::Outline=>{let first=e.mesh_outline.first().map(|&p|v.screen(world.transform_point2(p)));if e.mesh_outline.len()>=3&&first.is_some_and(|q|q.distance(p)<10.){e.finish_outline()}else if world.matrix2.determinant().abs()>1e-6{let q=world.inverse().transform_point2(v.world(p));if q.x>=0.&&q.y>=0.&&q.x<=a.width as f32&&q.y<=a.height as f32&&e.mesh_outline.len()<mesh_edit::MAX_OUTLINE{if e.mesh_outline.last().is_none_or(|x|x.distance(q)>0.2){e.mesh_outline.push(q)}}else{e.say(tr("Outline points must stay inside the attachment"),true);}}},
      MeshOp::Insert=>{if a.mesh.is_none(){e.say(tr("Create a mesh first"),true)}else if let Some((ti,bary))=d.indices.chunks_exact(3).enumerate().find_map(|(i,t)|mesh_edit::barycentric(v.world(p),d.positions[t[0]as usize],d.positions[t[1]as usize],d.positions[t[2]as usize]).map(|b|(i,b))){let mut index=None;if e.edit(true,|p|{index=Some(p.insert_mesh_vertex(&aid,ti,bary)?);Ok(())}){e.selected_vertex=index;e.say(tr("Vertex inserted"),false);}}else{e.say(tr("Click inside a triangle, not directly on an edge."),true);}},
      MeshOp::Remove=>if let Some(i)=nearest_vertex(d,&v,p){e.selected_vertex=Some(i);e.delete_mesh_vertex();},
      MeshOp::Move=>{e.selected_vertex=nearest_vertex(d,&v,p);},
      MeshOp::Weights=>{let selected=nearest_vertex(d,&v,p);if e.weight_select_only{if let Some(i)=selected{e.inspect_mesh_weight(&aid,i);}}else{e.selected_vertex=selected;let radius=e.brush_radius/v.zoom;e.begin_gesture();e.paint_mesh_weights(&aid,&[v.world(p)],radius);e.finish_gesture();let _=e.rebuild();e.refresh_mesh_weight(&aid);}},
     }
    }}else if let Some(aid)=e.selected_attachment(){if let Some(d)=e.draw.items.iter().find(|d|e.project.scene.attachments[d.attachment].id==aid){e.selected_vertex=nearest_vertex(d,&v,p);}}else if let Some(id)=hit_slot(e,&v,p){e.set_selection(Selection::Slot(id));e.enter_mesh();}
   }

   Tool::Select=>e.set_selection(touch(e,&v,p).map_or(Selection::None,|t|t.0)),
   Tool::Move|Tool::Rotate=>if let Some(id)=hit_bone(e,&v,p){e.set_selection(Selection::Bone(id))}else if let Some(id)=hit_slot(e,&v,p){e.set_selection(Selection::Slot(id))}else{e.set_selection(Selection::None)},
   _=>{}
  }}
 }
 if let Some(d)=e.canvas_drag.clone(){if let Some(pointer)=ui.ctx().input(|i|i.pointer.interact_pos()){
  let w=v.world(pointer);match d{
   CanvasDrag::ConstraintPoint{id,index,clip,start,original,inverse,path_original}=>{
    let value=original+inverse.transform_vector2(w-start);
    if value.is_finite()&&value.abs().max_element()<=1e7{
     if clip{if let Some(c)=e.project.scene.clipping.iter_mut().find(|c|c.id==id){let old=c.polygon[index];c.polygon[index]=value.to_array();let points:Vec<_>=c.polygon.iter().map(|&p|GVec::from_array(p)).collect();if mesh_edit::triangulate_outline(&points).is_err(){c.polygon[index]=old}else{e.draw.rebuild_clips(&e.project.scene,&e.rig);e.pose_dirty=true;}}}
     else if let Some(point)=path_original.as_ref().and_then(|q|q.moved(&e.rig,&e.pose,w-start).ok()){if let Some(c)=e.project.scene.path_constraints.iter_mut().find(|c|c.id==id){c.points[index]=point;if c.closed&&index==0{let first=c.points[0].clone();*c.points.last_mut().unwrap()=first;}e.pose_dirty=true;}}
    }
   }
   CanvasDrag::Pan{start,pan}=>{e.camera.auto_fit=false;e.camera.pan=pan+(pointer-start);v=view(e,r);}
   CanvasDrag::Draw{start,parent,..}=>{e.canvas_drag=Some(CanvasDrag::Draw{start,end:w,parent})}
   CanvasDrag::Transform{kind,id,tool,start,original,parent,pivot,mut turned,last}=>{
    if parent.matrix2.determinant().abs()>1e-6{
     let inv=parent.inverse();let mut t=original;
     if tool==Tool::Rotate{
      let basis=match kind{EditTarget::Bone=>ply::fidelity::rotation_basis(parent,e.rig.by_id.get(&id).map(|&i|e.rig.inherit[i]).unwrap_or_default()),EditTarget::Attachment=>parent.matrix2};
      if basis.determinant().abs()>1e-6{let inv=basis.inverse();let a=inv*(last-pivot);let b=inv*(w-pivot);if a.length()>0.01&&b.length()>0.01{turned+=near_turn(a.perp_dot(b).atan2(a.dot(b)));}
       // Ctrl turns in steps of 15 degrees.
       let step=15f32.to_radians();t.rotation=if ui.ctx().input(|i|i.modifiers.ctrl){((original.rotation+turned)/step).round()*step}else{original.rotation+turned};
       e.canvas_drag=Some(CanvasDrag::Transform{kind,id:id.clone(),tool,start,original,parent,pivot,turned,last:if b.length()>0.01{w}else{last}});}
     }
     else{let delta=inv.transform_vector2(w-start);t.x=original.x+delta.x;t.y=original.y+delta.y;}
     match kind{EditTarget::Bone=>e.set_bone_transform(&id,t,if tool==Tool::Rotate{&[Property::Rotation][..]}else{&[Property::X,Property::Y][..]}),
      EditTarget::Attachment=>{if let Some(a)=e.project.scene.attachments.iter_mut().find(|a|a.id==id){a.transform=t;e.pose_dirty=true;}}}
    }
   }
   CanvasDrag::Bone{id,part,start}=>{e.reshape(|p|{let (a,z)=ends(p,&id).ok_or("Unknown bone")?;let d=w-start;match part{Part::Joint=>p.move_joint_with(&id,a+d),Part::Tip=>p.move_tip_with(&id,z+d),_=>{let l=p.scene.bone(&id).map_or(0.,|b|b.length);let r=z-a;p.rebase_bone(&id,a+d,r.to_angle(),l)}}});}
   CanvasDrag::Deform{index,start,origin,basis,key}=>{e.update_deform_vertex(key,index,origin+basis.inverse()*(w-start));}
   CanvasDrag::WeightBrush{attachment,last}=>{
    let radius=e.brush_radius/v.zoom;let distance=w.distance(last);if distance>(radius*0.12).max(0.15){let steps=(distance/(radius*0.18).max(0.2)).ceil().clamp(1.,12.)as usize;let centers=(1..=steps).map(|i|last.lerp(w,i as f32/steps as f32)).collect::<Vec<_>>();e.paint_mesh_weights(&attachment,&centers,radius);e.canvas_drag=Some(CanvasDrag::WeightBrush{attachment,last:w});}
   }
   CanvasDrag::Vertex{attachment,index,start,original,bind,incident}=>{
    if let Some(a)=e.project.scene.attachment(&attachment){if let Some(m)=&a.mesh{
     let old=GVec::new(original.x,original.y);let new=(old+bind.inverse().transform_vector2(w-start)).clamp(GVec::ZERO,GVec::new(a.width as f32,a.height as f32));
     if mesh_edit::validate_move_with_incident(m,index,new,&incident).is_ok(){
      let delta=bind.transform_vector2(new-old);let mut vertex=original;vertex.x=new.x;vertex.y=new.y;vertex.u=new.x/a.width as f32;vertex.v=new.y/a.height as f32;
      for weight in&mut vertex.weights{if let Some(&i)=e.rig.by_id.get(&weight.bone){let m=e.pose.world[i];if m.matrix2.determinant().abs()>1e-6{let d=m.inverse().transform_vector2(delta);weight.x+=d.x;weight.y+=d.y;}}}
      if let Some(m)=e.project.scene.attachments.iter_mut().find(|a|a.id==attachment).and_then(|a|a.mesh.as_mut()){if index<m.vertices.len(){m.vertices[index]=vertex;e.mesh_preview=None;}}
     }
    }}

   }
  }
 }}
 if ui.ctx().input(|i|i.pointer.any_released()){
  if let Some(d)=e.canvas_drag.take(){match d{
   CanvasDrag::Draw{start,end,parent}=>{if start.distance(end)>1.{let mut id=None;let name=format!("Bone {}",e.project.scene.bones.len()+1);if e.edit(true,|p|{id=Some(p.add_bone(name,parent,start,end)?);Ok(())}){if let Some(id)=id{e.set_selection(Selection::Bone(id));}}}},
   CanvasDrag::Pan{..}=>{},CanvasDrag::Vertex{attachment,..}=>{let valid=e.project.scene.attachment(&attachment).and_then(|a|a.mesh.as_ref()).map(mesh_edit::validate_topology).unwrap_or(Ok(()));if let Err(err)=valid{e.cancel_gesture(err)}else{e.finish_gesture();let _=e.rebuild();}},CanvasDrag::WeightBrush{attachment,..}=>{e.finish_gesture();let _=e.rebuild();e.refresh_mesh_weight(&attachment);},_=>e.finish_gesture(),
  }}
 }
 e.ensure_pose();e.ensure_mesh_preview();
 let over=ui.ctx().input(|i|i.pointer.hover_pos()).filter(|q|resp.hovered()&&ui.is_enabled()&&!cursor_in_overlay&&r.contains(*q));
 e.hover=if e.canvas_drag.is_some()||e.playing||!matches!(e.tool,Tool::Select|Tool::Move|Tool::Rotate){None}else{over.and_then(|q|touch(e,&v,q).map(|(hit,part)|{let up=if e.mode==Mode::Animate&&e.tool==Tool::Select{above_joint(e,&v,q,&hit,part,ui.ctx().input(|i|i.modifiers.shift))}else{None};match up{Some(b)=>(b,Part::Shaft),None=>(hit,part)}}))};
 if let Some(q)=over{use egui::CursorIcon as C;let i=match (&e.canvas_drag,&e.hover,e.tool){
  (Some(CanvasDrag::Pan{..}),..)=>C::Grabbing,(Some(CanvasDrag::Transform{tool:Tool::Rotate,..}),..)=>C::Grabbing,(Some(_),..)=>C::Default,
  (_,_,Tool::Pan)=>C::Grab,(_,_,Tool::Bone)=>C::Crosshair,(_,Some((_,Part::Joint|Part::Tip)),Tool::Select)=>C::Move,
  (_,Some(_),Tool::Select)=>C::PointingHand,(_,None,Tool::Select)=>C::Default,_=>C::Default};let _=q;if i!=C::Default{ui.ctx().set_cursor_icon(i);}}
 let p=ui.painter().with_clip_rect(r);draw_grid(e,&p,r,&v);
 if let Some(status)=e.preview_status(){p.text(r.center(),egui::Align2::CENTER_CENTER,status,font(13.),theme().dim);return}
 if let Some(g)=&e.ghost{if e.mode==Mode::Animate&&!e.playing{
  let t=theme();if let Some(y)=g.ground{p.hline(r.x_range(),v.screen(GVec::new(0.,y)).y,Stroke::new(1.,t.line));}
  let colors=if t.dark{[Color32::from_rgb(45,104,97),Color32::from_rgb(66,148,138)]}else{[Color32::from_rgb(163,214,207),Color32::from_rgb(112,184,174)]};
  for (tex,pos,uv,tri,near) in g.parts.iter(){let color=colors[*near as usize];let mut m=egui::Mesh::with_texture(*tex);m.vertices.extend(pos.iter().zip(uv).map(|(&q,&u)|egui::epaint::Vertex{pos:v.screen(q),uv:pos2(u.x,u.y),color}));m.indices.extend_from_slice(tri);p.add(egui::Shape::mesh(m));}
 }}
 if e.onion&&e.mode==Mode::Animate&&!e.playing{
  if e.onion_cache.as_ref().is_none_or(|(epoch,_,_)|*epoch!=e.pose_epoch){
   let (_,mut prev,mut next)=e.onion_cache.take().unwrap_or_else(||(0,e.draw.clone(),e.draw.clone()));if let Some(a)=e.current_animation(){let dt=1./e.fps.max(1)as f32;let pa=e.rig.evaluate(&e.project.scene,Some(a),(e.time-dt).clamp(0.,a.duration),false);let pb=e.rig.evaluate(&e.project.scene,Some(a),(e.time+dt).clamp(0.,a.duration),false);prev.deform(&e.project.scene,&pa);next.deform(&e.project.scene,&pb);e.onion_cache=Some((e.pose_epoch,prev,next));}
  }
  if let Some((_,a,b))=&e.onion_cache{draw_art(e,&p,&v,a,Some([0.95,0.45,0.45,0.20]));draw_art(e,&p,&v,b,Some([0.45,0.82,0.86,0.19]));}
 }else{e.onion_cache=None;}

 if e.mesh_active(){
  if let Some((_,_,selected))=&e.mesh_preview{
   for d in &e.draw.items{if d.attachment!=selected.attachment{draw_attachment(e,&p,&v,d,Some([1.,1.,1.,0.14]));}}
   draw_attachment(e,&p,&v,selected,None);
  }
  if e.mesh_op==MeshOp::Weights{draw_bones(e,&p,&v);}
  draw_mesh(e,&p,&v);
  if e.mesh_op==MeshOp::Outline{mesh_outline_draw(e,&p,&v,ui.ctx().input(|i|i.pointer.hover_pos()).filter(|p|r.contains(*p)&&!overlay.contains(*p)));}
  if e.mesh_op==MeshOp::Weights&&!e.weight_select_only{if let Some(pt)=ui.ctx().input(|i|i.pointer.hover_pos()).filter(|p|r.contains(*p)&&!overlay.contains(*p)){p.circle_stroke(pt,e.brush_radius,Stroke::new(1.4,super::sheets::Family::Cuts.front(true)));}}
  let t=theme();p.rect_filled(overlay,9.,t.panel);p.rect_stroke(overlay,9.,Stroke::new(1.,t.line),egui::StrokeKind::Inside);
  let ctx=ui.ctx().clone();let current=e.selected_attachment();let has_mesh=current.as_ref().and_then(|id|e.project.scene.attachment(id)).is_some_and(|a|a.mesh.is_some());
  let mut bar=child(ui,"mesh-context-tools",overlay.shrink(3.));bar.horizontal(|ui|{ui.spacing_mut().item_spacing.x=3.;
   if has_mesh{for (op,i,label,key) in [(MeshOp::Move,icons::MOVE,tr("Move vertex"),"1"),(MeshOp::Insert,icons::PLUS,tr("Insert vertex"),"2"),(MeshOp::Remove,icons::TRASH,tr("Remove vertex"),"3"),(MeshOp::Outline,icons::POLYGON,tr("Draw outline"),"O"),(MeshOp::Weights,icons::WEIGHT,tr("Weights"),"W")]{if icon(ui,i,e.mesh_op==op,28.,label,key).clicked(){e.set_mesh_op(op)}}}
   else{if icon(ui,icons::WAND,false,28.,tr("Auto-fit mesh"),"").clicked(){if let Some(id)=current.clone(){e.auto_fit_mesh(&ctx,id);}}if icon(ui,icons::POLYGON,e.mesh_op==MeshOp::Outline,28.,tr("Draw outline"),"O").clicked(){e.set_mesh_op(MeshOp::Outline);}if icon(ui,icons::GRID,false,28.,tr("Create grid mesh"),"").clicked(){if let Some(id)=current.clone(){if let Some(a)=e.project.scene.attachment(&id){match grid_mesh(a.width,a.height,e.mesh_cols,e.mesh_rows){Ok(m)=>e.request_mesh(id,Some(m)),Err(err)=>e.say(err,true)}}}}}
   if icon(ui,icons::X,false,28.,tr("Exit mesh"),"Esc").clicked(){e.set_tool(Tool::Select)}
  });

 }else{draw_art(e,&p,&v,&e.draw,None);draw_bones(e,&p,&v);draw_mesh(e,&p,&v);draw_constraints(e,&p,&v);}
 if let Some(CanvasDrag::Draw{start,end,..})=&e.canvas_drag{let a=v.screen(*start);let b=v.screen(*end);p.line_segment([a,b],Stroke::new(2.,theme().on));p.circle_stroke(a,4.,Stroke::new(1.5,theme().on));p.circle_stroke(b,4.,Stroke::new(1.5,theme().on));}
 let t=theme();p.text(r.left_bottom()+vec2(10.,-10.),egui::Align2::LEFT_BOTTOM,format!("{}×{} · {}%",e.project.scene.canvas.width,e.project.scene.canvas.height,(e.camera.zoom*100.).round()as i32),font(12.),t.dim);
 if e.pose.skipped_ik>0{p.text(r.right_top()+vec2(-12.,10.),egui::Align2::RIGHT_TOP,format!("{} {}",e.pose.skipped_ik,tr("IK skipped")),font(12.),t.bad);}
}

#[cfg(test)]mod ik_target_tests{
 use super::*;
 #[test]fn selected_target_wins_overlap_and_radius_is_bounded(){
  let candidates=[("a",pos2(50.,50.)),("b",pos2(54.,50.))];
  assert_eq!(pick_ik_target(candidates.into_iter(),Some("b"),pos2(50.,50.)),Some("b"));
  assert_eq!(pick_ik_target(candidates.into_iter(),None,pos2(50.,50.)),Some("a"));
  assert_eq!(pick_ik_target(candidates.into_iter(),Some("b"),pos2(20.,20.)),None);
 }
}
