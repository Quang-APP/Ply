//! Topology editing is a setup operation, entirely separate from sampling.
//! Existing vertex indices survive insertion; deletion removes only one index
//! and remaps all triangle indices and animated deform arrays transactionally.
use crate::{document::Project,model::*};
use glam::Vec2;
use image::RgbaImage;
use std::collections::{BTreeMap,HashMap,HashSet,VecDeque};
use std::sync::Arc;

/// One-bit alpha-coverage cache prepared during texture upload. This keeps
/// picking transparent corners from stealing selection from artwork behind
/// them, without decoding an image or retaining RGBA pixels on a click.
#[derive(Clone,Debug)]
pub struct AlphaMask{width:u32,height:u32,bits:Arc<Vec<u64>>}
impl AlphaMask{
 pub fn from_image(img:&RgbaImage)->Self{let n=img.width()as usize*img.height()as usize;let mut bits=vec![0u64;n.div_ceil(64)];for(i,p)in img.pixels().enumerate(){if p.0[3]>0{bits[i/64]|=1u64<<(i%64)}}Self{width:img.width(),height:img.height(),bits:Arc::new(bits)}}
 pub fn covered_uv(&self,uv:Vec2)->bool{
  if self.width==0||self.height==0||!uv.is_finite()||uv.x<0.||uv.y<0.||uv.x>1.||uv.y>1.{return false}
  let x=(uv.x*self.width as f32-0.5).clamp(0.,(self.width-1)as f32);let y=(uv.y*self.height as f32-0.5).clamp(0.,(self.height-1)as f32);let ix=x.floor()as u32;let iy=y.floor()as u32;let fx=x-ix as f32;let fy=y-iy as f32;
  [(ix,iy,(1.-fx)*(1.-fy)),((ix+1).min(self.width-1),iy,fx*(1.-fy)),(ix,(iy+1).min(self.height-1),(1.-fx)*fy),((ix+1).min(self.width-1),(iy+1).min(self.height-1),fx*fy)].into_iter().any(|(x,y,w)|{let i=y as usize*self.width as usize+x as usize;w>0.0001&&(self.bits[i/64]&(1u64<<(i%64)))!=0})
 }
}
pub const MAX_OUTLINE:usize=512;
const AREA_EPS:f64=1e-5;
fn cross(a:Vec2,b:Vec2,c:Vec2)->f64{
 let ab=b.as_dvec2()-a.as_dvec2();let ac=c.as_dvec2()-a.as_dvec2();ab.perp_dot(ac)
}
fn segment_contains(a:Vec2,b:Vec2,p:Vec2)->bool{cross(a,b,p).abs()<=AREA_EPS&&p.x>=a.x.min(b.x)-1e-5&&p.x<=a.x.max(b.x)+1e-5&&p.y>=a.y.min(b.y)-1e-5&&p.y<=a.y.max(b.y)+1e-5}
fn intersects(a:Vec2,b:Vec2,c:Vec2,d:Vec2)->bool{
 let p=cross(a,b,c);let q=cross(a,b,d);let r=cross(c,d,a);let s=cross(c,d,b);
 (p>AREA_EPS&&q < -AREA_EPS||p < -AREA_EPS&&q>AREA_EPS)&&(r>AREA_EPS&&s < -AREA_EPS||r < -AREA_EPS&&s>AREA_EPS)
 ||segment_contains(a,b,c)||segment_contains(a,b,d)||segment_contains(c,d,a)||segment_contains(c,d,b)
}
fn point_in_triangle(p:Vec2,a:Vec2,b:Vec2,c:Vec2)->bool{
 let x=cross(a,b,p);let y=cross(b,c,p);let z=cross(c,a,p);
 x>=-AREA_EPS&&y>=-AREA_EPS&&z>=-AREA_EPS||x<=AREA_EPS&&y<=AREA_EPS&&z<=AREA_EPS
}
fn polygon_area(p:&[Vec2])->f64{p.iter().zip(p.iter().cycle().skip(1)).take(p.len()).map(|(a,b)|a.as_dvec2().perp_dot(b.as_dvec2())).sum::<f64>()*0.5}
/// Deterministic ear clipping for a simple, non-self-intersecting polygon.
/// The bounded outline cap keeps the worst-case edit bounded; playback never
/// invokes this. Indices are relative to the input vertices.
pub fn triangulate_outline(points:&[Vec2])->Result<Vec<u32>>{
 let n=points.len();if !(3..=MAX_OUTLINE).contains(&n){return Err("Outline must have 3–512 vertices.".into())}
 if points.iter().any(|p|!p.is_finite()||p.abs().max_element()>1e7){return Err("Invalid outline coordinate.".into())}
 for i in 0..n{if points[i].distance_squared(points[(i+1)%n])<0.0001{return Err("Outline has duplicate adjacent vertices.".into())}
  for j in (i+1)..n{
   if j==i+1||i==0&&j==n-1{continue}
   if intersects(points[i],points[(i+1)%n],points[j],points[(j+1)%n]){return Err("Outline crosses itself. Use a simple boundary.".into())}
  }
 }
 let area=polygon_area(points);if area.abs()<AREA_EPS{return Err("Outline has no usable area.".into())}
 let sign=area.signum();let mut active:Vec<usize>=(0..n).collect();let mut result=Vec::with_capacity((n-2)*3);
 while active.len()>3{
  let mut ear=None;for i in 0..active.len(){
   let a=active[(i+active.len()-1)%active.len()];let b=active[i];let c=active[(i+1)%active.len()];
   if cross(points[a],points[b],points[c])*sign<=AREA_EPS{continue}
   if active.iter().any(|&j|j!=a&&j!=b&&j!=c&&point_in_triangle(points[j],points[a],points[b],points[c])){continue}
   ear=Some((i,a,b,c));break
  }
  let Some((i,a,b,c))=ear else{return Err("Outline cannot be triangulated. Remove overlapping or collinear points.".into())};
  result.extend([a as u32,b as u32,c as u32]);active.remove(i);
 }
 if cross(points[active[0]],points[active[1]],points[active[2]]).abs()<=AREA_EPS{return Err("Degenerate outline triangle.".into())}
 result.extend(active.into_iter().map(|i|i as u32));Ok(result)
}
fn worst_angle_cos(a:Vec2,b:Vec2,c:Vec2)->f64{
 let (a,b,c)=(a.as_dvec2(),b.as_dvec2(),c.as_dvec2());[(b-a,c-a),(a-b,c-b),(a-c,b-c)].into_iter().map(|(u,v)|u.dot(v)/(u.length()*v.length()).max(1e-15)).fold(-1.,f64::max).clamp(-1.,1.)
}
#[derive(Clone,Copy,Debug)]pub struct MeshQuality{pub min_angle:f64,pub median_min_angle:f64,pub skinny_faces:usize,pub max_aspect:f64,pub faces:usize}
pub fn mesh_quality(mesh:&Mesh)->MeshQuality{
 let mut angles=Vec::with_capacity(mesh.triangles.len()/3);let mut skinny=0;let mut max_aspect=0.0f64;
 for tri in mesh.triangles.chunks_exact(3){let [a,b,c]=[vertex_point(&mesh.vertices[tri[0]as usize]),vertex_point(&mesh.vertices[tri[1]as usize]),vertex_point(&mesh.vertices[tri[2]as usize])];let angle=worst_angle_cos(a,b,c).acos().to_degrees();if angle<5.{skinny+=1}angles.push(angle);
  let longest=[a.distance(b),b.distance(c),c.distance(a)].into_iter().fold(0.0f32,f32::max)as f64;
  max_aspect=max_aspect.max(longest*longest/cross(a,b,c).abs().max(AREA_EPS));
 }
 angles.sort_by(f64::total_cmp);let faces=angles.len();MeshQuality{min_angle:angles.first().copied().unwrap_or(0.),median_min_angle:angles.get(faces/2).copied().unwrap_or(0.),skinny_faces:skinny,max_aspect,faces}
}
fn edge_key(a:u32,b:u32)->(u32,u32){(a.min(b),a.max(b))}
fn face_edges(t:[u32;3])->[(u32,u32);3]{[edge_key(t[0],t[1]),edge_key(t[1],t[2]),edge_key(t[2],t[0])]}
fn ccw(points:&[Vec2],mut t:[u32;3])->[u32;3]{if cross(points[t[0]as usize],points[t[1]as usize],points[t[2]as usize])<0.{t.swap(1,2)}t}
/// Local constrained Delaunay (Lawson flips). Boundary edges are never
/// changed; an interior diagonal is flipped only for a convex quadrilateral
/// and a strict incircle improvement. Adjacency/queue updates are local.
pub fn improve_triangulation(mesh:&mut Mesh)->Result<usize>{
 let points=mesh.vertices.iter().map(vertex_point).collect::<Vec<_>>();
 let mut faces=mesh.triangles.chunks_exact(3).map(|t|ccw(&points,[t[0],t[1],t[2]])).collect::<Vec<_>>();
 let mut adjacency:HashMap<(u32,u32),Vec<usize>>=HashMap::new();
 for(i,&t)in faces.iter().enumerate(){for e in face_edges(t){adjacency.entry(e).or_default().push(i);}}
 let mut initial=adjacency.keys().copied().collect::<Vec<_>>();initial.sort_unstable();
 let mut queue:VecDeque<_>=initial.into();let mut queued:HashSet<_>=queue.iter().copied().collect();let mut flips=0usize;let budget=faces.len().saturating_mul(64).max(1024);
 while let Some(edge)=queue.pop_front(){
  queued.remove(&edge);let Some(pair)=adjacency.get(&edge)else{continue};if pair.len()!=2{continue}
  let (i,j)=(pair[0],pair[1]);let(a,b)=(edge.0,edge.1);
  let Some(c)=faces[i].into_iter().find(|x|*x!=a&&*x!=b)else{continue};let Some(d)=faces[j].into_iter().find(|x|*x!=a&&*x!=b)else{continue};
  if c==d||adjacency.contains_key(&edge_key(c,d)){continue}
  let (pa,pb,pc,pd)=(points[a as usize],points[b as usize],points[c as usize],points[d as usize]);
  let side1=cross(pa,pb,pc);let side2=cross(pa,pb,pd);let side3=cross(pc,pd,pa);let side4=cross(pc,pd,pb);
  if side1*side2>=-AREA_EPS||side3*side4>=-AREA_EPS||side3.abs()<=AREA_EPS||side4.abs()<=AREA_EPS{continue}
  let (aa,bb,cc)=(pa.as_dvec2()-pd.as_dvec2(),pb.as_dvec2()-pd.as_dvec2(),pc.as_dvec2()-pd.as_dvec2());
  let det=(aa.length_squared()*bb.perp_dot(cc)-bb.length_squared()*aa.perp_dot(cc)+cc.length_squared()*aa.perp_dot(bb))*side1.signum();
  let scale=aa.length_squared().max(bb.length_squared()).max(cc.length_squared()).max(1.);
  if det<=1e-8*scale*scale{continue}
  // Strict improvement of the worst local angle prevents floating-point
  // near-cocircular diagonals from bouncing back and forth.
  let before=worst_angle_cos(pa,pb,pc).max(worst_angle_cos(pa,pb,pd));
  let after=worst_angle_cos(pc,pd,pa).max(worst_angle_cos(pc,pd,pb));
  if after+1e-9>=before{continue}
  if flips>=budget{return Err("Mesh quality refinement exceeded its edit budget.".into())}
  for(k,t)in [(i,faces[i]),(j,faces[j])]{for e in face_edges(t){if let Some(v)=adjacency.get_mut(&e){v.retain(|x|*x!=k);if v.is_empty(){adjacency.remove(&e);}}}}
  faces[i]=ccw(&points,[c,d,a]);faces[j]=ccw(&points,[d,c,b]);flips+=1;
  for(k,t)in [(i,faces[i]),(j,faces[j])]{for e in face_edges(t){adjacency.entry(e).or_default().push(k);if queued.insert(e){queue.push_back(e);}}}
 }
 mesh.triangles.clear();mesh.triangles.extend(faces.into_iter().flatten());Ok(flips)
}
/// Convex support polygon with a bounded number of outward tangent directions.
/// It encloses the exact alpha hull instead of removing hull corners and
/// clipping pixels. This avoids dozens of subpixel hull edges that create
/// unnecessarily skinny faces around antialiased silhouettes.
fn support_outline(hull:&[Vec2])->Vec<Vec2>{
 let min=hull.iter().fold(Vec2::splat(f32::INFINITY),|a,b|a.min(*b));let max=hull.iter().fold(Vec2::splat(f32::NEG_INFINITY),|a,b|a.max(*b));
 let mut poly=vec![min,Vec2::new(max.x,min.y),max,Vec2::new(min.x,max.y)];
 for i in 0..16{let theta=std::f32::consts::TAU*i as f32/16.;let n=Vec2::new(theta.cos(),theta.sin());let h=hull.iter().map(|p|p.dot(n)).fold(f32::NEG_INFINITY,f32::max)+0.001;
  let mut out=Vec::new();for (&a,&b) in poly.iter().zip(poly.iter().cycle().skip(1)).take(poly.len()){let da=a.dot(n)-h;let db=b.dot(n)-h;let ina=da<=0.;let inb=db<=0.;if ina{out.push(a)}if ina!=inb{let t=(da/(da-db)).clamp(0.,1.);out.push(a.lerp(b,t));}}
  poly=out;
 }
 let mut cleaned=Vec::new();for p in poly{if cleaned.last().is_none_or(|q:&Vec2|q.distance_squared(p)>0.0001){cleaned.push(p)}}if cleaned.len()>3&&cleaned.first().unwrap().distance_squared(*cleaned.last().unwrap())<0.0001{cleaned.pop();}
 if cleaned.len()>=3&&hull.iter().all(|&p|cleaned.iter().zip(cleaned.iter().cycle().skip(1)).take(cleaned.len()).all(|(&a,&b)|cross(a,b,p)>=-0.001)){cleaned}else{hull.to_vec()}
}
fn local_vertex(p:Vec2,width:u32,height:u32)->Vertex{Vertex{x:p.x,y:p.y,u:(p.x/width as f32).clamp(0.,1.),v:(p.y/height as f32).clamp(0.,1.),weights:vec![]}}
pub fn from_outline(width:u32,height:u32,points:&[Vec2])->Result<Mesh>{
 if width==0||height==0||points.iter().any(|p|p.x<0.||p.y<0.||p.x>width as f32||p.y>height as f32){return Err("Outline points must stay inside the attachment texture.".into())}
 let triangles=triangulate_outline(points)?;let mut mesh=Mesh{vertices:points.iter().map(|&p|local_vertex(p,width,height)).collect(),triangles};improve_triangulation(&mut mesh)?;Ok(mesh)
}
/// Exact alpha-support convex hull. Four pixel corners enclose every nonzero
/// alpha texel, including antialiasing. Only row extrema contribute to the
/// hull scan (O(pixels + height log height)), not every opaque pixel.
pub fn alpha_outline(img:&RgbaImage)->Result<Vec<Vec2>>{
 if img.width()==0||img.height()==0{return Err("Empty texture.".into())}
 let mut points=Vec::with_capacity(img.height()as usize*4);
 for y in 0..img.height(){let mut left=None;let mut right=0;
  for x in 0..img.width(){if img.get_pixel(x,y).0[3]>0{left.get_or_insert(x);right=x+1;}}
  if let Some(x)=left{points.extend([Vec2::new(x as f32,y as f32),Vec2::new(right as f32,y as f32),Vec2::new(right as f32,(y+1)as f32),Vec2::new(x as f32,(y+1)as f32)]);}
 }
 if points.is_empty(){return Err("The attachment is completely transparent.".into())}
 points.sort_by(|a,b|a.x.total_cmp(&b.x).then(a.y.total_cmp(&b.y)));points.dedup();
 let mut lower=Vec::new();for &p in &points{while lower.len()>=2&&cross(lower[lower.len()-2],lower[lower.len()-1],p)<=AREA_EPS{lower.pop();}lower.push(p)}
 let mut upper=Vec::new();for &p in points.iter().rev(){while upper.len()>=2&&cross(upper[upper.len()-2],upper[upper.len()-1],p)<=AREA_EPS{upper.pop();}upper.push(p)}
 lower.pop();upper.pop();lower.extend(upper);
 if lower.len()>MAX_OUTLINE{return Err("Alpha outline is too detailed. Use a grid or manual outline.".into())}Ok(lower)
}
pub fn barycentric(p:Vec2,a:Vec2,b:Vec2,c:Vec2)->Option<[f32;3]>{
 let den=cross(a,b,c);if den.abs()<=AREA_EPS{return None}
 let u=(cross(p,b,c)/den)as f32;let v=(cross(a,p,c)/den)as f32;let w=1.-u-v;
 if [u,v,w].iter().all(|x|x.is_finite()&&*x>=0.002&&*x<=0.998){Some([u,v,w])}else{None}
}
fn vertex_point(v:&Vertex)->Vec2{Vec2::new(v.x,v.y)}
/// Auto-fit the alpha hull, then seed a bounded grid of interior control
/// points. A point on an existing edge is skipped to avoid T-junctions.
fn auto_fit_impl(img:&RgbaImage,cols:u32,rows:u32)->Result<Mesh>{
 if !(1..=32).contains(&cols)||!(1..=32).contains(&rows){return Err("Mesh grid must be 1–32 by 1–32.".into())}
 let hull=alpha_outline(img)?;let mut outline=support_outline(&hull);if outline.len()<3{outline=hull.clone();}let min=outline.iter().fold(Vec2::splat(f32::INFINITY),|a,b|a.min(*b));let max=outline.iter().fold(Vec2::splat(f32::NEG_INFINITY),|a,b|a.max(*b));
 let mut mesh=from_outline(img.width(),img.height(),&outline)?;
 for y in 1..rows{for x in 1..cols{
  // Stagger rows slightly so regular grid points don't repeatedly land on
  // the diagonal of a convex hull triangulation.
  let px=(x as f32+if y%2==0{0.17}else{-0.17})/cols as f32;
  let p=min+(max-min)*Vec2::new(px,y as f32/rows as f32);
  if let Some((ti,b))=mesh.triangles.chunks_exact(3).enumerate().find_map(|(i,t)|barycentric(p,vertex_point(&mesh.vertices[t[0]as usize]),vertex_point(&mesh.vertices[t[1]as usize]),vertex_point(&mesh.vertices[t[2]as usize])).map(|b|(i,b))){
   let v=interpolate_vertex(&mesh,ti,b,None)?;split_triangle(&mut mesh,ti,v)?;
  }
 }}
 improve_triangulation(&mut mesh)?;validate_topology(&mesh)?;Ok(mesh)
}
/// A mesh for a limb: rows across it, close to its outline, so that it bends like a sleeve.
/// `from` and `to` are the ends of its bones in the picture, `joints` where it will bend.
pub fn limb_mesh(img:&RgbaImage,from:Vec2,to:Vec2,joints:&[Vec2])->Result<Mesh>{
 // Where the picture ends right at the paint, only rows closer together get around it.
 limb_rows(img,from,to,joints,1.).or_else(|_|limb_rows(img,from,to,joints,1.6)).or_else(|_|limb_rows(img,from,to,joints,2.5))
}
fn limb_rows(img:&RgbaImage,from:Vec2,to:Vec2,joints:&[Vec2],fine:f32)->Result<Mesh>{
 let (w,h)=(img.width()as f32,img.height()as f32);
 let axis=(to-from).normalize_or_zero();if axis==Vec2::ZERO{return Err("The bone has no length.".into())}
 let side=axis.perp();let size=Vec2::new(w,h);
 let paint:Vec<Vec2>=img.enumerate_pixels().filter(|(_,_,p)|p.0[3]>0).map(|(x,y,_)|{let p=Vec2::new(x as f32+0.5,y as f32+0.5)-from;Vec2::new(p.dot(axis),p.dot(side))}).collect();
 let (a0,a1)=paint.iter().fold((f32::MAX,f32::MIN),|m,p|(m.0.min(p.x),m.1.max(p.x)));
 if paint.len()<16||a1-a0<8.{return Err("Too little paint for a limb.".into())}
 let (a0,a1)=(a0-1.,a1+1.);let long=a1-a0;let wide=paint.len()as f32/long;
 if long<wide*1.3{return Err("Too short for a limb.".into())}
 // Rows all along, closer together where it bends and at its round ends.
 let n=(long/(wide*0.4)*fine).round().clamp(6.,40.)as usize;let step=long/n as f32;
 let mut at:Vec<f32>=(0..=n).map(|i|a0+step*i as f32).collect();
 at.extend([a0+step*0.12,a0+step*0.45,a1-step*0.45,a1-step*0.12]);
 for j in joints{let x=(*j-from).dot(axis);at.extend([-0.5,0.,0.5].map(|k|x+k*wide*0.45));}
 at.retain(|x|(a0..=a1).contains(x));at.sort_by(f32::total_cmp);
 let gap=step*0.1;let mut rows:Vec<f32>=vec![];for x in at{if rows.last().is_none_or(|l|x-l>gap){rows.push(x)}else if x==a1{*rows.last_mut().unwrap()=x}}
 let m=rows.len();if m<4{return Err("Too short for a limb.".into())}
 let mut ends=vec![(f32::MAX,f32::MIN);m];
 // Wide enough that the straight line from row to row leaves no paint outside.
 for p in &paint{let i=rows.partition_point(|r|*r<=p.x).clamp(1,m-1);for i in [i-1,i]{let k=1.-((rows[i]-p.x).abs()/step).min(1.);if k>0.3{ends[i]=(ends[i].0.min(p.y-1.),ends[i].1.max(p.y+1.))}}}
 for i in 0..m{if ends[i].0>ends[i].1{let near=(0..m).filter(|j|ends[*j].0<=ends[*j].1).min_by_key(|j|j.abs_diff(i)).ok_or("Too little paint for a limb.")?;let (a,b)=ends[near];let c=(a+b)*0.5;ends[i]=(c-1.5,c+1.5);}}
 for _ in 0..64{
  let mut more=vec![(0f32,0f32);m];
  for p in &paint{let i=rows.partition_point(|r|*r<=p.x).clamp(1,m-1);let k=((p.x-rows[i-1])/(rows[i]-rows[i-1])).clamp(0.,1.);
   let (l,r)=(ends[i-1].0*(1.-k)+ends[i].0*k,ends[i-1].1*(1.-k)+ends[i].1*k);
   let (dl,dr)=(l-(p.y-0.6),p.y+0.6-r);let j=if k<0.5{i-1}else{i};
   if dl>0.{more[j].0=more[j].0.max(dl)}if dr>0.{more[j].1=more[j].1.max(dr)}}
  if more.iter().all(|m|m.0<=0.&&m.1<=0.){break}
  for (e,m) in ends.iter_mut().zip(&more){e.0-=m.0;e.1+=m.1}
 }
 const ACROSS:usize=4;
 let mut vertices=Vec::with_capacity(m*(ACROSS+1));
 // Not past the edge of the picture, along the row.
 let clip=|x:f32,l:f32,r:f32|{let c=from+axis*x;let (mut lo,mut hi)=(l,r);
  for (c,d,s) in [(c.x,side.x,size.x),(c.y,side.y,size.y)]{if d.abs()>1e-5{let (a,b)=((0.-c)/d,(s-c)/d);lo=lo.max(a.min(b));hi=hi.min(a.max(b))}else if c< -1e-3||c>s+1e-3{hi=lo-1.}}
  (lo,hi)};
 for (i,(x,(l,r))) in rows.iter().zip(&ends).enumerate(){
  // The very first and last row may only touch a corner of the picture. A little further in there is room.
  let inward=if i==0{1.}else if i==m-1{-1.}else{0.};let mut x=*x;let (mut lo,mut hi)=clip(x,*l,*r);
  for _ in 0..10{if inward==0.||hi-lo>(r-l)*0.5{break}x+=inward*0.25;(lo,hi)=clip(x,*l,*r);}
  if lo>hi{let m=(lo+hi)*0.5;(lo,hi)=(m,m)}
  let c=from+axis*x;
  for k in 0..=ACROSS{let p=(c+side*(lo+(hi-lo)*k as f32/ACROSS as f32)).clamp(Vec2::ZERO,size);vertices.push(local_vertex(p,img.width(),img.height()));}}
 let mut triangles=vec![];let c=(ACROSS+1)as u32;
 for y in 0..m as u32-1{for x in 0..ACROSS as u32{let i=y*c+x;let (a,b,d,e)=(i,i+1,i+c,i+c+1);if (x<ACROSS as u32/2)==(y%2==0){triangles.extend([a,b,e,a,e,d])}else{triangles.extend([a,b,d,b,e,d])}}}
 let mut mesh=Mesh{vertices,triangles};
 // The corners of the picture can cut a row short; such a mesh must still be whole and hold all the paint.
 let pts:Vec<Vec2>=mesh.vertices.iter().map(vertex_point).collect();
 let turn=mesh.triangles.chunks_exact(3).map(|t|cross(pts[t[0]as usize],pts[t[1]as usize],pts[t[2]as usize])).collect::<Vec<_>>();
 let sign=if turn.iter().sum::<f64>()<0.{-1.}else{1.};
 if turn.iter().any(|t|t*sign < -AREA_EPS){return Err("The limb does not fit its picture.".into())}
 mesh.triangles=mesh.triangles.chunks_exact(3).zip(&turn).filter(|(_,t)|t.abs()>AREA_EPS).flat_map(|(t,_)|t.iter().copied()).collect();
 drop_unused(&mut mesh);validate_topology(&mesh)?;
 let holds=|q:Vec2|mesh.triangles.chunks_exact(3).any(|t|{let [a,b,c]=[0,1,2].map(|i|vertex_point(&mesh.vertices[t[i]as usize]));let s=[cross(a,b,q),cross(b,c,q),cross(c,a,q)];s.iter().all(|v|*v>=-0.01)||s.iter().all(|v|*v<=0.01)});
 let every=(paint.len()/12000).max(1);
 let lost=img.enumerate_pixels().filter(|(_,_,p)|p.0[3]>40).step_by(every).filter(|(x,y,_)|!holds(Vec2::new(*x as f32+0.5,*y as f32+0.5))).count();
 if lost*every*1300>paint.len(){return Err("The limb does not fit its picture.".into())}
 Ok(mesh)
}
fn drop_unused(mesh:&mut Mesh){
 let mut to=vec![u32::MAX;mesh.vertices.len()];for t in &mesh.triangles{to[*t as usize]=0}
 let mut n=0;for t in &mut to{if *t==0{*t=n;n+=1}}
 let mut i=0;mesh.vertices.retain(|_|{i+=1;to[i-1]!=u32::MAX});for t in &mut mesh.triangles{*t=to[*t as usize]}
}
#[derive(Clone,Debug)]pub struct AutoMesh{pub mesh:Mesh,pub grid_fallback:bool}
pub fn auto_mesh_report(img:&RgbaImage,cols:u32,rows:u32)->Result<AutoMesh>{
 if !(1..=32).contains(&cols)||!(1..=32).contains(&rows){return Err("Mesh grid must be 1–32 by 1–32.".into())}
 if !img.pixels().any(|p|p.0[3]>0){return Err("The attachment is completely transparent.".into())}
 if let Ok(mesh)=auto_fit_impl(img,cols,rows){let q=mesh_quality(&mesh);
  if q.faces>0&&q.median_min_angle>=12.&&q.skinny_faces*4<=q.faces&&q.min_angle>=0.35{return Ok(AutoMesh{mesh,grid_fallback:false})}
 }
 let mesh=grid_mesh(img.width(),img.height(),cols,rows)?;Ok(AutoMesh{mesh,grid_fallback:true})
}
pub fn auto_mesh(img:&RgbaImage,cols:u32,rows:u32)->Result<Mesh>{Ok(auto_mesh_report(img,cols,rows)?.mesh)}
/// Build the new control point from the actual triangle's barycentric weights.
/// For mixed weighted/unweighted vertices a slot fallback maps unweighted
/// positions into slot bone local coordinates. Per-influence weighted sums
/// preserve barycentric position under any pose, with no discarded influence.
pub fn interpolate_vertex(mesh:&Mesh,triangle:usize,bary:[f32;3],slot:Option<(&str,glam::Affine2)>)->Result<Vertex>{
 if bary.iter().any(|x|!x.is_finite()||*x<0.002||*x>0.998)||(bary.iter().sum::<f32>()-1.).abs()>1e-4{return Err("Click inside a triangle, not directly on an edge.".into())}
 let indices=mesh.triangles.get(triangle*3..triangle*3+3).ok_or("Missing triangle")?;
 let verts:Vec<_>=indices.iter().map(|&i|mesh.vertices.get(i as usize).ok_or_else(||"Invalid mesh index".to_owned())).collect::<Result<_>>()?;
 let mut out=Vertex{x:0.,y:0.,u:0.,v:0.,weights:vec![]};let weighted=verts.iter().any(|v|!v.weights.is_empty());
 let mut sums:BTreeMap<Id,(f32,Vec2)>=BTreeMap::new();
 for (v,b) in verts.iter().zip(bary){out.x+=v.x*b;out.y+=v.y*b;out.u+=v.u*b;out.v+=v.v*b;
  if !weighted{continue}
  if v.weights.is_empty(){let (bone,att)=slot.ok_or("Slot bind required for mixed weights")?;let entry=sums.entry(bone.into()).or_default();entry.0+=b;entry.1+=att.transform_point2(vertex_point(v))*b;}
  else{for w in &v.weights{let weight=w.weight*b;if weight<=0.{continue}let entry=sums.entry(w.bone.clone()).or_default();entry.0+=weight;entry.1+=Vec2::new(w.x,w.y)*weight;}}
 }
 if sums.len()>16{return Err("The new vertex would exceed 16 bone influences. Simplify neighbouring weights first.".into())}
 let total=sums.values().map(|v|v.0).sum::<f32>();
 if weighted{for (bone,(weight,p)) in sums{if weight>0.{let v=p/weight;out.weights.push(Weight{bone,weight:weight/total,x:v.x,y:v.y});}}}
 Ok(out)
}
fn split_triangle(mesh:&mut Mesh,triangle:usize,v:Vertex)->Result<usize>{
 if mesh.vertices.len()>=MAX_VERTICES{return Err("Mesh vertex limit reached.".into())}
 let at=triangle.checked_mul(3).ok_or("Triangle limit")?;let t=mesh.triangles.get(at..at+3).ok_or("Missing triangle")?;let (a,b,c)=(t[0],t[1],t[2]);
 let i=mesh.vertices.len();mesh.vertices.push(v);mesh.triangles[at..at+3].copy_from_slice(&[a,b,i as u32]);mesh.triangles.extend([b,c,i as u32,c,a,i as u32]);Ok(i)
}
/// Topology consistency (linear in vertices + triangles): no unused vertex,
/// duplicate or degenerate face, >2 faces per edge or disconnected component.
pub fn validate_topology(mesh:&Mesh)->Result<()>{
 let n=mesh.vertices.len();if n<3||n>MAX_VERTICES||mesh.triangles.is_empty()||mesh.triangles.len()%3!=0||mesh.triangles.len()>MAX_VERTICES*6{return Err("Invalid mesh topology.".into())}
 let mut edges:HashMap<(usize,usize),u8>=HashMap::new();let mut faces=HashSet::new();let mut neighbors=vec![Vec::new();n];
 for tri in mesh.triangles.chunks_exact(3){let [a,b,c]=[tri[0]as usize,tri[1]as usize,tri[2]as usize];if a>=n||b>=n||c>=n||a==b||b==c||a==c{return Err("Invalid triangle indices.".into())}
  if cross(vertex_point(&mesh.vertices[a]),vertex_point(&mesh.vertices[b]),vertex_point(&mesh.vertices[c])).abs()<=AREA_EPS{return Err("A triangle would collapse.".into())}
  let mut f=[a,b,c];f.sort_unstable();if !faces.insert(f){return Err("Duplicate mesh triangle.".into())}
  for (x,y) in [(a,b),(b,c),(c,a)]{let k=if x<y{(x,y)}else{(y,x)};let e=edges.entry(k).or_default();*e+=1;if *e>2{return Err("Non-manifold mesh edge.".into())}neighbors[x].push(y);neighbors[y].push(x);}
 }
 let mut boundary=vec![0u8;n];let mut boundary_edges=Vec::new();for ((a,b),count) in edges{if count==1{boundary[a]=boundary[a].saturating_add(1);boundary[b]=boundary[b].saturating_add(1);boundary_edges.push((a,b));}}if boundary.iter().any(|&d|d!=0&&d!=2){return Err("Non-manifold boundary vertex.".into())}if boundary_edges.len()>2048{return Err("Mesh boundary exceeds the topology-edit complexity limit.".into())}
 for (i,&(a,b)) in boundary_edges.iter().enumerate(){for &(c,d) in &boundary_edges[i+1..]{if a==c||a==d||b==c||b==d{continue}if intersects(vertex_point(&mesh.vertices[a]),vertex_point(&mesh.vertices[b]),vertex_point(&mesh.vertices[c]),vertex_point(&mesh.vertices[d])){return Err("Mesh boundary would cross itself.".into())}}}

 let mut seen=vec![false;n];let mut queue=VecDeque::from([0]);seen[0]=true;while let Some(i)=queue.pop_front(){for &j in &neighbors[i]{if !seen[j]{seen[j]=true;queue.push_back(j)}}}
 if seen.iter().any(|v|!*v){return Err("Mesh must remain connected with no loose vertices.".into())}Ok(())
}
fn remove_vertex(mesh:&mut Mesh,index:usize)->Result<()>{
 if index>=mesh.vertices.len()||mesh.vertices.len()<=3{return Err("Keep at least three mesh vertices.".into())}
 let mut opposite:HashMap<usize,Vec<usize>>=HashMap::new();let mut removed=0;let mut keep=Vec::with_capacity(mesh.triangles.len());
 for tri in mesh.triangles.chunks_exact(3){let q=[tri[0]as usize,tri[1]as usize,tri[2]as usize];if q.contains(&index){
  let p:Vec<_>=q.into_iter().filter(|&i|i!=index).collect();if p.len()!=2{return Err("Invalid incident face.".into())}
  opposite.entry(p[0]).or_default().push(p[1]);opposite.entry(p[1]).or_default().push(p[0]);removed+=1;
 }else{keep.extend_from_slice(tri);}}
 if removed==0||opposite.values().any(|n|n.len()>2){return Err("Invalid/non-manifold vertex neighborhood.".into())}
 let ends:Vec<_>=opposite.iter().filter(|(_,n)|n.len()==1).map(|(&i,_)|i).collect();
 if ends.is_empty(){
  if opposite.len()<3||opposite.len()>MAX_OUTLINE{return Err("Vertex neighborhood is too complex.".into())}
  let start=*opposite.keys().min().unwrap();let mut ring=vec![start];let mut prev=usize::MAX;let mut current=start;
  loop{let next=*opposite[&current].iter().filter(|&&i|i!=prev).min().ok_or("Broken mesh ring")?;if next==start{break}if ring.contains(&next)||ring.len()>=opposite.len(){return Err("Broken mesh ring".into())}ring.push(next);prev=current;current=next;}
  if ring.len()!=opposite.len(){return Err("Vertex neighborhood is disconnected.".into())}
  let points=ring.iter().map(|&i|vertex_point(&mesh.vertices[i])).collect::<Vec<_>>();
  let mut cavity=Mesh{vertices:ring.iter().map(|&i|mesh.vertices[i].clone()).collect(),triangles:triangulate_outline(&points)?};improve_triangulation(&mut cavity)?;keep.extend(cavity.triangles.iter().map(|&i|ring[i as usize]as u32));
 }else if ends.len()!=2{return Err("Vertex is not a simple boundary point.".into())}
 // A boundary vertex removes its incident border fan, leaving the opposite
 // edge chain as the new contour. Reject if that creates loose/disjoint art.
 mesh.vertices.remove(index);for i in &mut keep{if *i as usize>index{*i-=1}}mesh.triangles=keep;validate_topology(mesh)
}

impl Project{
 /// Replacing topology may invalidate skin weights and deform keys. Require
 /// explicit user confirmation; callers retain an undo snapshot as well.
 pub fn replace_mesh(&mut self,attachment:&str,mesh:Option<Mesh>,confirmed:bool)->Result<()>{
  let old=self.scene.attachment(attachment).ok_or("Missing attachment")?;
  let has_weights=old.mesh.as_ref().is_some_and(|m|m.vertices.iter().any(|v|!v.weights.is_empty()));
  let has_deform=self.scene.animations.iter().any(|a|a.deform_tracks.iter().any(|t|t.attachment==attachment));
  if (has_weights||has_deform)&&!confirmed{return Err("Replacing this mesh removes its weights and deform keys. Confirm to continue.".into())}
  if let Some(m)=&mesh{validate_topology(m)?}
  let mut next=self.clone();next.scene.attachments.iter_mut().find(|a|a.id==attachment).unwrap().mesh=mesh;
  for a in &mut next.scene.animations{a.deform_tracks.retain(|t|t.attachment!=attachment);}
  next.synchronize_version();next.validate()?;*self=next;Ok(())
 }
 pub fn insert_mesh_vertex(&mut self,attachment:&str,triangle:usize,bary:[f32;3])->Result<usize>{
  let a=self.scene.attachment(attachment).ok_or("Missing attachment")?;let s=self.scene.slot(&a.slot).ok_or("Missing slot")?;let mesh=a.mesh.as_ref().ok_or("Create a mesh first.")?;
  let v=interpolate_vertex(mesh,triangle,bary,Some((&s.bone,a.transform.affine())))?;
  let indices=mesh.triangles[triangle*3..triangle*3+3].try_into().map_err(|_|"Missing triangle")?;let indices:[u32;3]=indices;
  let mut next=self.clone();let mesh=next.scene.attachments.iter_mut().find(|a|a.id==attachment).unwrap().mesh.as_mut().unwrap();let i=split_triangle(mesh,triangle,v)?;validate_topology(mesh)?;
  for clip in &mut next.scene.animations{for track in &mut clip.deform_tracks{if track.attachment!=attachment{continue}for key in &mut track.keys{let data=Arc::make_mut(&mut key.value);let mut value=[0.,0.];for (j,b) in indices.into_iter().zip(bary){let x=data.get(j as usize).ok_or("Deform key topology mismatch")?;value[0]+=x[0]*b;value[1]+=x[1]*b;}data.push(value);}}}
  next.validate()?;*self=next;Ok(i)
 }
 pub fn remove_mesh_vertex(&mut self,attachment:&str,index:usize)->Result<()>{
  let mut next=self.clone();let a=next.scene.attachments.iter_mut().find(|a|a.id==attachment).ok_or("Missing attachment")?;let m=a.mesh.as_mut().ok_or("Create a mesh first.")?;remove_vertex(m,index)?;
  for clip in &mut next.scene.animations{for track in &mut clip.deform_tracks{if track.attachment!=attachment{continue}for key in &mut track.keys{if index>=key.value.len(){return Err("Deform key topology mismatch".into())}Arc::make_mut(&mut key.value).remove(index);}}}
  next.validate()?;*self=next;Ok(())
 }
}

/// Paint one normalized influence while keeping the vertex's current position
/// fixed. Existing weight-local coordinates are regenerated at the current
/// setup pose, so a brush stroke never stretches or moves rest artwork.
pub fn paint_weight(v:&mut Vertex,slot_bone:&str,bone:&str,strength:f32,erase:bool,attachment_world:glam::Affine2,rig:&RigMap,pose:&Pose)->Result<()>{
 if !strength.is_finite(){return Err("Invalid brush strength.".into())}
 let strength=strength.clamp(0.,1.);if strength<=0.{return Ok(())}
 if rig.by_id.get(bone).is_none(){return Err("Unknown weight bone.".into())}
 let mut weights:Vec<(Id,f32)>=if v.weights.is_empty(){vec![(slot_bone.into(),1.)]}else{v.weights.iter().map(|w|(w.bone.clone(),w.weight)).collect()};
 let old=weights.iter().find(|(id,_)|id==bone).map_or(0.,|(_,w)|*w);let goal=if erase{old*(1.-strength)}else{old+(1.-old)*strength};
 if (goal-old).abs()<1e-6{return Ok(())}
 weights.retain(|(id,_)|id!=bone);let other=weights.iter().map(|(_,w)|*w).sum::<f32>();
 if other>0.0001{for (_,w)in &mut weights{*w=*w/other*(1.-goal)}if goal>0.0001{weights.push((bone.into(),goal));}}
 else if erase{if bone!=slot_bone{weights.push((slot_bone.into(),1.-goal));if goal>0.0001{weights.push((bone.into(),goal));}}else if goal>0.0001{weights.push((bone.into(),1.));}}
 else{weights.push((bone.into(),1.));}
 weights.retain(|(_,w)|*w>0.0001);
 bind_vertex(v,attachment_world,rig,pose,&weights)
}

/// Test local winding before moving a mesh control point. Reject a drag that
/// folds/collapses an incident face instead of corrupting the bind mesh.
pub fn incident_triangles(mesh:&Mesh,index:usize)->Vec<[usize;3]>{mesh.triangles.chunks_exact(3).filter(|t|t.contains(&(index as u32))).map(|t|[t[0]as usize,t[1]as usize,t[2]as usize]).collect()}
pub fn validate_vertex_move(mesh:&Mesh,index:usize,p:Vec2)->Result<()>{validate_move_with_incident(mesh,index,p,&incident_triangles(mesh,index))}
pub fn validate_move_with_incident(mesh:&Mesh,index:usize,p:Vec2,incident:&[[usize;3]])->Result<()>{
 if index>=mesh.vertices.len()||!p.is_finite(){return Err("Invalid mesh vertex.".into())}
 for &q in incident{
  let old=q.map(|i|vertex_point(&mesh.vertices[i]));let new=q.map(|i|if i==index{p}else{vertex_point(&mesh.vertices[i])});
  let a=cross(old[0],old[1],old[2]);let b=cross(new[0],new[1],new[2]);if b.abs()<=AREA_EPS||a.signum()!=b.signum(){return Err("Moving this vertex would fold or collapse a triangle.".into())}
 }Ok(())
}
/// Unique cached wire edges. Boundary flag distinguishes the actual outline
/// from internal triangulation, built only when the topology changes.
pub fn wire_edges(indices:&[u32])->Vec<(u32,u32,bool)>{
 let mut edges:BTreeMap<(u32,u32),u8>=BTreeMap::new();for t in indices.chunks_exact(3){for (a,b) in [(t[0],t[1]),(t[1],t[2]),(t[2],t[0])]{let k=(a.min(b),a.max(b));let e=edges.entry(k).or_default();*e=e.saturating_add(1);}}
 edges.into_iter().map(|((a,b),n)|(a,b,n==1)).collect()
}
