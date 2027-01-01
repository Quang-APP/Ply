//! Copying keys and poses, pasting them at another time or in another clip, and turning a pose around.
use crate::model::{default_curve, *, EPS};
use glam::{Mat2, Vec2};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Arc;

/// How a pose turns around when it is pasted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Flip {
    /// As it was.
    No,
    /// The left limbs do what the right ones did, and the other way round. For a figure seen from the side.
    Swap,
    /// The whole pose as in a mirror. For a figure that faces the viewer.
    Mirror,
}

/// How the figure gets from one key to the next.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Speed { Even, Smooth, SlowStart, SlowEnd, Hold }
impl Speed {
    pub const ALL: [Speed; 5] = [Speed::Smooth, Speed::SlowStart, Speed::SlowEnd, Speed::Even, Speed::Hold];
    fn how(self) -> (Interpolation, Option<[f32; 4]>) {
        match self {
            Speed::Even => (Interpolation::Linear, None), Speed::Hold => (Interpolation::Step, None),
            Speed::Smooth => (Interpolation::Bezier, Some([0.4, 0., 0.6, 1.])),
            Speed::SlowStart => (Interpolation::Bezier, Some([0.55, 0., 0.9, 0.7])),
            Speed::SlowEnd => (Interpolation::Bezier, Some([0.1, 0.3, 0.45, 1.])),
        }
    }
    pub fn set(self, k: &mut Key) { let (i, c) = self.how(); k.interpolation = i; if let Some(c) = c { k.curve = c; } }
    /// Whether a key moves about like this, however its curve was made.
    pub fn is(self, k: &Key) -> bool {
        let at = |u| bezier(k.curve, u);
        match (self, k.interpolation) {
            (Speed::Even, Interpolation::Linear) | (Speed::Hold, Interpolation::Step) => true,
            (Speed::Smooth, Interpolation::Bezier) => at(0.9) > 0.92,
            (Speed::SlowStart, Interpolation::Bezier) => at(0.25) < 0.2 && at(0.75) < 0.76,
            (Speed::SlowEnd, Interpolation::Bezier) => at(0.25) > 0.3 && at(0.75) > 0.8,
            _ => false,
        }
    }
}

#[derive(Clone, Debug)]
enum What {
    /// The bone's offset from its rest place has two parts that turn together, so the other one comes along.
    Bone { bone: Id, property: Property, key: Key, other: f32 },
    Visible(Id, bool),
    Color(Id, ColorKey),
    Picture(Id, Option<Id>),
    Order(Vec<Id>),
    Deform(Id, DeformKey),
}
/// Keys taken from a clip. Times count from the first one.
#[derive(Clone, Debug)]
pub struct Keys { items: Vec<(f32, What)>, pose: bool }

/// Turned `a` side into the other, both written small.
const SIDES: [(&str, &str); 9] = [
    ("l", "r"), ("left", "right"), ("trái", "phải"), ("trai", "phai"), ("near", "far"), ("gần", "xa"),
    ("front", "back"), ("trước", "sau"), ("truoc", "sau"),
];
/// Upper arm L, upper_arm.L, UpperArmL and LArm all come apart into the same kind of words.
fn words(name: &str) -> Vec<String> {
    let c: Vec<char> = name.chars().collect();
    let mut out = vec![String::new()];
    for (i, &k) in c.iter().enumerate() {
        if !k.is_alphanumeric() { out.push(String::new()); continue; }
        let before = i.checked_sub(1).map(|i| c[i]);
        let after = c.get(i + 1).copied();
        let new = k.is_uppercase() && (before.is_some_and(|b| b.is_lowercase() || b.is_numeric()) || before.is_some_and(char::is_uppercase) && after.is_some_and(char::is_lowercase))
            || k.is_numeric() && before.is_some_and(char::is_alphabetic);
        if new { out.push(String::new()); }
        out.last_mut().unwrap().extend(k.to_lowercase());
    }
    out.retain(|w| !w.is_empty());
    out
}
/// For every bone the one on the other side of the body, by name.
pub fn pairs(r: &Runtime) -> Vec<Option<usize>> {
    let names: Vec<_> = r.bones.iter().map(|b| words(&b.name)).collect();
    let mut at = HashMap::new();
    for (i, n) in names.iter().enumerate() { at.entry(n.clone()).or_insert(i); }
    let index: HashMap<&str, usize> = r.bones.iter().enumerate().map(|(i, b)| (b.id.as_str(), i)).collect();
    let above = |a: usize, mut b: usize| { let mut left = r.bones.len(); while let Some(&p) = r.bones[b].parent.as_deref().and_then(|p| index.get(p)) { if p == a { return true; } b = p; left -= 1; if left == 0 { break; } } false };
    let mut out = vec![None; r.bones.len()];
    for (i, n) in names.iter().enumerate() {
        if at[n] != i { continue; }
        // Left and right come first: a front leg on the left pairs with the front leg on the right.
        'found: for (a, b) in SIDES {
            for w in 0..n.len() {
                for (from, to) in [(a, b), (b, a)] {
                    if n[w] != from { continue; }
                    let mut other = n.clone();
                    other[w] = to.into();
                    if let Some(&j) = at.get(&other) { out[i] = Some(j); break 'found; }
                }
            }
        }
    }
    // Two parts with one name and no side: Hand and Hand 2. A tail in pieces is one chain, not two sides.
    for (i, n) in names.iter().enumerate() {
        if out[i].is_some() || at[n] != i || n.last().is_some_and(|w| w.parse::<u32>().is_ok()) { continue; }
        let with = |k: &str| { let mut n = n.clone(); n.push(k.into()); at.get(&n).copied() };
        if let (Some(j), None) = (with("2"), with("3")) {
            if out[j].is_none() && !above(i, j) && !above(j, i) { out[i] = Some(j); out[j] = Some(i); }
        }
    }
    // Only what points back.
    for i in 0..out.len() { if out[i].is_some_and(|j| out[j] != Some(i)) { out[i] = None; } }
    out
}

/// What a flip needs to know about the figure at rest.
struct Turn { pair: Vec<Option<usize>>, world: Vec<f32> }
impl Turn {
    fn new(r: &Runtime) -> Self {
        let index: HashMap<&str, usize> = r.bones.iter().enumerate().map(|(i, b)| (b.id.as_str(), i)).collect();
        // The turn of the frame each bone sits in.
        let world = r.bones.iter().map(|b| {
            let (mut turn, mut up, mut left) = (0., b.parent.as_deref(), r.bones.len());
            while let Some(&i) = up.and_then(|p| index.get(p)) { turn += r.bones[i].rest.rotation; up = r.bones[i].parent.as_deref(); left -= 1; if left == 0 { break; } }
            turn
        }).collect();
        Self { pair: pairs(r), world }
    }
    /// The bone that gets the value, and the value there. `other` is the second part of the same offset.
    fn value(&self, r: &Runtime, flip: Flip, bone: usize, p: Property, v: f32, other: f32) -> (usize, Vec<(Property, f32)>) {
        let to = self.pair[bone].unwrap_or(bone);
        let (from_rest, to_rest) = (r.bones[bone].rest, r.bones[to].rest);
        let out = match p {
            Property::Rotation => { let d = v - from_rest.rotation; vec![(p, to_rest.rotation + if flip == Flip::Mirror { -d } else { d })] }
            Property::ScaleX | Property::ScaleY => { let base = from_rest.get(p); vec![(p, if base.abs() > 1e-6 { to_rest.get(p) * v / base } else { v })] }
            Property::X | Property::Y => {
                let x = p == Property::X;
                let (vx, vy) = if x { (v, other) } else { (other, v) };
                let d = Vec2::new(vx - from_rest.x, vy - from_rest.y);
                let glass = if flip == Flip::Mirror { Mat2::from_diagonal(Vec2::new(-1., 1.)) } else { Mat2::IDENTITY };
                let m = Mat2::from_angle(-self.world[to]) * glass * Mat2::from_angle(self.world[bone]);
                let n = m * d;
                // Both parts only when one runs into the other.
                let mixed = m.x_axis.y.abs() > 1e-3;
                let (nx, ny) = ((Property::X, to_rest.x + n.x), (Property::Y, to_rest.y + n.y));
                if mixed { vec![nx, ny] } else if x { vec![nx] } else { vec![ny] }
            }
        };
        (to, out)
    }
}

fn insert<T>(keys: &mut Vec<T>, key: T, get: impl Fn(&T) -> f32) {
    let t = get(&key);
    if let Some(k) = keys.iter_mut().find(|k| (get(k) - t).abs() < EPS) { *k = key; return; }
    let i = keys.partition_point(|k| get(k) < t);
    keys.insert(i, key);
}
fn twin(p: Property) -> Option<Property> { match p { Property::X => Some(Property::Y), Property::Y => Some(Property::X), _ => None } }

impl Keys {
    pub fn len(&self) -> usize { self.items.len() }
    pub fn is_empty(&self) -> bool { self.items.is_empty() }
    /// A whole pose, not chosen keys.
    pub fn is_pose(&self) -> bool { self.pose }

    fn other(r: &Runtime, a: &Animation, bone: &str, p: Property, t: f32) -> f32 {
        let Some(q) = twin(p) else { return 0. };
        a.track(bone, q).and_then(|k| k.sample_compat(t, r.imported_rig.is_some())).or_else(|| r.bone(bone).map(|b| b.rest.get(q))).unwrap_or(0.)
    }
    /// The chosen keys, with their curves.
    pub fn take(r: &Runtime, a: &Animation, chosen: &[TimelineKey]) -> Self {
        let first = chosen.iter().filter_map(|k| a.timeline_key_time(*k)).fold(f32::INFINITY, f32::min);
        let mut seen = HashSet::new();
        let mut items = Vec::new();
        for k in chosen {
            if !seen.insert(*k) { continue; }
            let Some(t) = a.timeline_key_time(*k) else { continue };
            let what = match k.track {
                TimelineTrack::Bone(i) => { let tr = &a.tracks[i]; What::Bone { bone: tr.bone.clone(), property: tr.property, key: tr.keys[k.key].clone(), other: Self::other(r, a, &tr.bone, tr.property, t) } }
                TimelineTrack::Advanced(tr) => match tr.property {
                    AdvancedProperty::Visibility => { let t = &a.visibility_tracks[tr.track]; What::Visible(t.slot.clone(), t.keys[k.key].value) }
                    AdvancedProperty::Color => { let t = &a.color_tracks[tr.track]; What::Color(t.slot.clone(), t.keys[k.key].clone()) }
                    AdvancedProperty::Attachment => { let t = &a.attachment_tracks[tr.track]; What::Picture(t.slot.clone(), t.keys[k.key].value.clone()) }
                    AdvancedProperty::DrawOrder => What::Order(a.draw_order_keys[k.key].value.clone()),
                    AdvancedProperty::Deform => { let t = &a.deform_tracks[tr.track]; What::Deform(t.attachment.clone(), t.keys[k.key].clone()) }
                },
            };
            items.push((t - first, what));
        }
        items.sort_by(|a, b| a.0.total_cmp(&b.0));
        Self { items, pose: false }
    }
    /// Everything that moves in this clip, as it stands at one moment.
    pub fn pose(r: &Runtime, a: &Animation, t: f32) -> Self {
        let imported = r.imported_rig.is_some();
        let mut items = Vec::new();
        for tr in &a.tracks {
            let Some(v) = tr.sample_compat(t, imported) else { continue };
            // A key that stands here keeps its curve.
            let key = tr.keys.iter().find(|k| (k.time - t).abs() < EPS).cloned().unwrap_or_else(|| Key::new(0., v));
            items.push(What::Bone { bone: tr.bone.clone(), property: tr.property, key, other: Self::other(r, a, &tr.bone, tr.property, t) });
        }
        for tr in &a.visibility_tracks { if let Some(v) = sample_discrete_compat(&tr.keys, t, imported) { items.push(What::Visible(tr.slot.clone(), *v)); } }
        for tr in &a.color_tracks { if let Some(value) = tr.sample_compat(t, imported) { items.push(What::Color(tr.slot.clone(), ColorKey { time: 0., value, interpolation: Interpolation::Linear, curve: default_curve() })); } }
        for tr in &a.attachment_tracks { if let Some(v) = sample_discrete_compat(&tr.keys, t, imported) { items.push(What::Picture(tr.slot.clone(), v.clone())); } }
        if let Some(v) = sample_discrete_compat(&a.draw_order_keys, t, imported) { items.push(What::Order(v.clone())); }
        let mut out = Vec::new();
        for tr in &a.deform_tracks {
            tr.sample_into_compat(t, &mut out, imported);
            if !out.is_empty() { items.push(What::Deform(tr.attachment.clone(), DeformKey { time: 0., value: Arc::new(out.iter().map(|v| v.to_array()).collect()), interpolation: Interpolation::Linear, curve: default_curve() })); }
        }
        Self { items: items.into_iter().map(|w| (0., w)).collect(), pose: true }
    }

    /// Puts the keys into a clip with the first one at `at`. Returns what was put in, and how many fell past the end.
    pub fn put(&self, r: &Runtime, a: &mut Animation, at: f32, flip: Flip) -> Result<(Vec<TimelineKey>, usize)> {
        let mut late = 0;
        let turn = if flip == Flip::No { None } else {
            let t = Turn::new(r);
            if flip == Flip::Swap && t.pair.iter().all(Option::is_none) { return Err("No left and right found. Give the bones names like Arm L and Arm R.".into()); }
            Some(t)
        };
        let index: HashMap<&str, usize> = r.bones.iter().enumerate().map(|(i, b)| (b.id.as_str(), i)).collect();
        let mut bones: Vec<(f32, usize, Property, Key)> = Vec::new();
        let mut wrote: BTreeMap<Place, Vec<f32>> = BTreeMap::new();
        for (dt, what) in &self.items {
            let mut t = at + dt;
            if t > a.duration + EPS { late += 1; continue; }
            t = t.clamp(0., a.duration);
            match what {
                What::Bone { bone, property, key, other } => {
                    let Some(&i) = index.get(bone.as_str()) else { continue };
                    match &turn {
                        None => bones.push((t, i, *property, key.clone())),
                        Some(turn) => { let (to, v) = turn.value(r, flip, i, *property, key.value, *other); for (p, value) in v { bones.push((t, to, p, Key { value, ..key.clone() })); } }
                    }
                }
                What::Visible(slot, v) => if r.slot(slot).is_some() { a.set_visibility(slot, t, *v)?; wrote.entry(Place::Visible(slot.clone())).or_default().push(t); },
                What::Color(slot, k) => if r.slot(slot).is_some() {
                    a.set_color(slot, t, k.value)?;
                    let tr = a.color_tracks.iter_mut().find(|x| x.slot == *slot).unwrap();
                    insert(&mut tr.keys, ColorKey { time: t, ..k.clone() }, |k| k.time);
                    wrote.entry(Place::Color(slot.clone())).or_default().push(t);
                },
                What::Picture(slot, v) => if r.slot(slot).is_some() && v.as_ref().is_none_or(|v| r.attachment(v).is_some()) { a.set_attachment(slot, t, v.clone())?; wrote.entry(Place::Picture(slot.clone())).or_default().push(t); },
                What::Order(v) => if v.len() == r.slots.len() && v.iter().all(|s| r.slot(s).is_some()) { a.set_draw_order(t, v.clone())?; wrote.entry(Place::Order).or_default().push(t); },
                What::Deform(id, k) => if r.attachment(id).and_then(|a| a.mesh.as_ref()).is_some_and(|m| m.vertices.len() == k.value.len()) {
                    a.set_deform(id, t, k.value.as_ref().clone())?;
                    let tr = a.deform_tracks.iter_mut().find(|x| x.attachment == *id).unwrap();
                    insert(&mut tr.keys, DeformKey { time: t, ..k.clone() }, |k| k.time);
                    wrote.entry(Place::Deform(id.clone())).or_default().push(t);
                },
            }
        }
        // A pose is whole: what moves in this clip and was still in that pose goes back to rest.
        if self.pose && !self.is_empty() && late == 0 {
            let have: HashSet<(usize, Property)> = bones.iter().map(|b| (b.1, b.2)).collect();
            for tr in &a.tracks { if let Some(&i) = index.get(tr.bone.as_str()) { if !have.contains(&(i, tr.property)) { bones.push((at.clamp(0., a.duration), i, tr.property, Key::new(0., r.bones[i].rest.get(tr.property)))); } } }
        }
        for (t, i, p, k) in bones {
            let b = &r.bones[i];
            // Pose keys between two others keep the curve that is there.
            let old = if self.pose { a.track(&b.id, p).and_then(|tr| tr.keys.iter().find(|k| (k.time - t).abs() < EPS)).map(|k| (k.interpolation, k.curve)) } else { None };
            a.author_key(&b.id, p, t, k.value, b.rest.get(p))?;
            let tr = a.tracks.iter_mut().find(|x| x.bone == b.id && x.property == p).unwrap();
            let (interpolation, curve) = old.unwrap_or((k.interpolation, k.curve));
            insert(&mut tr.keys, Key { time: t, value: k.value, interpolation, curve }, |k| k.time);
            wrote.entry(Place::Bone(b.id.clone(), p as u8)).or_default().push(t);
        }
        Ok((find(a, &wrote), late))
    }
}
#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum Place { Bone(Id, u8), Visible(Id), Color(Id), Picture(Id), Order, Deform(Id) }
fn find(a: &Animation, wrote: &BTreeMap<Place, Vec<f32>>) -> Vec<TimelineKey> {
    let mut out = HashSet::new();
    let adv = |property, track| TimelineTrack::Advanced(AdvancedTrackRef { property, track });
    for (place, times) in wrote {
        let track = match place {
            Place::Bone(id, p) => a.tracks.iter().position(|t| t.bone == *id && t.property as u8 == *p).map(TimelineTrack::Bone),
            Place::Visible(s) => a.visibility_tracks.iter().position(|t| t.slot == *s).map(|i| adv(AdvancedProperty::Visibility, i)),
            Place::Color(s) => a.color_tracks.iter().position(|t| t.slot == *s).map(|i| adv(AdvancedProperty::Color, i)),
            Place::Picture(s) => a.attachment_tracks.iter().position(|t| t.slot == *s).map(|i| adv(AdvancedProperty::Attachment, i)),
            Place::Order => Some(adv(AdvancedProperty::DrawOrder, 0)),
            Place::Deform(s) => a.deform_tracks.iter().position(|t| t.attachment == *s).map(|i| adv(AdvancedProperty::Deform, i)),
        };
        let Some(track) = track else { continue };
        for t in times { for key in 0..a.timeline_key_count(track) { let k = TimelineKey { track, key }; if a.timeline_key_time(k).is_some_and(|x| (x - t).abs() < EPS) { out.insert(k); break; } } }
    }
    let mut out: Vec<_> = out.into_iter().collect();
    out.sort();
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::FRAC_PI_2;
    fn bone(id: &str, name: &str, parent: Option<&str>, x: f32, y: f32, rotation: f32) -> Bone {
        Bone { id: id.into(), name: name.into(), parent: parent.map(Into::into), rest: Transform { x, y, rotation, scale_x: 1., scale_y: 1., ..Default::default() }, length: 20. }
    }
    fn scene(bones: Vec<Bone>) -> Runtime { let mut r = Runtime::empty(Canvas::default()); r.bones = bones; r }
    #[test] fn names_find_their_other_side() {
        for (a, b) in [("Arm L", "Arm R"), ("arm_l", "arm_r"), ("LArm", "RArm"), ("upperArmLeft", "upperArmRight"), ("thigh.L", "thigh.R"), ("Left arm 2", "Right arm 2"), ("Cánh tay trái", "Cánh tay phải"), ("leg front", "leg back"), ("Hand", "Hand 2")] {
            let r = scene(vec![bone("s", "Spine", None, 0., 0., 0.), bone("a", a, Some("s"), 0., 0., 0.), bone("b", b, Some("s"), 0., 0., 0.)]);
            assert_eq!(pairs(&r), [None, Some(2), Some(1)], "{a} {b}");
        }
        // One chain is no pair, and neither are three.
        let r = scene(vec![bone("a", "Tail", None, 0., 0., 0.), bone("b", "Tail 2", Some("a"), 0., 0., 0.)]);
        assert_eq!(pairs(&r), [None, None]);
        let r = scene(vec![bone("a", "Leg", None, 0., 0., 0.), bone("b", "Leg 2", None, 0., 0., 0.), bone("c", "Leg 3", None, 0., 0., 0.)]);
        assert_eq!(pairs(&r), [None; 3]);
    }
    /// Both arms hang off a spine that points up; the figure is the same on both sides.
    fn figure() -> Runtime {
        scene(vec![bone("s", "Spine", None, 100., 200., -FRAC_PI_2), bone("l", "Arm L", Some("s"), 40., -15., -2.5), bone("r", "Arm R", Some("s"), 40., 15., 2.5),
            bone("lh", "Hand L", Some("l"), 30., 4., 0.3), bone("rh", "Hand R", Some("r"), 30., -4., -0.3)])
    }
    #[test] fn a_mirrored_pose_is_the_mirror_image() {
        let r = figure();
        let rig = RigMap::new(&r.bones).unwrap();
        let mut a = Animation::new("a".into(), "A".into(), 1.);
        for (b, p, v) in [("s", Property::Rotation, -1.2), ("s", Property::X, 110.), ("s", Property::Y, 190.), ("l", Property::Rotation, -1.7), ("l", Property::X, 44.), ("r", Property::Y, 11.), ("rh", Property::Rotation, 0.9), ("lh", Property::ScaleX, 1.5)] { a.set_key(b, p, 0., v).unwrap(); }
        let before = rig.evaluate(&r, Some(&a), 0., false);
        let (keys, late) = Keys::pose(&r, &a, 0.).put(&r, &mut a, 0.5, Flip::Mirror).unwrap();
        assert!(late == 0 && !keys.is_empty());
        let after = rig.evaluate(&r, Some(&a), 0.5, false);
        for (i, j) in [(0, 0), (1, 2), (2, 1), (3, 4), (4, 3)] {
            for tip in [Vec2::ZERO, Vec2::new(20., 0.)] {
                let (p, q) = (before.world[i].transform_point2(tip), after.world[j].transform_point2(tip));
                assert!((p.x - 100. + q.x - 100.).abs() < 0.01 && (p.y - q.y).abs() < 0.01, "{i} {p} {q}");
            }
        }
    }
    #[test] fn a_walk_swaps_its_legs() {
        let r = scene(vec![bone("h", "Hips", None, 0., 0., 0.), bone("l", "Leg L", Some("h"), 0., 0., 1.5), bone("r", "Leg R", Some("h"), 0., 0., 1.6)]);
        let mut a = Animation::new("a".into(), "Walk".into(), 1.);
        a.set_key("h", Property::Y, 0., 3.).unwrap();
        a.set_key("l", Property::Rotation, 0., 1.5 + 0.4).unwrap();
        a.set_key("r", Property::Rotation, 0., 1.6 - 0.4).unwrap();
        let pose = Keys::pose(&r, &a, 0.);
        pose.put(&r, &mut a, 0.5, Flip::Swap).unwrap();
        pose.put(&r, &mut a, 1., Flip::No).unwrap();
        let at = |b: &str, t: f32| a.track(b, Property::Rotation).unwrap().sample(t).unwrap();
        assert!((at("l", 0.5) - 1.1).abs() < 1e-5 && (at("r", 0.5) - 2.).abs() < 1e-5);
        assert!((at("l", 1.) - 1.9).abs() < 1e-5 && (at("r", 1.) - 1.2).abs() < 1e-5);
        assert_eq!(a.track("h", Property::Y).unwrap().sample(0.5), Some(3.));
        // Without sides there is nothing to swap, and nothing is touched.
        let r = scene(vec![bone("h", "Hips", None, 0., 0., 0.)]);
        let mut b = Animation::new("b".into(), "B".into(), 1.);
        b.set_key("h", Property::Y, 0., 3.).unwrap();
        let same = b.clone();
        assert!(Keys::pose(&r, &b, 0.).put(&r, &mut b, 0.5, Flip::Swap).is_err());
        assert_eq!(b, same);
    }
    #[test] fn chosen_keys_keep_their_spacing_and_curves() {
        let r = figure();
        let mut a = Animation::new("a".into(), "A".into(), 2.);
        for (t, v) in [(0.2, 1.), (0.4, 2.), (1.5, 5.)] { a.set_key("l", Property::Rotation, t, v).unwrap(); }
        a.tracks[0].keys[0].interpolation = Interpolation::Bezier;
        a.tracks[0].keys[0].curve = [0.1, 0.2, 0.3, 0.4];
        let t = TimelineTrack::Bone(0);
        let keys = Keys::take(&r, &a, &[TimelineKey { track: t, key: 1 }, TimelineKey { track: t, key: 0 }]);
        assert_eq!(keys.len(), 2);
        let (new, late) = keys.put(&r, &mut a, 1.3, Flip::No).unwrap();
        // The second lands on the key at 1.5 and takes its place.
        assert_eq!((new.len(), late, a.tracks[0].keys.len()), (2, 0, 4));
        let k = &a.tracks[0].keys[2];
        assert!((k.time - 1.3).abs() < 1e-5 && k.value == 1. && k.interpolation == Interpolation::Bezier && k.curve == [0.1, 0.2, 0.3, 0.4]);
        assert_eq!(a.tracks[0].keys[3].value, 2.);
        // Another clip, too short for both.
        let mut b = Animation::new("b".into(), "B".into(), 0.5);
        let (new, late) = keys.put(&r, &mut b, 0.4, Flip::No).unwrap();
        assert_eq!((new.len(), late), (1, 1));
        // The bone was at rest before, and still is at the start.
        assert_eq!(b.tracks[0].sample(0.), Some(-2.5));
    }
    #[test] fn a_pose_from_another_clip_stands_alone() {
        let r = figure();
        let mut a = Animation::new("a".into(), "A".into(), 1.);
        a.set_key("l", Property::Rotation, 0., -2.).unwrap();
        let mut b = Animation::new("b".into(), "B".into(), 1.);
        b.set_key("r", Property::Rotation, 0., 1.).unwrap();
        Keys::pose(&r, &a, 0.).put(&r, &mut b, 0.5, Flip::No).unwrap();
        assert_eq!(b.track("r", Property::Rotation).unwrap().sample(0.5), Some(2.5));
        assert_eq!(b.track("l", Property::Rotation).unwrap().sample(0.5), Some(-2.));
    }
}
#[cfg(test)]
#[test]
fn each_speed_knows_itself() {
    for s in Speed::ALL { let mut k = Key::new(0., 0.); s.set(&mut k); assert!(s.is(&k), "{s:?}"); for o in [Speed::SlowStart, Speed::SlowEnd, Speed::Even, Speed::Hold] { assert!(o == s || !o.is(&k), "{s:?} taken for {o:?}"); } }
}
