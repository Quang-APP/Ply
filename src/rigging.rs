//! Making a skeleton from a drawing that was cut into parts, moving joints without moving the drawing, and
//! tying a mesh to its bones. Plain operations on a project; the editor wraps each in one undo step.
use crate::{document::Project, mesh_edit, model::*};
use glam::{Affine2, Vec2};
use std::collections::{BTreeMap, BinaryHeap, HashMap, HashSet};

impl Project {
    /// Gives a bone another resting place in the world. What hangs on it (artwork, meshes, child bones, paths)
    /// stays exactly where it is; keys that were already set keep their distance from the rest pose.
    pub fn rebase_bone(&mut self, id: &str, origin: Vec2, angle: f32, length: f32) -> Result<()> {
        let rig = self.scene.validate()?;
        let pose = rig.evaluate(&self.scene, None, 0., false);
        let &i = rig.by_id.get(id).ok_or("Unknown bone")?;
        let up = rig.parent[i].map_or(Affine2::IDENTITY, |p| pose.world[p]);
        let old = pose.world[i];
        if up.matrix2.determinant().abs() < 1e-6 || old.matrix2.determinant().abs() < 1e-6 { return Err("Singular transform".into()); }
        let before = self.scene.bones[i].rest;
        let mut rest = before;
        let p = up.inverse().transform_point2(origin);
        let d = up.inverse().transform_vector2(Vec2::from_angle(angle));
        (rest.x, rest.y) = (p.x, p.y);
        // The same turn, however often it was turned around before.
        rest.rotation = before.rotation + wrap(d.y.atan2(d.x) - before.rotation);
        if !rest.valid() || !length.is_finite() || length < 0. { return Err("Invalid transform".into()); }
        let fix = (up * rest.affine()).inverse() * old;
        self.scene.bones[i].rest = rest;
        self.scene.bones[i].length = length;
        let mut moved = vec![(id.to_string(), before, rest)];
        for b in self.scene.bones.iter_mut().filter(|b| b.parent.as_deref() == Some(id)) {
            let was = b.rest;
            b.rest = Transform::from_affine(fix * was.affine())?;
            b.rest.rotation = was.rotation + wrap(b.rest.rotation - was.rotation);
            moved.push((b.id.clone(), was, b.rest));
        }
        let slots: HashSet<Id> = self.scene.slots.iter().filter(|s| s.bone == id).map(|s| s.id.clone()).collect();
        for a in &mut self.scene.attachments {
            if slots.contains(&a.slot) { a.transform = Transform::from_affine(fix * a.transform.affine())?; }
            for w in a.mesh.iter_mut().flat_map(|m| &mut m.vertices).flat_map(|v| &mut v.weights).filter(|w| w.bone == id) { let p = fix.transform_point2(Vec2::new(w.x, w.y)); (w.x, w.y) = (p.x, p.y); }
        }
        for c in &mut self.scene.path_constraints { for q in &mut c.points {
            if q.bone == id { let p = fix.transform_point2(Vec2::new(q.x, q.y)); (q.x, q.y) = (p.x, p.y); }
            for w in q.weights.iter_mut().filter(|w| w.bone == id) { let p = fix.transform_point2(Vec2::new(w.x, w.y)); (w.x, w.y) = (p.x, p.y); }
        } }
        for c in self.scene.clipping.iter_mut().filter(|c| c.bone == id) { for q in &mut c.polygon { *q = fix.transform_point2(Vec2::from_array(*q)).to_array(); } }
        for (bone, a, b) in moved { for t in self.scene.animations.iter_mut().flat_map(|a| &mut a.tracks).filter(|t| t.bone == bone) {
            let d = match t.property { Property::X => b.x - a.x, Property::Y => b.y - a.y, Property::Rotation => b.rotation - a.rotation, _ => 0. };
            if d != 0. { for k in &mut t.keys { k.value += d; } }
        } }
        Ok(())
    }
    /// Moves the joint a bone starts at. Its tip stays where it is, so the bone points to the same place.
    pub fn move_joint(&mut self, id: &str, to: Vec2) -> Result<()> {
        let (a, b, len) = self.bone_line(id)?;
        if len <= 0. { return self.rebase_bone(id, to, (b - a).to_angle(), 0.); }
        let d = b - to;
        if d.length() < 1. { return Err("Too close to the other end of the bone.".into()); }
        let k = len / a.distance(b).max(1e-6);
        self.rebase_bone(id, to, d.to_angle(), d.length() * k)
    }
    /// Points a bone to another place and makes it as long as that takes. Nothing else moves.
    pub fn move_tip(&mut self, id: &str, to: Vec2) -> Result<()> {
        let (a, b, len) = self.bone_line(id)?;
        let d = to - a;
        if d.length() < 1. { return Err("Too close to the other end of the bone.".into()); }
        let k = if len > 0. { len / a.distance(b).max(1e-6) } else { 1. };
        self.rebase_bone(id, a, d.to_angle(), d.length() * k)
    }
    pub(crate) fn bone_line(&self, id: &str) -> Result<(Vec2, Vec2, f32)> {
        let rig = self.scene.validate()?;
        let pose = rig.evaluate(&self.scene, None, 0., false);
        let &i = rig.by_id.get(id).ok_or("Unknown bone")?;
        let l = self.scene.bones[i].length;
        Ok((pose.world[i].translation, pose.world[i].transform_point2(Vec2::new(if l > 0. { l } else { 1. }, 0.)), l))
    }

    /// A bone for every linked part that came with a joint and has none yet, hung together the way the parts
    /// are, each part tied to its own. Answers how many bones were made.
    pub fn skeleton_from_joints(&mut self, link: usize) -> Result<usize> {
        let l = self.links.get(link).ok_or("Unknown Smock link")?.clone();
        let parts: Vec<_> = l.assets.iter().filter(|a| a.joint.is_some()).cloned().collect();
        let root = self.scene.bones.first().ok_or("Rig has no bones")?.id.clone();
        let of: HashMap<&str, usize> = parts.iter().enumerate().map(|(i, a)| (a.asset_id.as_str(), i)).collect();
        let parent = |i: usize| parts[i].parent.as_deref().and_then(|p| of.get(p).copied()).filter(|p| *p != i);
        // Parents first; whatever goes round in a circle hangs on the root.
        let mut order: Vec<usize> = vec![];
        let mut done = vec![false; parts.len()];
        while order.len() < parts.len() {
            let n = order.len();
            for i in 0..parts.len() { if !done[i] && parent(i).is_none_or(|p| done[p]) { done[i] = true; order.push(i); } }
            if order.len() == n { let i = done.iter().position(|d| !d).unwrap(); done[i] = true; order.push(i); }
        }
        // The ground under the figure is a good place for the root: that is where a game puts it down.
        let fresh = self.scene.bones.len() == 1 && self.scene.animations.is_empty();
        let box_ = parts.iter().map(|a| (Vec2::new(a.source_x as f32, a.source_y as f32), Vec2::new(a.width as f32, a.height as f32))).fold((Vec2::INFINITY, Vec2::NEG_INFINITY), |(lo, hi), (p, s)| (lo.min(p), hi.max(p + s)));
        if fresh && order.len() > 1 && box_.0.is_finite() {
            let x = order.iter().find(|i| parent(**i).is_none()).and_then(|i| parts[*i].joint).map_or((box_.0.x + box_.1.x) * 0.5, |j| j[0]);
            self.rebase_bone(&root, Vec2::new(x, box_.1.y), 0., 0.)?;
        }
        let mut made = 0;
        let mut bones: HashMap<usize, Id> = HashMap::new();
        for (i, a) in parts.iter().enumerate() { if let Some(b) = &a.bone && self.scene.bone(b).is_some() { bones.insert(i, b.clone()); } }
        for i in order {
            if bones.contains_key(&i) { continue; }
            let a = &parts[i];
            let at = Vec2::from_array(a.joint.unwrap());
            let children: Vec<Vec2> = (0..parts.len()).filter(|c| parent(*c) == Some(i)).filter_map(|c| parts[c].joint).map(Vec2::from_array).collect();
            let tip = self.tip_of(&a.attachment, a, at, &children);
            let up = parent(i).and_then(|p| bones.get(&p).cloned()).unwrap_or_else(|| root.clone());
            let name = self.free_bone_name(&self.scene.attachment(&a.attachment).map_or("Bone".to_string(), |x| x.name.clone()));
            let id = self.add_bone(name, Some(up), at, tip)?;
            if let Some(s) = self.scene.attachment(&a.attachment).map(|x| x.slot.clone()) && self.scene.slot(&s).is_some_and(|s| s.bone == root) { self.rebind_slot(&s, &id)?; }
            if let Some(x) = self.links[link].assets.iter_mut().find(|x| x.asset_id == a.asset_id) { x.bone = Some(id.clone()); }
            bones.insert(i, id);
            made += 1;
        }
        self.scene.validate()?;
        Ok(made)
    }
    pub(crate) fn free_bone_name(&self, name: &str) -> String {
        let taken = |n: &str| self.scene.bones.iter().any(|b| b.name == n);
        if !taken(name) { return name.into(); }
        (2..).map(|i| format!("{name} {i}")).find(|n| !taken(n)).unwrap()
    }
    /// Where a bone should end: at the joint of what follows, or at the far end of its picture.
    fn tip_of(&self, attachment: &str, a: &crate::document::LinkedAsset, at: Vec2, children: &[Vec2]) -> Vec2 {
        let corner = Vec2::new(a.source_x as f32, a.source_y as f32);
        let far = self.scene.attachment(attachment).and_then(|x| self.textures.get(&x.texture)).and_then(|t| t.decode().ok()).and_then(|img| {
            let (w, h) = img.dimensions();
            let step = (w.max(h) / 160).max(1);
            let pts: Vec<Vec2> = (0..h).step_by(step as usize).flat_map(|y| (0..w).step_by(step as usize).map(move |x| (x, y))).filter(|(x, y)| img.get_pixel(*x, *y)[3] > 60).map(|(x, y)| corner + Vec2::new(x as f32 + 0.5, y as f32 + 0.5)).collect();
            let mid = pts.iter().sum::<Vec2>() / pts.len().max(1) as f32;
            let d = (mid - at).normalize_or(Vec2::NEG_Y);
            let t = pts.iter().map(|p| (*p - at).dot(d)).fold(0f32, f32::max);
            (t > 4.).then_some(at + d * t * 0.92)
        }).unwrap_or(at + Vec2::new(0., -(a.height as f32 * 0.5).max(8.)));
        // One thing follows: the bone reaches to it, unless it sits right beside its own joint.
        let good: Vec<Vec2> = children.iter().copied().filter(|c| c.distance(at) > far.distance(at) * 0.3 && c.distance(at) > 4.).collect();
        match good.len() {
            0 => far,
            1 => good[0],
            // A body with arms, legs and a head: up to the neck, the highest joint in the middle.
            _ => { let top = good.iter().copied().filter(|c| c.y < at.y - 4.).min_by(|a, b| a.y.total_cmp(&b.y)); top.unwrap_or(far) }
        }
    }

    /// Gives a bone one more joint, so that an arm drawn in one piece bends at the elbow. What hung on it beyond
    /// that place hangs on the new bone, and its pictures get a mesh that bends there. Nothing moves until it is posed.
    pub fn add_joint(&mut self, id: &str, near: Vec2) -> Result<Id> {
        let rig = self.scene.validate()?;
        let pose = rig.evaluate(&self.scene, None, 0., false);
        let i = *rig.by_id.get(id).ok_or("Unknown bone")?;
        let (name, length) = (self.scene.bones[i].name.clone(), self.scene.bones[i].length);
        if length < 4. { return Err("This bone is too short for another joint.".into()); }
        if self.scene.constraints.iter().any(|c| c.upper == id || c.lower == id) || self.scene.live_ik.iter().any(|c| c.upper == id || c.lower.as_deref() == Some(id)) { return Err("Remove the IK constraint before changing its chain.".into()); }
        let t = pose.world[i].inverse().transform_point2(near).x.clamp(length * 0.1, length * 0.9);
        let new = self.id("bone");
        for b in self.scene.bones.iter_mut().filter(|b| b.parent.as_deref() == Some(id) && b.rest.x >= t - 0.5) {
            b.parent = Some(new.clone());
            b.rest.x -= t;
            for a in &mut self.scene.animations { for k in a.tracks.iter_mut().filter(|k| k.bone == b.id && k.property == Property::X) { for k in &mut k.keys { k.value -= t; } } }
        }
        // Tail, Tail 2, Tail 3.
        let stem = name.rsplit_once(' ').filter(|(a, n)| !a.is_empty() && n.len() < 4 && n.parse::<u32>().is_ok()).map_or(name.as_str(), |(a, _)| a);
        let mut free = (2..).map(|n| format!("{stem} {n}")).find(|n| self.scene.bones.iter().all(|b| b.name != *n)).unwrap();
        // The names Smock gives, in both languages.
        for (up, low) in [("Upper", "Lower"), ("Bắp tay", "Cẳng tay"), ("Đùi", "Cẳng chân")] {
            if let Some(r) = name.strip_prefix(up).filter(|r| r.is_empty() || r.starts_with(' ')) { let low = format!("{low}{r}"); if self.scene.bones.iter().all(|b| b.name != low) { free = low; } }
        }
        self.scene.bones[i].length = t;
        self.scene.bones.insert(i + 1, Bone { id: new.clone(), name: free, parent: Some(id.into()), rest: Transform::at(t, 0., 0.), length: length - t });
        let own: Vec<Id> = self.scene.slots.iter().filter(|s| s.bone == id).map(|s| s.id.clone()).collect();
        let pics: Vec<(Id, String, u32, u32, bool)> = self.scene.attachments.iter().filter(|a| own.contains(&a.slot) || a.mesh.as_ref().is_some_and(|m| m.vertices.iter().any(|v| v.weights.iter().any(|w| w.bone == id)))).map(|a| (a.id.clone(), a.texture.clone(), a.width, a.height, a.mesh.is_some())).collect();
        let (from, bend, to) = (pose.world[i].translation, pose.world[i].transform_point2(Vec2::new(t, 0.)), pose.world[i].transform_point2(Vec2::new(length, 0.)));
        for (a, tex, w, h, has) in pics {
            if !has {
                let img = self.textures.get(&tex).ok_or("Missing texture")?.decode()?;
                let n = |v: u32| (v as f32 / (w.max(h) as f32 / 7.)).round().clamp(3., 8.) as u32;
                let pic = self.scene.attachments.iter().find(|x| x.id == a).unwrap();
                let slot = self.scene.slot(&pic.slot).ok_or("Unknown slot")?;
                let back = pose.slot_transform(&rig, slot, pic).ok_or("Unknown slot")?.inverse();
                let size = Vec2::new(w as f32, h as f32);
                let local = |p: Vec2| back.transform_point2(p) / size * Vec2::new(img.width() as f32, img.height() as f32);
                let mut m = mesh_edit::limb_mesh(&img, local(from), local(to), &[local(bend)]).or_else(|_| mesh_edit::auto_mesh(&img, n(w), n(h)))?;
                for v in &mut m.vertices { (v.x, v.y) = (v.u * w as f32, v.v * h as f32); }
                self.scene.attachments.iter_mut().find(|x| x.id == a).unwrap().mesh = Some(m);
            }
            self.auto_weights(&a)?;
        }
        self.scene.validate()?;
        Ok(new)
    }

    /// Ties every vertex of a mesh to the bones that run through it: by how far each bone is, measured inside
    /// the mesh, so that a leg never pulls at the other leg. Without such a bone it follows its own slot.
    pub fn auto_weights(&mut self, attachment: &str) -> Result<usize> { self.weights_of(attachment, None) }
    /// The same, with only some bones to choose from.
    pub fn weights_of(&mut self, attachment: &str, only: Option<&[Id]>) -> Result<usize> {
        let rig = self.scene.validate()?;
        let pose = rig.evaluate(&self.scene, None, 0., false);
        let ai = self.scene.attachments.iter().position(|a| a.id == attachment).ok_or("Unknown attachment")?;
        let a = &self.scene.attachments[ai];
        let slot = self.scene.slot(&a.slot).ok_or("Unknown slot")?.clone();
        let world = pose.slot_transform(&rig, &slot, a).ok_or("Unknown slot")?;
        let mesh = a.mesh.as_ref().ok_or("Create a mesh first.")?;
        let at: Vec<Vec2> = mesh.vertices.iter().map(|v| world.transform_point2(Vec2::new(v.x, v.y))).collect();
        let tri: Vec<[usize; 3]> = mesh.triangles.chunks_exact(3).map(|t| [t[0] as usize, t[1] as usize, t[2] as usize]).collect();
        let bones: Vec<(Id, Vec2, Vec2)> = self.scene.bones.iter().enumerate().filter(|(_, b)| b.length > 0.5 && only.is_none_or(|o| o.contains(&b.id))).map(|(i, b)| (b.id.clone(), pose.world[i].translation, pose.world[i].transform_point2(Vec2::new(b.length, 0.)))).collect();
        let (ids, w) = weigh(&at, &tri, &bones, &slot.bone);
        let used = ids.len();
        let mut vertices = mesh.vertices.clone();
        for (v, w) in vertices.iter_mut().zip(w) {
            let list: Vec<(Id, f32)> = ids.iter().cloned().zip(w).filter(|x| x.1 > 0.).collect();
            bind_vertex(v, world, &rig, &pose, if used == 1 && list.len() == 1 && list[0].0 == slot.bone { &[] } else { &list })?;
        }
        self.scene.attachments[ai].mesh.as_mut().unwrap().vertices = vertices;
        Ok(used)
    }
}

fn wrap(a: f32) -> f32 { (a + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI }
pub(crate) fn to_line(p: Vec2, a: Vec2, b: Vec2) -> Vec2 { let d = b - a; a + d * ((p - a).dot(d) / d.length_squared().max(1e-9)).clamp(0., 1.) }
fn neighbours(n: usize, tri: &[[usize; 3]]) -> Vec<Vec<usize>> {
    let mut v = vec![vec![]; n];
    for t in tri { for k in 0..3 { let (a, b) = (t[k], t[(k + 1) % 3]); v[a].push(b); v[b].push(a); } }
    for l in &mut v { l.sort_unstable(); l.dedup(); }
    v
}
/// Is this point inside one of the triangles?
struct Inside<'a> { at: &'a [Vec2], tri: &'a [[usize; 3]], boxes: Vec<(Vec2, Vec2)> }
impl<'a> Inside<'a> {
    fn new(at: &'a [Vec2], tri: &'a [[usize; 3]]) -> Self { Self { at, tri, boxes: tri.iter().map(|t| (at[t[0]].min(at[t[1]]).min(at[t[2]]), at[t[0]].max(at[t[1]]).max(at[t[2]]))).collect() } }
    fn has(&self, p: Vec2) -> bool {
        self.tri.iter().zip(&self.boxes).any(|(t, (lo, hi))| {
            if p.x < lo.x - 0.01 || p.y < lo.y - 0.01 || p.x > hi.x + 0.01 || p.y > hi.y + 0.01 { return false; }
            let [a, b, c] = t.map(|i| self.at[i]);
            let (x, y, z) = ((b - a).perp_dot(p - a), (c - b).perp_dot(p - b), (a - c).perp_dot(p - c));
            let e = ((b - a).length() + (c - a).length()) * 0.02;
            x >= -e && y >= -e && z >= -e || x <= e && y <= e && z <= e
        })
    }
}
/// How much each of some bones holds each vertex. The bones that count are those that run through the mesh.
fn weigh(at: &[Vec2], tri: &[[usize; 3]], bones: &[(Id, Vec2, Vec2)], own: &str) -> (Vec<Id>, Vec<Vec<f32>>) {
    let inside = Inside::new(at, tri);
    let mut use_: Vec<&(Id, Vec2, Vec2)> = bones.iter().filter(|(_, a, b)| { let n = 16; (0..n).filter(|i| inside.has(a.lerp(*b, (*i as f32 + 0.5) / n as f32))).count() * 4 >= n }).collect();
    if use_.is_empty() { return (vec![own.into()], vec![vec![1.]; at.len()]); }
    if use_.len() > 64 { use_.truncate(64); }
    let next = neighbours(at.len(), tri);
    let mut far: Vec<Vec<f32>> = vec![];
    for (_, a, b) in &use_ {
        // Past the end of a bone counts double, so a cheek goes with the head above the neck and not with the chest.
        let along = (*b - *a).normalize_or_zero();
        let reach = |p: Vec2, q: Vec2| { let d = p - q; let o = d.dot(along); let s = d.perp_dot(along); (s * s + o * o * 4.).sqrt() };
        // Straight to the bone where the way runs inside the mesh, otherwise around along its edges.
        let mut d: Vec<f32> = at.iter().map(|p| { let q = to_line(*p, *a, *b); let n = ((p.distance(q) / 6.) as usize).clamp(3, 24); if (1..n).all(|i| inside.has(p.lerp(q, i as f32 / n as f32))) { reach(*p, q) } else { f32::INFINITY } }).collect();
        if d.iter().all(|d| d.is_infinite()) { for (d, p) in d.iter_mut().zip(at) { *d = p.distance(to_line(*p, *a, *b)); } }
        #[derive(PartialEq)] struct At(f32, usize);
        impl Eq for At {} impl Ord for At { fn cmp(&self, o: &Self) -> std::cmp::Ordering { o.0.total_cmp(&self.0).then(self.1.cmp(&o.1)) } } impl PartialOrd for At { fn partial_cmp(&self, o: &Self) -> Option<std::cmp::Ordering> { Some(self.cmp(o)) } }
        let mut todo: BinaryHeap<At> = d.iter().enumerate().filter(|d| d.1.is_finite()).map(|(i, d)| At(*d, i)).collect();
        while let Some(At(x, i)) = todo.pop() { if x > d[i] { continue; } for &j in &next[i] { let y = x + at[i].distance(at[j]); if y < d[j] { d[j] = y; todo.push(At(y, j)); } } }
        far.push(d);
    }
    let mut w: Vec<Vec<f32>> = (0..at.len()).map(|i| {
        let least = far.iter().map(|d| d[i]).fold(f32::INFINITY, f32::min);
        // A vertex on a bone belongs to it; beside a joint two bones share it evenly.
        let soft = (least * 0.15).max(0.5);
        far.iter().map(|d| if d[i].is_finite() { ((least + soft) / (d[i] + soft)).powi(8) } else { 0. }).collect()
    }).collect();
    for l in &mut w { tidy(l); }
    // Softened over about half the width of a limb, however fine the mesh is.
    let wide = (0..at.len()).map(|i| far.iter().map(|d| d[i]).fold(f32::INFINITY, f32::min)).filter(|d| d.is_finite()).fold(0., f32::max);
    let (long, n) = next.iter().enumerate().flat_map(|(i, l)| l.iter().map(move |j| (i, *j))).fold((0., 0.), |(s, n), (i, j)| (s + at[i].distance(at[j]), n + 1.));
    let times = (wide / (long / f32::max(n, 1.)).max(1e-3) * 1.5).round().clamp(1., 4.) as usize;
    for _ in 0..times { let old = w.clone(); for (i, l) in w.iter_mut().enumerate() { blend(l, &old, &next[i], 0.5); tidy(l); } }
    (use_.iter().map(|b| b.0.clone()).collect(), w)
}
/// At most four that count, adding up to one.
fn tidy(l: &mut [f32]) {
    let mut s: Vec<f32> = l.to_vec(); s.sort_by(|a, b| b.total_cmp(a));
    let least = s.get(3).copied().unwrap_or(0.).max(s[0] * 0.02);
    for v in l.iter_mut() { if *v < least { *v = 0.; } }
    let t: f32 = l.iter().sum();
    if t > 0. { for v in l.iter_mut() { *v /= t; } }
}
fn blend(l: &mut [f32], old: &[Vec<f32>], by: &[usize], k: f32) { if by.is_empty() { return; } for (b, v) in l.iter_mut().enumerate() { let m = by.iter().map(|j| old[*j][b]).sum::<f32>() / by.len() as f32; *v += (m - *v) * k; } }

/// The smoothing brush: brings the weights of some vertices closer to those of their neighbours. `amount` is
/// how far, per vertex. Answers the vertices that changed.
pub fn smooth_weights(mesh: &Mesh, amount: &[(usize, f32)], own: &str, world: Affine2, rig: &RigMap, pose: &Pose) -> Result<Vec<(usize, Vertex)>> {
    let tri: Vec<[usize; 3]> = mesh.triangles.chunks_exact(3).map(|t| [t[0] as usize, t[1] as usize, t[2] as usize]).collect();
    let next = neighbours(mesh.vertices.len(), &tri);
    let list = |v: &Vertex| -> BTreeMap<Id, f32> { if v.weights.is_empty() { [(own.to_string(), 1.)].into() } else { v.weights.iter().map(|w| (w.bone.clone(), w.weight)).collect() } };
    let mut out = vec![];
    for &(i, k) in amount {
        let Some(v) = mesh.vertices.get(i) else { continue };
        if k <= 0. || next[i].is_empty() { continue; }
        let mut now = list(v);
        let n = next[i].len() as f32;
        let mut mean: BTreeMap<Id, f32> = BTreeMap::new();
        for &j in &next[i] { for (b, w) in list(&mesh.vertices[j]) { *mean.entry(b).or_default() += w / n; } }
        for b in mean.keys() { now.entry(b.clone()).or_default(); }
        let k = k.clamp(0., 1.);
        for (b, w) in &mut now { *w += (mean.get(b).copied().unwrap_or(0.) - *w) * k; }
        let mut l: Vec<(Id, f32)> = now.into_iter().filter(|w| w.1 > 0.004).collect();
        l.sort_by(|a, b| b.1.total_cmp(&a.1)); l.truncate(8);
        let mut v = v.clone();
        bind_vertex(&mut v, world, rig, pose, &l)?;
        out.push((i, v));
    }
    Ok(out)
}

/// A picture took another frame: the same paint, but its corner lies `by` pixels further and it is `new` large
/// now. Every pixel stays where it was on the figure, and so does a mesh.
pub fn reframe(a: &mut Attachment, by: Vec2, old: (u32, u32), new: (u32, u32)) {
    let k = Vec2::new(a.width as f32 / old.0.max(1) as f32, a.height as f32 / old.1.max(1) as f32);
    let p = a.transform.affine().transform_point2(by * k);
    (a.transform.x, a.transform.y) = (p.x, p.y);
    (a.width, a.height) = (((new.0 as f32 * k.x).round() as u32).clamp(1, MAX_DIM), ((new.1 as f32 * k.y).round() as u32).clamp(1, MAX_DIM));
    for v in a.mesh.iter_mut().flat_map(|m| &mut m.vertices) {
        (v.x, v.y) = (v.x - by.x * k.x, v.y - by.y * k.y);
        (v.u, v.v) = (v.x / a.width as f32, v.y / a.height as f32);
    }
}
impl Project {
    /// After new paint came in: a mesh that no longer covers the picture, or hangs over its edge, is laid anew
    /// and keeps the weights it had. Answers whether it had to be.
    pub fn refit_mesh(&mut self, attachment: &str) -> Result<bool> {
        let Some(ai) = self.scene.attachments.iter().position(|a| a.id == attachment) else { return Ok(false) };
        let a = &self.scene.attachments[ai];
        let Some(mesh) = &a.mesh else { return Ok(false) };
        let img = self.textures.get(&a.texture).ok_or("Missing texture")?.decode()?;
        let size = Vec2::new(a.width as f32, a.height as f32);
        let at: Vec<Vec2> = mesh.vertices.iter().map(|v| Vec2::new(v.x, v.y)).collect();
        let over = at.iter().any(|p| p.x < -0.01 || p.y < -0.01 || p.x > size.x + 0.01 || p.y > size.y + 0.01);
        let tri: Vec<[usize; 3]> = mesh.triangles.chunks_exact(3).map(|t| [t[0] as usize, t[1] as usize, t[2] as usize]).collect();
        let inside = Inside::new(&at, &tri);
        let step = (img.width().max(img.height()) / 96).max(1);
        let px = size / Vec2::new(img.width() as f32, img.height() as f32);
        let (mut all, mut out) = (0, 0);
        for y in (0..img.height()).step_by(step as usize) { for x in (0..img.width()).step_by(step as usize) { if img.get_pixel(x, y)[3] > 40 { all += 1; out += !inside.has(Vec2::new(x as f32 + 0.5, y as f32 + 0.5) * px) as usize; } } }
        if !over && out * 200 <= all { return Ok(false); }
        let rig = self.scene.validate()?;
        let pose = rig.evaluate(&self.scene, None, 0., false);
        let slot = self.scene.slot(&a.slot).ok_or("Unknown slot")?.clone();
        let world = pose.slot_transform(&rig, &slot, a).ok_or("Unknown slot")?;
        let keyed = self.scene.animations.iter().any(|x| x.deform_tracks.iter().any(|t| t.attachment == attachment));
        let old = mesh.clone();
        let weights = |v: &Vertex| -> Vec<(Id, f32)> { if v.weights.is_empty() { vec![(slot.bone.clone(), 1.)] } else { v.weights.iter().map(|w| (w.bone.clone(), w.weight)).collect() } };
        let plain = old.vertices.iter().all(|v| v.weights.is_empty());
        let mut new = if keyed {
            // Keys of a bent mesh count its points, so the points stay and only move back onto the picture.
            let mut m = old.clone();
            for v in &mut m.vertices { let p = Vec2::new(v.x, v.y).clamp(Vec2::ZERO, size); (v.x, v.y, v.u, v.v) = (p.x, p.y, p.x / size.x, p.y / size.y); v.weights.clear(); }
            if mesh_edit::validate_topology(&m).is_err() { return Err("The new picture is too different for the keyed mesh.".into()); }
            m
        } else {
            let n = (old.vertices.len() as f32).sqrt().round().clamp(4., 16.) as u32;
            let mut m = mesh_edit::auto_mesh(&img, n, n)?;
            for v in &mut m.vertices { (v.x, v.y) = (v.u * size.x, v.v * size.y); }
            m
        };
        if !plain { for (i, v) in new.vertices.iter_mut().enumerate() {
            let list = if keyed { weights(&old.vertices[i]) } else {
                // The nearest place on the old mesh tells who held it there.
                let p = Vec2::new(v.x, v.y);
                let (mut best, mut sum) = (f32::INFINITY, BTreeMap::<Id, f32>::new());
                for t in &tri {
                    let [a, b, c] = t.map(|i| at[i]);
                    let area = (b - a).perp_dot(c - a);
                    if area.abs() < 1e-6 { continue; }
                    let mut l = [(c - b).perp_dot(p - b) / area, (a - c).perp_dot(p - c) / area, (b - a).perp_dot(p - a) / area];
                    let mut d = 0.;
                    if l.iter().any(|x| *x < 0.) {
                        let (q, e) = [(a, b), (b, c), (c, a)].into_iter().map(|(a, b)| to_line(p, a, b)).enumerate().map(|(i, q)| (q, i)).min_by(|x, y| x.0.distance_squared(p).total_cmp(&y.0.distance_squared(p))).unwrap();
                        d = q.distance(p);
                        let (s, t_) = [(a, b), (b, c), (c, a)][e];
                        let k = q.distance(s) / s.distance(t_).max(1e-6);
                        l = match e { 0 => [1. - k, k, 0.], 1 => [0., 1. - k, k], _ => [k, 0., 1. - k] };
                    }
                    if d < best { best = d; sum.clear(); for (i, l) in t.iter().zip(l) { for (b, w) in weights(&old.vertices[*i]) { *sum.entry(b).or_default() += w * l; } } }
                }
                sum.into_iter().filter(|w| w.1 > 0.001).collect()
            };
            bind_vertex(v, world, &rig, &pose, if list.is_empty() { &[] } else { &list })?;
        } }
        self.scene.attachments[ai].mesh = Some(new);
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::document::{LinkedAsset, SmockLink, Texture};
    fn solid(w: u32, h: u32) -> Texture { Texture::from_rgba(image::RgbaImage::from_pixel(w, h, image::Rgba([90, 120, 200, 255]))).unwrap() }
    fn corners(p: &Project, name: &str) -> Vec<Vec2> { let rig = p.validate().unwrap(); let pose = rig.evaluate(&p.scene, None, 0., false); let a = p.scene.attachments.iter().find(|a| a.name == name).unwrap(); pose.vertices(&rig, p.scene.slot(&a.slot).unwrap(), a).unwrap().0 }
    fn near(a: &[Vec2], b: &[Vec2]) { assert!(a.len() == b.len() && a.iter().zip(b).all(|(a, b)| a.distance(*b) < 0.02), "{a:?}\n{b:?}"); }
    #[test]
    fn an_arm_in_one_piece_gets_an_elbow() {
        let mut p = figure();
        p.skeleton_from_joints(0).unwrap();
        let arm = p.scene.bones.iter().find(|b| b.name == "Arm").unwrap().id.clone();
        let (before, hand) = (corners(&p, "Hand"), p.scene.bones.iter().find(|b| b.name == "Hand").unwrap().id.clone());
        let new = p.add_joint(&arm, Vec2::new(295., 140.)).unwrap();
        near(&corners(&p, "Hand"), &before);
        assert_eq!(p.scene.bone(&hand).unwrap().parent.as_ref(), Some(&new));
        // Bent at the elbow: the near end stays, the far end goes along.
        let rest = corners(&p, "Arm");
        p.scene.bones.iter_mut().find(|b| b.id == new).unwrap().rest.rotation += 1.;
        let bent = corners(&p, "Arm");
        let (mut still, mut gone) = (0, 0);
        for (a, b) in rest.iter().zip(&bent) { if a.x < 268. { still += 1; assert!(a.distance(*b) < 8., "{a} {b}"); } if a.x > 325. { gone += 1; assert!(a.distance(*b) > 20., "{a} {b}"); } }
        assert!(still > 2 && gone > 2);
        p.validate().unwrap();
        // A third one in the lower half: the same picture bends there too.
        p.scene.bones.iter_mut().find(|b| b.id == new).unwrap().rest.rotation -= 1.;
        let last = p.add_joint(&new, Vec2::new(317., 140.)).unwrap();
        assert_eq!(p.scene.bone(&last).unwrap().name, "Arm 3");
        let rest = corners(&p, "Arm");
        p.scene.bones.iter_mut().find(|b| b.id == last).unwrap().rest.rotation += 1.;
        assert!(rest.iter().zip(&corners(&p, "Arm")).any(|(a, b)| a.distance(*b) > 8.));
    }
    /// Body with two arms, one of them with a hand.
    fn figure() -> Project {
        let mut p = Project::empty("Hero", Canvas { width: 400, height: 400 });
        let root = p.scene.bones[0].id.clone();
        let mut assets = vec![];
        for (id, name, x, y, w, h, joint, parent) in [("layer:1", "Body", 150, 100, 100, 200, [200., 280.], None), ("layer:2", "Arm", 250, 120, 90, 30, [250., 135.], Some("layer:1")), ("layer:3", "Hand", 335, 115, 30, 40, [338., 135.], Some("layer:2")), ("layer:4", "Head", 160, 20, 80, 85, [200., 102.], Some("layer:1"))] {
            let (_, a) = p.add_image(name.into(), &root, solid(w, h), Transform::at(x as f32, y as f32, 0.), true).unwrap();
            assets.push(LinkedAsset { asset_id: id.into(), attachment: a, width: w, height: h, source_x: x, source_y: y, joint: Some(joint), parent: parent.map(Into::into), bone: None });
        }
        p.links.push(SmockLink { id: "smock:1".into(), manifest: "/tmp/manifest.json".into(), source_project: None, assets });
        p
    }
    #[test] fn a_cut_drawing_gets_its_skeleton() {
        let mut p = figure();
        let was: Vec<_> = ["Body", "Arm", "Hand", "Head"].map(|n| corners(&p, n)).into();
        assert_eq!(p.skeleton_from_joints(0).unwrap(), 4);
        for (n, w) in ["Body", "Arm", "Hand", "Head"].iter().zip(&was) { near(&corners(&p, n), w); }
        let b = |n: &str| p.scene.bones.iter().find(|b| b.name == n).unwrap().clone();
        assert_eq!(b("Hand").parent, Some(b("Arm").id));
        assert_eq!(b("Head").parent, Some(b("Body").id));
        assert_eq!(b("Body").parent, Some(b("Root").id));
        let (a, t, _) = p.bone_line(&b("Arm").id).unwrap();
        assert!(a.distance(Vec2::new(250., 135.)) < 0.01 && t.distance(Vec2::new(338., 135.)) < 0.01);
        assert!(p.bone_line(&b("Body").id).unwrap().1.distance(Vec2::new(200., 102.)) < 0.01);
        assert!(p.bone_line(&b("Root").id).unwrap().0.distance(Vec2::new(200., 300.)) < 0.01);
        // Once more makes nothing new.
        let arm = b("Arm").id; let mut q = p.clone();
        assert_eq!(q.skeleton_from_joints(0).unwrap(), 0);
        // Turning the arm takes the hand along.
        q.scene.bones.iter_mut().find(|x| x.id == arm).unwrap().rest.rotation += std::f32::consts::FRAC_PI_2;
        let h = corners(&q, "Hand"); let mid = h.iter().sum::<Vec2>() / 4.; assert!(mid.y > 200. && (mid.x - 250.).abs() < 10., "{mid}");
    }
    #[test] fn joints_move_and_the_drawing_stays() {
        let mut p = figure(); p.skeleton_from_joints(0).unwrap();
        let arm = p.scene.bones.iter().find(|b| b.name == "Arm").unwrap().id.clone();
        let hand = p.scene.bones.iter().find(|b| b.name == "Hand").unwrap().id.clone();
        let anim = p.add_animation("Wave", 1.).unwrap();
        let rest = p.scene.bone(&arm).unwrap().rest.rotation;
        p.scene.animation_mut(&anim).unwrap().set_key(&arm, Property::Rotation, 0., rest + 0.4).unwrap();
        let was: Vec<_> = ["Body", "Arm", "Hand"].map(|n| corners(&p, n)).into();
        let hand_at = p.bone_line(&hand).unwrap();
        p.move_joint(&arm, Vec2::new(240., 150.)).unwrap();
        p.move_tip(&arm, Vec2::new(300., 90.)).unwrap();
        for (n, w) in ["Body", "Arm", "Hand"].iter().zip(&was) { near(&corners(&p, n), w); }
        let (a, t, _) = p.bone_line(&arm).unwrap();
        assert!(a.distance(Vec2::new(240., 150.)) < 0.01 && t.distance(Vec2::new(300., 90.)) < 0.01);
        assert!(p.bone_line(&hand).unwrap().0.distance(hand_at.0) < 0.01);
        let now = p.scene.bone(&arm).unwrap().rest.rotation;
        assert!((p.scene.animation(&anim).unwrap().tracks[0].keys[0].value - now - 0.4).abs() < 1e-4);
        assert!(p.move_tip(&arm, a).is_err());
    }
    #[test] fn a_slanting_arm_keeps_all_its_paint_when_it_bends() {
        // Drawn from corner to corner, with the picture cut right at the paint, as Smock sends it.
        let (a, b) = (Vec2::new(25., 25.), Vec2::new(215., 185.));
        let on = |p: Vec2| { let t = ((p - a).dot(b - a) / (b - a).length_squared()).clamp(0., 1.); p.distance(a.lerp(b, t)) < 24. };
        let img = image::RgbaImage::from_fn(240, 210, |x, y| image::Rgba(if on(Vec2::new(x as f32 + 0.5, y as f32 + 0.5)) { [200, 90, 60, 255] } else { [0; 4] }));
        let m = mesh_edit::limb_mesh(&img, a, b, &[a.lerp(b, 0.5)]).unwrap();
        mesh_edit::validate_topology(&m).unwrap();
        assert!(m.vertices.len() < 260);
        let at = |i: u32| { let v = &m.vertices[i as usize]; Vec2::new(v.x, v.y) };
        let inside = |q: Vec2| m.triangles.chunks_exact(3).any(|t| { let [a, b, c] = [at(t[0]), at(t[1]), at(t[2])]; let s = [(b - a).perp_dot(q - a), (c - b).perp_dot(q - b), (a - c).perp_dot(q - c)]; s.iter().all(|v| *v > -0.05) || s.iter().all(|v| *v < 0.05) });
        let (mut all, mut lost) = (0, 0);
        for (x, y, p) in img.enumerate_pixels() { if p.0[3] > 0 { all += 1; if !inside(Vec2::new(x as f32 + 0.5, y as f32 + 0.5)) { lost += 1; } } }
        assert!(lost * 500 < all, "{lost} of {all}");
        // At any slant, cut tight, with the bone a little off the middle.
        for k in 0..60 {
            let turn = Vec2::from_angle(k as f32 * 0.105 + 0.004);
            let (a, b) = (turn * -90., turn * 90.);
            let least = a.min(b) - 20.;
            let size = ((a.max(b) + 20. - least).ceil()).as_uvec2();
            let img = image::RgbaImage::from_fn(size.x, size.y, |x, y| { let p = least + Vec2::new(x as f32 + 0.5, y as f32 + 0.5); let t = ((p - a).dot(b - a) / (b - a).length_squared()).clamp(0., 1.); image::Rgba([0, 0, 0, if p.distance(a.lerp(b, t)) < 20. { 255 } else { 0 }]) });
            let m = mesh_edit::limb_mesh(&img, a * 0.8 - least, b * 0.9 + turn.perp() * 1.5 - least, &[-least]);
            assert!(m.is_ok(), "{k} {m:?}");
        }
        // A ball is no limb.
        let ball = image::RgbaImage::from_fn(60, 60, |x, y| image::Rgba(if Vec2::new(x as f32 - 30., y as f32 - 30.).length() < 28. { [9, 9, 9, 255] } else { [0; 4] }));
        assert!(mesh_edit::limb_mesh(&ball, Vec2::new(5., 30.), Vec2::new(55., 30.), &[]).is_err());
    }
    #[test] fn a_project_opens_on_another_system() {
        for path in ["/home/me/hero.ply-assets/manifest.json", "C:\\Users\\me\\hero.ply-assets\\manifest.json"] {
            let mut p = Project::empty("Hero", Canvas { width: 100, height: 100 });
            p.links.push(SmockLink { id: "a".into(), manifest: path.into(), source_project: None, assets: vec![] });
            p.validate().unwrap();
            p.links[0].manifest = "manifest.json".into();
            assert!(p.validate().is_err());
        }
    }
    #[test] fn weights_follow_the_bones_inside() {
        // One long arm with two bones, and a leg beside it that must not count.
        let mut p = Project::empty("Arm", Canvas { width: 400, height: 200 });
        let root = p.scene.bones[0].id.clone();
        let up = p.add_bone("Upper".into(), Some(root.clone()), Vec2::new(10., 50.), Vec2::new(150., 50.)).unwrap();
        let low = p.add_bone("Lower".into(), Some(up.clone()), Vec2::new(150., 50.), Vec2::new(290., 50.)).unwrap();
        let leg = p.add_bone("Leg".into(), Some(root), Vec2::new(10., 110.), Vec2::new(290., 110.)).unwrap();
        let (_, a) = p.add_image("Sleeve".into(), &up, solid(300, 40), Transform::at(-10. + 0., -20., 0.), true).unwrap();
        p.scene.attachments[0].mesh = Some(grid_mesh(300, 40, 12, 2).unwrap());
        let was = corners(&p, "Sleeve");
        assert_eq!(p.auto_weights(&a).unwrap(), 2);
        near(&corners(&p, "Sleeve"), &was);
        let m = p.scene.attachments[0].mesh.as_ref().unwrap();
        let w = |v: &Vertex, b: &str| v.weights.iter().find(|w| w.bone == b).map_or(0., |w| w.weight);
        for v in &m.vertices {
            assert_eq!(w(v, &leg), 0.);
            if v.x < 75. { assert!(w(v, &up) > 0.97, "{v:?}"); }
            if v.x > 225. { assert!(w(v, &low) > 0.97, "{v:?}"); }
            if (v.x - 150.).abs() < 1. { assert!((w(v, &up) - 0.5).abs() < 0.12, "{v:?}"); }
        }
        // The brush evens out a hard edge and keeps every sum at one.
        let rig = p.validate().unwrap(); let pose = rig.evaluate(&p.scene, None, 0., false);
        let world = pose.slot_transform(&rig, &p.scene.slots[0], &p.scene.attachments[0]).unwrap();
        let mut hard = m.clone();
        for v in &mut hard.vertices { let b = if v.x < 150. { &up } else { &low }; bind_vertex(v, world, &rig, &pose, &[(b.clone(), 1.)]).unwrap(); }
        let all: Vec<(usize, f32)> = (0..hard.vertices.len()).map(|i| (i, 1.)).collect();
        for _ in 0..3 { for (i, v) in smooth_weights(&hard, &all, &up, world, &rig, &pose).unwrap() { hard.vertices[i] = v; } }
        let mid = hard.vertices.iter().find(|v| (v.u - 0.5).abs() < 0.01).unwrap();
        assert!(w(mid, &up) > 0.2 && w(mid, &up) < 0.8);
        assert!(hard.vertices.iter().all(|v| (v.weights.iter().map(|w| w.weight).sum::<f32>() - 1.).abs() < 1e-3));
    }
    #[test] fn another_frame_keeps_the_paint_in_place() {
        let mut a = Attachment { id: "a".into(), name: "a".into(), slot: "s".into(), texture: "t.png".into(), width: 100, height: 50, transform: Transform::at(30., 40., 0.5), mesh: Some(grid_mesh(100, 50, 2, 2).unwrap()) };
        let old = a.transform.affine().transform_point2(Vec2::new(60., 20.));
        reframe(&mut a, Vec2::new(-10., 5.), (100, 50), (130, 60));
        assert_eq!((a.width, a.height), (130, 60));
        assert!(a.transform.affine().transform_point2(Vec2::new(70., 15.)).distance(old) < 1e-3);
        let v = &a.mesh.as_ref().unwrap().vertices[4];
        assert!((v.u - v.x / 130.).abs() < 1e-5);
    }
    #[test] fn a_mesh_follows_new_paint_and_keeps_its_weights() {
        let mut p = Project::empty("Arm", Canvas { width: 400, height: 200 });
        let root = p.scene.bones[0].id.clone();
        let up = p.add_bone("Upper".into(), Some(root), Vec2::new(10., 50.), Vec2::new(100., 50.)).unwrap();
        let low = p.add_bone("Lower".into(), Some(up.clone()), Vec2::new(100., 50.), Vec2::new(190., 50.)).unwrap();
        let (_, a) = p.add_image("Sleeve".into(), &up, solid(200, 40), Transform::at(-10., -20., 0.), true).unwrap();
        p.scene.attachments[0].mesh = Some(grid_mesh(200, 40, 8, 2).unwrap());
        p.auto_weights(&a).unwrap();
        assert!(!p.refit_mesh(&a).unwrap());
        // The sleeve grew by 30 to the left and 10 down.
        let t = p.scene.attachments[0].texture.clone();
        p.textures.insert(t, solid(230, 50));
        reframe(&mut p.scene.attachments[0], Vec2::new(-30., 0.), (200, 40), (230, 50));
        assert!(p.refit_mesh(&a).unwrap());
        p.validate().unwrap();
        let c = corners(&p, "Sleeve");
        let lo = c.iter().copied().reduce(Vec2::min).unwrap(); let hi = c.iter().copied().reduce(Vec2::max).unwrap();
        assert!(lo.distance(Vec2::new(-30., 30.)) < 0.1 && hi.distance(Vec2::new(200., 80.)) < 0.1, "{lo} {hi}");
        for v in &p.scene.attachments[0].mesh.as_ref().unwrap().vertices { let w = |b: &str| v.weights.iter().find(|w| w.bone == b).map_or(0., |w| w.weight); if v.x < 80. { assert!(w(&up) > 0.9); } if v.x > 200. { assert!(w(&low) > 0.9); } }
    }
}
