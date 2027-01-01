//! Ready skeletons for a person and an animal, and tying pictures to the bones that lie on them.
use crate::document::Project;
use crate::mesh_edit;
use crate::model::*;
use glam::Vec2;
use image::RgbaImage;
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Template { Person, Animal }

/// Name, the bone it hangs on, where it starts and ends in a box from 0 to 1. Names with L are made a second time as R.
type Row = (&'static str, &'static str, [f32; 2], [f32; 2]);
/// Seen from the front. The figure's left is on the right of the picture.
const PERSON: [Row; 9] = [
    ("Hips", "", [0.5, 0.58], [0.5, 0.47]),
    ("Chest", "Hips", [0.5, 0.47], [0.5, 0.26]),
    ("Head", "Chest", [0.5, 0.26], [0.5, 0.03]),
    ("Upper arm L", "Chest", [0.64, 0.30], [0.75, 0.42]),
    ("Lower arm L", "Upper arm L", [0.75, 0.42], [0.85, 0.53]),
    ("Hand L", "Lower arm L", [0.85, 0.53], [0.92, 0.60]),
    ("Upper leg L", "Hips", [0.57, 0.58], [0.58, 0.76]),
    ("Lower leg L", "Upper leg L", [0.58, 0.76], [0.59, 0.93]),
    ("Foot L", "Lower leg L", [0.59, 0.93], [0.68, 0.98]),
];
/// Seen from the side, looking to the right.
const ANIMAL: [Row; 13] = [
    ("Body", "", [0.27, 0.46], [0.50, 0.46]),
    ("Chest", "Body", [0.50, 0.46], [0.69, 0.43]),
    ("Neck", "Chest", [0.69, 0.43], [0.78, 0.27]),
    ("Head", "Neck", [0.78, 0.27], [0.97, 0.24]),
    ("Tail", "Body", [0.27, 0.43], [0.18, 0.36]),
    ("Tail 2", "Tail", [0.18, 0.36], [0.10, 0.28]),
    ("Tail 3", "Tail 2", [0.10, 0.28], [0.03, 0.18]),
    ("Upper front leg L", "Chest", [0.68, 0.54], [0.66, 0.72]),
    ("Lower front leg L", "Upper front leg L", [0.66, 0.72], [0.66, 0.90]),
    ("Front paw L", "Lower front leg L", [0.66, 0.90], [0.71, 0.97]),
    ("Upper back leg L", "Body", [0.31, 0.54], [0.33, 0.72]),
    ("Lower back leg L", "Upper back leg L", [0.33, 0.72], [0.28, 0.89]),
    ("Back paw L", "Lower back leg L", [0.28, 0.89], [0.34, 0.97]),
];
/// Every name a template can give, so that they can be translated.
pub const NAMES: [&str; 19] = ["Hips", "Chest", "Head", "Upper arm", "Lower arm", "Hand", "Upper leg", "Lower leg", "Foot", "Body", "Neck", "Tail", "Upper front leg", "Lower front leg", "Front paw", "Upper back leg", "Lower back leg", "Back paw", "Root"];

/// A place in the person template as a key.
fn key(p: [f32; 2]) -> (i32, i32) { ((p[0] * 1000.).round() as i32, (p[1] * 1000.).round() as i32) }

struct Shadow { w: usize, h: usize, on: Vec<bool> }
impl Shadow {
    fn has(&self, p: Vec2) -> bool { p.x >= 0. && p.y >= 0. && (p.x as usize) < self.w && (p.y as usize) < self.h && self.on[p.y as usize * self.w + p.x as usize] }
    /// The unbroken paint to both sides of a place, or nothing.
    fn run(&self, p: Vec2, dir: Vec2) -> Option<(f32, f32)> {
        if !self.has(p) { return None; }
        let go = |s: f32| { let mut t = 0.; while self.has(p + dir * (t + 1.) * s) { t += 1.; } t * s };
        Some((go(-1.), go(1.)))
    }
    fn turned(mut self) -> Self { for row in self.on.chunks_mut(self.w) { row.reverse(); } self }
    /// Whether the animal looks to the left: a head is heavier than a tail.
    fn looks_left(&self) -> bool {
        let high = self.h * 2 / 5;
        let count = |a: usize, b: usize| (0..high).map(|y| (a..b).filter(|x| self.on[y * self.w + x]).count()).sum::<usize>();
        count(0, self.w / 3) > count(self.w - self.w / 3, self.w) * 5 / 4
    }
    /// The joints of an animal that stands on its legs, looking to the right.
    fn animal(&self) -> Option<HashMap<((i32, i32), bool), Vec2>> {
        let (w, h) = (self.w as f32, self.h as f32);
        // The trunk, in the middle between the legs.
        let (top, belly) = (0..8).filter_map(|i| {
            let x = w * (0.42 + 0.02 * i as f32);
            (0..self.h).map(|y| y as f32 + 0.5).filter_map(|y| self.run(Vec2::new(x, y), Vec2::Y).map(|(a, b)| (y + a, y + b))).max_by(|a, b| (a.1 - a.0).total_cmp(&(b.1 - b.0)))
        }).min_by(|a, b| a.1.total_cmp(&b.1))?;
        if belly > h * 0.86 || belly - top < h * 0.1 { return None; }
        let mid = top + (belly - top) * 0.45;
        let (a, b) = self.run(Vec2::new(w * 0.5, mid), Vec2::X)?;
        let (left, right) = (w * 0.5 + a, w * 0.5 + b);
        let long = right - left;
        if long < w * 0.3 { return None; }
        // The legs: gaps in the paint below the belly.
        let legs = |y: f32| { let (mut out, mut x) = (vec![], 0); while x < self.w { if let Some((_, b)) = self.run(Vec2::new(x as f32 + 0.5, y), Vec2::X) { if b + 1. > w * 0.02 { out.push(x as f32 + 0.5 + b * 0.5); } x += b as usize + 1; } x += 1; } out };
        let below = h - belly;
        let (knee, heel) = (belly + below * 0.38, belly + below * 0.8);
        let (at_knee, at_heel) = (legs(knee), legs(heel));
        // The near leg is the outer one.
        let pick = |v: &[f32], front: bool, other: bool| -> Option<f32> {
            let half: Vec<f32> = v.iter().copied().filter(|x| (*x > left + long * 0.5) == front).collect();
            let (near, far) = if front { (*half.last()?, *half.first()?) } else { (*half.first()?, *half.last()?) };
            Some(if !other { near } else if half.len() > 1 { far } else { near + if front { -0.03 } else { 0.03 } * w })
        };
        let unit = |p: Vec2| p / Vec2::new(w, h);
        let mut out = HashMap::new();
        for other in [false, true] {
            let mut put = |p: [f32; 2], q: Vec2| { out.insert((key(p), other), unit(q)); };
            let hips = Vec2::new(left + long * 0.14, mid);
            let chest = Vec2::new(right - long * 0.1, mid);
            put(ANIMAL[0].2, hips); put(ANIMAL[0].3, hips.lerp(chest, 0.52)); put(ANIMAL[1].3, chest);
            // The head is what stands out above the back at the front end.
            let (mut lo, mut hi) = (Vec2::INFINITY, Vec2::NEG_INFINITY);
            for y in 0..(top - h * 0.07).max(0.) as usize { for x in (left + long * 0.62) as usize..self.w { if self.on[y * self.w + x] { let p = Vec2::new(x as f32, y as f32); lo = lo.min(p); hi = hi.max(p); } } }
            if (hi - lo).min_element() > h * 0.08 { let d = hi - lo; put(ANIMAL[3].2, Vec2::new(lo.x + d.x * 0.25, lo.y + d.y * 0.86)); put(ANIMAL[3].3, Vec2::new(hi.x - d.x * 0.04, lo.y + d.y * 0.74)); }
            // The tail runs to the far end at the back.
            let base = Vec2::new(left + long * 0.06, top + (belly - top) * 0.22);
            let mut tip = (0., base);
            for y in 0..self.h { for x in 0..(left + long * 0.2) as usize { let p = Vec2::new(x as f32 + 0.5, y as f32 + 0.5); if self.on[y * self.w + x] && (p.x < left - w * 0.01 || p.y < top - h * 0.03) && p.y < belly && p.distance(base) > tip.0 { tip = (p.distance(base), p); } } }
            if tip.0 > h * 0.12 {
                let across = (tip.1 - base).perp().normalize();
                let on = |t: f32| { let p = base.lerp(tip.1, t); let p = (0..(h * 0.12) as i32).flat_map(|d| [p + across * d as f32, p - across * d as f32]).find(|p| self.has(*p)).unwrap_or(p); self.run(p, across).map_or(p, |(a, b)| if b - a < h * 0.25 { p + across * (a + b) * 0.5 } else { p }) };
                put(ANIMAL[4].2, base); put(ANIMAL[4].3, on(0.36)); put(ANIMAL[5].3, on(0.68)); put(ANIMAL[6].3, base.lerp(tip.1, 0.97));
            }
            for (i, front) in [(7, true), (10, false)] {
                let (Some(k), Some(f)) = (pick(&at_knee, front, other), pick(&at_heel, front, other)) else { continue };
                let hip = if front { chest.x - long * 0.03 } else { hips.x + long * 0.02 };
                put(ANIMAL[i].2, Vec2::new(k + (hip - k) * 0.25, belly - (belly - top) * 0.25)); put(ANIMAL[i].3, Vec2::new(k, knee));
                put(ANIMAL[i + 1].3, Vec2::new(f, heel)); put(ANIMAL[i + 2].3, Vec2::new(f + w * 0.05, h * 0.965));
            }
        }
        Some(out)
    }
    /// The joints of a person who stands facing us with the arms off the body. Nothing when it does not look like one.
    fn person(&self) -> Option<HashMap<((i32, i32), bool), Vec2>> {
        let (w, h) = (self.w as f32, self.h as f32);
        // The middle is the middle of the head.
        let (mut sum, mut n) = (0., 0.);
        for y in 0..self.h / 8 { for x in 0..self.w { if self.on[y * self.w + x] { sum += x as f32 + 0.5; n += 1.; } } }
        if n == 0. { return None; }
        let cx = sum / n;
        let wide = |y: f32| self.run(Vec2::new(cx, y), Vec2::X).map(|(a, b)| b - a + 1.);
        // The neck is the narrow place under the head.
        let rows: Vec<(f32, f32)> = (0..self.h).filter_map(|y| wide(y as f32 + 0.5).map(|v| (y as f32 + 0.5, v))).collect();
        let most = |a: f32, b: f32| rows.iter().filter(|r| r.0 >= a && r.0 < b).map(|r| r.1).fold(0., f32::max);
        let slim = rows.iter().filter(|r| r.0 > h * 0.08 && r.0 < h * 0.55 && most(0., r.0) > r.1 * 1.25 && most(r.0, r.0 + h * 0.2) > r.1 * 1.25).map(|r| r.1).fold(f32::INFINITY, f32::min);
        if !slim.is_finite() { return None; }
        let at: Vec<f32> = rows.iter().filter(|r| r.0 > h * 0.08 && r.0 < h * 0.55 && r.1 <= slim + 1.).map(|r| r.0).collect();
        let neck = at[0] + (at.iter().take_while(|y| **y < at[0] + h * 0.1).last()? - at[0]) * 0.6;
        // The legs part where the middle turns clear.
        let fork = (0..self.h).rev().map(|y| y as f32 + 0.5).find(|y| self.has(Vec2::new(cx, *y)))?;
        if fork > h * 0.94 || fork < neck + h * 0.12 { return None; }
        let trunk = fork - neck;
        let half = rows.iter().filter(|r| r.0 > neck + trunk * 0.3 && r.0 < fork - trunk * 0.1).map(|r| r.1).fold(f32::INFINITY, f32::min) * 0.5;
        if !half.is_finite() { return None; }
        let hips = fork - trunk * 0.12;
        let unit = |p: Vec2| p / Vec2::new(w, h);
        let mut out = HashMap::new();
        let mut put = |p: [f32; 2], other: bool, q: Vec2| { out.insert((key(p), other), unit(q)); };
        for other in [false, true] {
            put(PERSON[0].2, other, Vec2::new(cx, hips)); put(PERSON[0].3, other, Vec2::new(cx, hips - trunk * 0.33));
            put(PERSON[1].3, other, Vec2::new(cx, neck)); put(PERSON[2].3, other, Vec2::new(cx, h * 0.03));
            let s = if other { -1. } else { 1. };
            // A leg runs down the middle of its paint.
            let mut leg = vec![];
            let mut x = cx + s * (half * 0.5).max(2.);
            for (k, y) in [fork + (h - fork) * 0.08, fork + (h - fork) * 0.5, fork + (h - fork) * 0.86].into_iter().enumerate() {
                let from = (0..(w * 0.2) as i32).flat_map(|d| [x + d as f32, x - d as f32]).find(|x| (x - cx) * s > 0. && self.has(Vec2::new(*x, y)))?;
                let (a, b) = self.run(Vec2::new(from, y), Vec2::X)?;
                x = from + (a + b) * 0.5;
                leg.push(Vec2::new(x, if k == 0 { hips } else { y }));
            }
            // The toe is the far end of the lowest paint on that side.
            let low: Vec<f32> = (0..self.w).map(|i| i as f32 + 0.5).filter(|i| (i - cx) * s > 0. && (0..(h * 0.07) as usize).any(|d| self.has(Vec2::new(*i, h - 0.5 - d as f32)))).collect();
            let (a, b) = (low.iter().copied().fold(f32::INFINITY, f32::min), low.iter().copied().fold(f32::NEG_INFINITY, f32::max));
            if !a.is_finite() { return None; }
            let toe = if (b - leg[2].x).abs() > (a - leg[2].x).abs() { b } else { a };
            put(PERSON[6].2, other, leg[0]); put(PERSON[6].3, other, leg[1]); put(PERSON[7].3, other, leg[2]);
            put(PERSON[8].3, other, Vec2::new(leg[2].x + (toe - leg[2].x) * 0.8, h * 0.97));
            // The hand reaches out to the side; of what does, it is the paint farthest from the shoulder.
            let shoulder = Vec2::new(cx + s * half * 0.82, neck + trunk * 0.17);
            let rows = neck as usize..((fork + h * 0.12) as usize).min(self.h);
            let side = rows.clone().flat_map(|y| (0..self.w).filter(move |x| self.on[y * self.w + x])).map(|x| (x as f32 + 0.5 - cx) * s).fold(0., f32::max);
            let mut tip = (0., shoulder);
            for y in rows { for x in 0..self.w {
                let p = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
                if (p.x - cx) * s > (side * 0.8).max(half * 1.15) && self.on[y * self.w + x] && p.distance(shoulder) > tip.0 { tip = (p.distance(shoulder), p); }
            } }
            if tip.0 < trunk * 0.5 { return None; }
            let across = (tip.1 - shoulder).perp().normalize();
            let on = |t: f32| { let p = shoulder.lerp(tip.1, t); let p = (0..(h * 0.06) as i32).flat_map(|d| [p + across * d as f32, p - across * d as f32]).find(|p| self.has(*p)).unwrap_or(p); self.run(p, across).map_or(p, |(a, b)| if b - a < h * 0.2 { p + across * (a + b) * 0.5 } else { p }) };
            put(PERSON[3].2, other, shoulder); put(PERSON[3].3, other, on(0.47)); put(PERSON[4].3, other, on(0.82)); put(PERSON[5].3, other, shoulder.lerp(tip.1, 0.97));
        }
        // Legs and trunk begin at the same place.
        Some(out)
    }
}

fn side(name: &str) -> Option<&str> { name.strip_suffix(" L") }

impl Project {
    /// Where the visible artwork lies at rest, without its clear edges; the canvas when there is none.
    pub fn art_box(&self) -> Result<(Vec2, Vec2)> {
        let rig = self.scene.validate()?;
        let pose = rig.evaluate(&self.scene, None, 0., false);
        let (mut lo, mut hi) = (Vec2::INFINITY, Vec2::NEG_INFINITY);
        for slot in self.scene.slots.iter().filter(|s| s.visible) {
            let Some(a) = self.scene.attachment_for(slot, self.scene.default_skin.as_deref()) else { continue };
            let (Some(world), Some(tex)) = (pose.slot_transform(&rig, slot, a), self.textures.get(&a.texture)) else { continue };
            let img = tex.decode()?;
            let (mut p, mut q) = ((u32::MAX, u32::MAX), (0, 0));
            for (x, y, c) in img.enumerate_pixels() { if c.0[3] > 8 { p = (p.0.min(x), p.1.min(y)); q = (q.0.max(x + 1), q.1.max(y + 1)); } }
            if p.0 >= q.0 { continue; }
            let k = Vec2::new(a.width as f32 / img.width() as f32, a.height as f32 / img.height() as f32);
            for (x, y) in [(p.0, p.1), (q.0, p.1), (p.0, q.1), (q.0, q.1)] { let v = world.transform_point2(Vec2::new(x as f32, y as f32) * k); lo = lo.min(v); hi = hi.max(v); }
        }
        if (hi - lo).min_element() > 4. { return Ok((lo, hi)); }
        let c = Vec2::new(self.scene.canvas.width as f32, self.scene.canvas.height as f32);
        let h = c.y * 0.84;
        let w = (h * 0.62).min(c.x * 0.84);
        Ok((Vec2::new((c.x - w) * 0.5, c.y * 0.08), Vec2::new((c.x + w) * 0.5, c.y * 0.92)))
    }

    /// Lays a whole skeleton over the artwork. `back` lets it look to the left. `name` gives the words for a bone.
    pub fn add_template(&mut self, kind: Template, back: bool, name: impl Fn(&str) -> String) -> Result<Vec<Id>> {
        let (lo, hi) = self.art_box()?;
        let root = match self.scene.bones.first() {
            Some(b) => b.id.clone(),
            None => self.add_bone(name("Root"), None, Vec2::new((lo.x + hi.x) * 0.5, hi.y), Vec2::new((lo.x + hi.x) * 0.5 + 24., hi.y))?,
        };
        let rows: &[Row] = match kind { Template::Person => &PERSON, Template::Animal => &ANIMAL };
        let fit = match (kind, self.shadow(lo, hi)?) {
            (Template::Person, Some(m)) => m.person().unwrap_or_default(),
            (Template::Animal, Some(m)) => { let m = if back { m.turned() } else { m }; m.animal().unwrap_or_default().into_iter().map(|(k, q)| (k, if back { Vec2::new(1. - q.x, q.y) } else { q })).collect() }
            _ => HashMap::new(),
        };
        let mut made: HashMap<String, Id> = HashMap::new();
        let mut out = vec![];
        let sides: &[&str] = &["L", "R"];
        for (row, parent, a, b) in rows {
            for s in if side(row).is_some() { sides } else { &sides[..1] } {
                let other = *s == "R";
                let turn = |n: &str| if other { side(n).map_or(n.to_string(), |n| format!("{n} R")) } else { n.to_string() };
                let place = |p: [f32; 2]| {
                    // What the outline of the drawing tells counts more than the usual proportions.
                    if let Some(q) = fit.get(&(key(p), other)) { return lo + (hi - lo) * *q; }
                    let mut p = Vec2::from_array(p);
                    // The far legs of an animal stand a little aside; a person's other half is the mirror.
                    if other { match kind { Template::Person => p.x = 1. - p.x, Template::Animal => p.x += if row.contains("ront") { -0.06 } else { 0.06 } } }
                    if back { p.x = 1. - p.x; }
                    lo + (hi - lo) * p
                };
                let label = match side(row) { Some(n) => name(&format!("{n} {s}")), None => name(row) };
                let label = self.free_bone_name(&label);
                let under = if parent.is_empty() { root.clone() } else { made.get(&turn(parent)).or_else(|| made.get(*parent)).cloned().ok_or("Unknown parent")? };
                let id = self.add_bone(label, Some(under), place(*a), place(*b))?;
                made.insert(turn(row), id.clone());
                out.push(id);
            }
        }
        // Each limb stands together in the list.
        let first = self.scene.bones.len() - out.len();
        let new = self.scene.bones.split_off(first);
        let mut todo: Vec<Id> = vec![root];
        while let Some(up) = todo.pop() {
            if let Some(b) = new.iter().find(|b| b.id == up) { self.scene.bones.push(b.clone()); }
            todo.extend(new.iter().rev().filter(|b| b.parent.as_ref() == Some(&up)).map(|b| b.id.clone()));
        }
        self.scene.validate()?;
        Ok(out)
    }
    /// The outline of everything drawn inside a box, small.
    fn shadow(&self, lo: Vec2, hi: Vec2) -> Result<Option<Shadow>> {
        let rig = self.scene.validate()?;
        let pose = rig.evaluate(&self.scene, None, 0., false);
        let size = hi - lo;
        let k = 240. / size.max_element();
        let (w, h) = (((size.x * k) as usize).max(1), ((size.y * k) as usize).max(1));
        let mut on = vec![false; w * h];
        let mut any = false;
        for slot in self.scene.slots.iter().filter(|s| s.visible) {
            let Some(a) = self.scene.attachment_for(slot, self.scene.default_skin.as_deref()) else { continue };
            let (Some(world), Some(tex)) = (pose.slot_transform(&rig, slot, a), self.textures.get(&a.texture)) else { continue };
            let (img, back) = (tex.decode()?, world.inverse());
            let z = Vec2::new(img.width() as f32 / a.width as f32, img.height() as f32 / a.height as f32);
            for y in 0..h { for x in 0..w {
                let p = back.transform_point2(lo + Vec2::new(x as f32 + 0.5, y as f32 + 0.5) / Vec2::new(w as f32, h as f32) * size) * z;
                if p.x >= 0. && p.y >= 0. && p.x < img.width() as f32 && p.y < img.height() as f32 && img.get_pixel(p.x as u32, p.y as u32).0[3] > 60 { on[y * w + x] = true; any = true; }
            } }
        }
        Ok(any.then_some(Shadow { w, h, on }))
    }

    /// Which way the drawn animal looks.
    pub fn looks_left(&self) -> Result<bool> { let (lo, hi) = self.art_box()?; Ok(self.shadow(lo, hi)?.is_some_and(|m| m.looks_left())) }
    /// Takes a skeleton away again that holds nothing yet.
    pub fn drop_bones(&mut self, ids: &[Id]) -> Result<()> { for id in ids.iter().rev() { if self.scene.bone(id).is_some() { self.delete_bone(id)?; } } Ok(()) }

    /// Moves a joint together with the ends of the bones that meet there.
    pub fn move_joint_with(&mut self, id: &str, to: Vec2) -> Result<()> {
        let at = self.ends(id)?.0;
        let up = self.scene.bone(id).and_then(|b| b.parent.clone());
        let mut with = vec![];
        if let Some(up) = &up {
            if self.scene.bone(up).is_some_and(|b| b.length > 0.5) && self.ends(up)?.1.distance(at) < 1. { with.push((up.clone(), true)); }
            if !with.is_empty() { for b in self.scene.bones.iter().filter(|b| b.parent.as_ref() == Some(up) && b.id != id).map(|b| b.id.clone()).collect::<Vec<_>>() { if self.ends(&b)?.0.distance(at) < 1. { with.push((b, false)); } } }
        }
        self.move_joint(id, to)?;
        for (b, tip) in with { if tip { self.move_tip(&b, to)?; } else { self.move_joint(&b, to)?; } }
        Ok(())
    }
    /// Moves the end of a bone together with the bones that start there.
    pub fn move_tip_with(&mut self, id: &str, to: Vec2) -> Result<()> {
        let at = self.ends(id)?.1;
        let mut with = vec![];
        for b in self.scene.bones.iter().filter(|b| b.parent.as_deref() == Some(id)).map(|b| b.id.clone()).collect::<Vec<_>>() { if self.ends(&b)?.0.distance(at) < 1. { with.push(b); } }
        self.move_tip(id, to)?;
        for b in with { self.move_joint(&b, to)?; }
        Ok(())
    }
    fn ends(&self, id: &str) -> Result<(Vec2, Vec2)> { let (a, b, _) = self.bone_line(id)?; Ok((a, b)) }

    /// How many pictures still hang on the root, or on nothing that moves.
    pub fn loose_pictures(&self) -> usize {
        let Some(root) = self.scene.bones.first().map(|b| &b.id) else { return 0 };
        self.scene.slots.iter().filter(|s| s.bone == *root && self.scene.attachments.iter().any(|a| a.slot == s.id)).count()
    }
    /// Ties each picture that still hangs on the root to the bone that lies on it. A picture with several bones
    /// on it gets a mesh and bends. Answers how many were tied, and how many of them bend.
    pub fn tie_pictures(&mut self) -> Result<(usize, usize)> {
        let root = self.scene.bones.first().ok_or("Unknown bone")?.id.clone();
        let rig = self.scene.validate()?;
        let pose = rig.evaluate(&self.scene, None, 0., false);
        let bones: Vec<(Id, Vec2, Vec2)> = self.scene.bones.iter().enumerate().filter(|(_, b)| b.id != root && b.length > 0.5).map(|(i, b)| (b.id.clone(), pose.world[i].translation, pose.world[i].transform_point2(Vec2::new(b.length, 0.)))).collect();
        if bones.is_empty() { return Err("Draw the bones first.".into()); }
        struct Pic { slot: Id, at: Id, img: RgbaImage, on: Vec<f32>, near: Vec<f32> }
        let mut pics = vec![];
        for slot in self.scene.slots.iter().filter(|s| s.bone == root) {
            let Some(a) = self.scene.attachment_for(slot, self.scene.default_skin.as_deref()).or_else(|| self.scene.attachments.iter().find(|a| a.slot == slot.id)) else { continue };
            let img = self.textures.get(&a.texture).ok_or("Missing texture")?.decode()?;
            let world = pose.slot_transform(&rig, slot, a).ok_or("Unknown slot")?;
            let back = world.inverse();
            let (w, h) = (img.width() as f32, img.height() as f32);
            let k = Vec2::new(w / a.width as f32, h / a.height as f32);
            let paint = |p: Vec2| p.x >= 0. && p.y >= 0. && p.x < w && p.y < h && img.get_pixel(p.x as u32, p.y as u32).0[3] > 24;
            // How much of each bone lies on paint.
            let on: Vec<f32> = bones.iter().map(|(_, a, b)| (0..24).filter(|i| paint(back.transform_point2(a.lerp(*b, (*i as f32 + 0.5) / 24.)) * k)).count() as f32 / 24.).collect();
            let step = ((w * h / 5000.).sqrt() as u32).max(1);
            let mut near = vec![0.; bones.len()];
            let mut n = 0.;
            for y in (step / 2..img.height()).step_by(step as usize) { for x in (step / 2..img.width()).step_by(step as usize) {
                if img.get_pixel(x, y).0[3] <= 24 { continue; }
                let p = world.transform_point2(Vec2::new(x as f32 + 0.5, y as f32 + 0.5) / k);
                let far = |i: usize| { let (_, a, b) = &bones[i]; p.distance(crate::rigging::to_line(p, *a, *b)) };
                // A bone that runs over the paint comes before one beside it.
                let best = (0..bones.len()).min_by(|i, j| (on[*i] < 0.3, far(*i)).partial_cmp(&(on[*j] < 0.3, far(*j))).unwrap()).unwrap();
                near[best] += 1.; n += 1.;
            } }
            if n == 0. { continue; }
            for v in &mut near { *v /= n; }
            pics.push(Pic { slot: slot.id.clone(), at: a.id.clone(), img, on, near });
        }
        let most: Vec<f32> = (0..bones.len()).map(|i| pics.iter().filter(|p| p.on[i] >= 0.5).map(|p| p.near[i]).fold(0., f32::max)).collect();
        let (mut tied, mut bend) = (0, 0);
        for p in &pics {
            // A bone belongs to the picture it fills best. An arm in front of the body does not pull at the body.
            let mut own: Vec<usize> = (0..bones.len()).filter(|&i| p.on[i] >= 0.5 && p.near[i] > 0.02 && p.near[i] >= most[i] * 0.5).collect();
            own.sort_by(|a, b| p.near[*b].total_cmp(&p.near[*a]));
            let first = own.first().copied().unwrap_or_else(|| (0..bones.len()).max_by(|a, b| p.near[*a].total_cmp(&p.near[*b])).unwrap());
            self.rebind_slot(&p.slot, &bones[first].0)?;
            tied += 1;
            if own.len() < 2 { continue; }
            let a = self.scene.attachments.iter().find(|a| a.id == p.at).unwrap();
            let (w, h) = (a.width, a.height);
            if a.mesh.is_none() {
                let mut m = shape_mesh(&p.img, own.len())?;
                for v in &mut m.vertices { (v.x, v.y) = (v.u * w as f32, v.v * h as f32); }
                self.scene.attachments.iter_mut().find(|a| a.id == p.at).unwrap().mesh = Some(m);
            }
            let ids: Vec<Id> = own.iter().map(|i| bones[*i].0.clone()).collect();
            self.weights_of(&p.at, Some(&ids))?;
            bend += 1;
        }
        self.scene.validate()?;
        Ok((tied, bend))
    }
}

/// An even net that follows the paint, also into the gaps between arms and body. For one picture of a whole figure.
/// The more bones it has to follow, the finer it gets.
pub fn shape_mesh(img: &RgbaImage, bones: usize) -> Result<Mesh> {
    let (w, h) = img.dimensions();
    let cell = (w.max(h) as f32 / (16. + 12. * bones as f32).clamp(28., 88.)).max(3.);
    let (nx, ny) = (((w as f32 / cell).ceil() as usize).max(1), ((h as f32 / cell).ceil() as usize).max(1));
    let (cx, cy) = (w as f32 / nx as f32, h as f32 / ny as f32);
    let mut on = vec![false; nx * ny];
    for (x, y, c) in img.enumerate_pixels() {
        if c.0[3] <= 3 { continue; }
        // A pixel at the border of a cell also counts for the next, so that soft edges stay inside.
        for dy in [-1., 1.] { for dx in [-1., 1.] {
            let (i, j) = ((x as f32 + 0.5 + dx) / cx, (y as f32 + 0.5 + dy) / cy);
            if i >= 0. && j >= 0. && (i as usize) < nx && (j as usize) < ny { on[j as usize * nx + i as usize] = true; }
        } }
    }
    if !on.contains(&true) { return Err("This image has no opaque pixels to mesh.".into()); }
    loop {
        // Cells that only touch at a corner get a neighbour, and loose pieces a bridge.
        let mut done = true;
        for j in 1..ny { for i in 1..nx {
            let at = [(j - 1) * nx + i - 1, (j - 1) * nx + i, j * nx + i - 1, j * nx + i];
            if on[at[0]] && on[at[3]] && !on[at[1]] && !on[at[2]] || on[at[1]] && on[at[2]] && !on[at[0]] && !on[at[3]] { for k in at { on[k] = true; } done = false; }
        } }
        if !done { continue; }
        let mut part = vec![usize::MAX; nx * ny];
        let mut parts: Vec<Vec<usize>> = vec![];
        for s in 0..on.len() {
            if !on[s] || part[s] != usize::MAX { continue; }
            let (mut todo, mut cells) = (vec![s], vec![]);
            part[s] = parts.len();
            while let Some(k) = todo.pop() {
                cells.push(k);
                let (i, j) = (k % nx, k / nx);
                let mut go = |k: usize| if on[k] && part[k] == usize::MAX { part[k] = parts.len(); todo.push(k); };
                if i > 0 { go(k - 1); } if i + 1 < nx { go(k + 1); } if j > 0 { go(k - nx); } if j + 1 < ny { go(k + nx); }
            }
            parts.push(cells);
        }
        if parts.len() < 2 { break; }
        parts.sort_by_key(|p| std::cmp::Reverse(p.len()));
        let (mut best, mut pair) = (usize::MAX, (0, 0));
        for &a in &parts[0] { for &b in parts[1..].iter().flatten() { let d = (a % nx).abs_diff(b % nx) + (a / nx).abs_diff(b / nx); if d < best { best = d; pair = (a, b); } } }
        let ((mut i, mut j), (u, v)) = ((pair.0 % nx, pair.0 / nx), (pair.1 % nx, pair.1 / nx));
        while (i, j) != (u, v) { if i != u { if i < u { i += 1 } else { i -= 1 } } else if j < v { j += 1 } else { j -= 1 } on[j * nx + i] = true; }
    }
    let mut m = Mesh { vertices: vec![], triangles: vec![] };
    let mut corner = HashMap::new();
    for j in 0..ny { for i in 0..nx {
        if !on[j * nx + i] { continue; }
        let mut c = |x: usize, y: usize| *corner.entry((x, y)).or_insert_with(|| { let (px, py) = (x as f32 * cx, y as f32 * cy); m.vertices.push(Vertex { x: px, y: py, u: (px / w as f32).clamp(0., 1.), v: (py / h as f32).clamp(0., 1.), weights: vec![] }); m.vertices.len() as u32 - 1 });
        let (a, b, d, e) = (c(i, j), c(i + 1, j), c(i, j + 1), c(i + 1, j + 1));
        if (i + j) % 2 == 0 { m.triangles.extend([a, b, e, a, e, d]); } else { m.triangles.extend([a, b, d, b, e, d]); }
    } }
    mesh_edit::validate_topology(&m)?;
    Ok(m)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::document::Texture;
    use image::Rgba;
    fn capsule(img: &mut RgbaImage, a: Vec2, b: Vec2, r: f32) { for (x, y, p) in img.enumerate_pixels_mut() { let q = Vec2::new(x as f32 + 0.5, y as f32 + 0.5); if q.distance(crate::rigging::to_line(q, a, b)) < r { *p = Rgba([90, 120, 200, 255]); } } }
    /// A flat figure where the person template lies, `parts` true for one picture a limb.
    fn figure(parts: bool) -> Project {
        let (w, h) = (300u32, 480u32);
        let mut p = Project::empty("Figure", Canvas { width: w, height: h, ..Default::default() });
        if p.scene.bones.is_empty() { p.add_bone("Root".into(), None, Vec2::new(150., 470.), Vec2::new(170., 470.)).unwrap(); }
        let root = p.scene.bones[0].id.clone();
        let at = |x: f32, y: f32| Vec2::new(20. + 260. * x, 10. + 460. * y);
        let mut limbs: Vec<(&str, Vec<(Vec2, Vec2, f32)>)> = vec![("Trunk", vec![(at(0.5, 0.34), at(0.5, 0.56), 32.)]), ("Skull", vec![(at(0.5, 0.11), at(0.5, 0.15), 44.)])];
        for (s, n) in [(1., ["ArmL", "LegL"]), (-1., ["ArmR", "LegR"])] {
            let x = |v: f32| 0.5 + s * v;
            limbs.push((n[0], vec![(at(x(0.14), 0.30), at(x(0.42), 0.60), 12.)]));
            limbs.push((n[1], vec![(at(x(0.07), 0.60), at(x(0.09), 0.93), 14.), (at(x(0.09), 0.93), at(x(0.17), 0.97), 10.)]));
        }
        let mut whole = RgbaImage::new(w, h);
        for (n, l) in &limbs {
            let mut one = RgbaImage::new(w, h);
            for (a, b, r) in l { capsule(if parts { &mut one } else { &mut whole }, *a, *b, *r); }
            if parts { p.add_image(n.to_string(), &root, Texture::from_rgba(one).unwrap(), Transform::default(), true).unwrap(); }
        }
        if !parts { p.add_image("All".into(), &root, Texture::from_rgba(whole).unwrap(), Transform::default(), true).unwrap(); }
        p
    }
    #[test] fn both_skeletons_are_whole_and_know_their_sides() {
        for (kind, n) in [(Template::Person, 15), (Template::Animal, 19)] { for back in [false, true] {
            let mut p = figure(false);
            let ids = p.add_template(kind, back, |n| n.into()).unwrap();
            assert_eq!(ids.len(), n);
            let pair = crate::clips::pairs(&p.scene);
            for (i, b) in p.scene.bones.iter().enumerate() {
                let twin = b.name.strip_suffix(" L").map(|n| format!("{n} R")).or_else(|| b.name.strip_suffix(" R").map(|n| format!("{n} L")));
                assert_eq!(pair[i].map(|j| p.scene.bones[j].name.clone()), twin);
                if let (Some(s), Some(up)) = (b.name.rsplit(' ').next().filter(|s| matches!(*s, "L" | "R")), &b.parent) { let up = &p.scene.bone(up).unwrap().name; assert!(up.ends_with(s) || !up.ends_with(" L") && !up.ends_with(" R"), "{} on {up}", b.name); }
            }
            p.drop_bones(&ids).unwrap();
            assert_eq!(p.scene.bones.len(), 1);
            p.add_template(kind, back, |n| n.into()).unwrap();
            // A second one does not take the names of the first.
            p.add_template(kind, back, |n| n.into()).unwrap();
            let mut names: Vec<_> = p.scene.bones.iter().map(|b| &b.name).collect(); let all = names.len(); names.sort(); names.dedup(); assert_eq!(names.len(), all);
        } }
    }
    #[test] fn a_drawing_tells_where_its_joints_are() {
        // A big head, short legs and long arms: far from the usual proportions.
        let (w, h) = (400u32, 400u32);
        let mut p = Project::empty("Chibi", Canvas { width: w, height: h, ..Default::default() });
        let root = p.scene.bones[0].id.clone();
        let mut img = RgbaImage::new(w, h);
        for (a, b, r) in [((200., 110.), (200., 110.), 90.), ((200., 190.), (200., 215.), 14.), ((200., 245.), (200., 285.), 38.), ((172., 226.), (60., 300.), 11.), ((228., 226.), (340., 300.), 11.), ((180., 300.), (172., 360.), 13.), ((220., 300.), (228., 360.), 13.)] { capsule(&mut img, Vec2::new(a.0, a.1), Vec2::new(b.0, b.1), r); }
        p.add_image("All".into(), &root, Texture::from_rgba(img).unwrap(), Transform::default(), true).unwrap();
        p.add_template(Template::Person, false, |n| n.into()).unwrap();
        let end = |n: &str| { let id = p.scene.bones.iter().find(|b| b.name == n).unwrap().id.clone(); p.ends(&id).unwrap() };
        for (at, want, off) in [(end("Head").0, (200., 207.), 10.), (end("Hand L").1, (345., 303.), 12.), (end("Hand R").1, (55., 303.), 12.), (end("Lower leg L").1, (226., 352.), 16.), (end("Lower leg R").1, (174., 352.), 16.), (end("Upper arm L").0, (232., 224.), 14.)] { assert!(at.distance(Vec2::new(want.0, want.1)) < off, "{at} {want:?}"); }
        // Parents stand before their children, limb by limb.
        let names: Vec<_> = p.scene.bones.iter().map(|b| b.name.as_str()).collect();
        assert_eq!(names[..7], ["Root", "Hips", "Chest", "Head", "Upper arm L", "Lower arm L", "Hand L"]);
    }
    #[test] fn an_animal_is_read_from_its_outline_in_both_directions() {
        for left in [false, true] {
            let mut img = RgbaImage::new(360, 280);
            for (a, b, r) in [((115., 135.), (225., 130.), 30.), ((105., 155.), (106., 230.), 10.), ((130., 155.), (138., 230.), 9.), ((212., 155.), (210., 230.), 9.), ((240., 155.), (240., 230.), 10.), ((250., 112.), (270., 90.), 19.), ((284., 84.), (290., 84.), 32.), ((100., 120.), (42., 52.), 7.)] { capsule(&mut img, Vec2::new(a.0, a.1), Vec2::new(b.0, b.1), r); }
            if left { image::imageops::flip_horizontal_in_place(&mut img); }
            let mut p = Project::empty("Cat", Canvas { width: 360, height: 280, ..Default::default() });
            let root = p.scene.bones[0].id.clone();
            p.add_image("All".into(), &root, Texture::from_rgba(img).unwrap(), Transform::default(), true).unwrap();
            assert_eq!(p.looks_left().unwrap(), left);
            p.add_template(Template::Animal, left, |n| n.into()).unwrap();
            let end = |n: &str| { let id = p.scene.bones.iter().find(|b| b.name == n).unwrap().id.clone(); let mut e = p.ends(&id).unwrap(); if left { e.0.x = 360. - e.0.x; e.1.x = 360. - e.1.x; } e };
            for (n, at, want) in [("tail", end("Tail 3").1, (42., 52.)), ("near back", end("Upper back leg L").1, (105., 190.)), ("far back", end("Upper back leg R").1, (133., 190.)), ("near front", end("Lower front leg L").1, (240., 225.)), ("far front", end("Lower front leg R").1, (210., 225.)), ("chest", end("Chest").1, (232., 130.)), ("neck", end("Head").0, (268., 96.))] { assert!(at.distance(Vec2::new(want.0, want.1)) < 18., "{n} {at} {want:?}"); }
            assert_eq!(p.tie_pictures().unwrap(), (1, 1));
        }
    }
    #[test] fn joints_move_together() {
        let mut p = figure(false);
        p.add_template(Template::Person, false, |n| n.into()).unwrap();
        let id = |p: &Project, n: &str| p.scene.bones.iter().find(|b| b.name == n).unwrap().id.clone();
        let (up, low) = (id(&p, "Upper arm L"), id(&p, "Lower arm L"));
        let (shoulder, hand) = (p.ends(&up).unwrap().0, p.ends(&low).unwrap().1);
        let to = p.ends(&low).unwrap().0 + Vec2::new(9., -14.);
        p.move_joint_with(&low, to).unwrap();
        assert!(p.ends(&up).unwrap().1.distance(to) < 0.05 && p.ends(&low).unwrap().0.distance(to) < 0.05);
        assert!(p.ends(&up).unwrap().0.distance(shoulder) < 0.05 && p.ends(&low).unwrap().1.distance(hand) < 0.05);
        let to = to + Vec2::new(5., 5.);
        p.move_tip_with(&up, to).unwrap();
        assert!(p.ends(&low).unwrap().0.distance(to) < 0.05);
    }
    #[test] fn cut_parts_find_their_bones() {
        let mut p = figure(true);
        p.add_template(Template::Person, false, |n| n.into()).unwrap();
        assert_eq!(p.loose_pictures(), 6);
        assert_eq!(p.tie_pictures().unwrap().0, 6);
        assert_eq!(p.loose_pictures(), 0);
        let holds = |n: &str| { let s = p.scene.slots.iter().find(|s| s.name == n).unwrap(); let a = p.scene.attachments.iter().find(|a| a.slot == s.id).unwrap();
            let mut v: Vec<String> = a.mesh.iter().flat_map(|m| &m.vertices).flat_map(|v| &v.weights).map(|w| w.bone.clone()).chain([s.bone.clone()]).map(|b| p.scene.bone(&b).unwrap().name.clone()).collect(); v.sort(); v.dedup(); v };
        assert_eq!(holds("Skull"), ["Head"]);
        assert_eq!(holds("Trunk"), ["Chest", "Hips"]);
        assert_eq!(holds("ArmL"), ["Hand L", "Lower arm L", "Upper arm L"]);
        assert_eq!(holds("LegR"), ["Foot R", "Lower leg R", "Upper leg R"]);
    }
    #[test] fn one_flat_figure_bends_limb_by_limb() {
        let mut p = figure(false);
        p.add_template(Template::Person, false, |n| n.into()).unwrap();
        assert_eq!(p.tie_pictures().unwrap(), (1, 1));
        let mut a = Animation::new("a".into(), "A".into(), 1.);
        let arm = p.scene.bones.iter().find(|b| b.name == "Upper arm L").unwrap();
        a.set_key(&arm.id, Property::Rotation, 0., arm.rest.rotation - 1.2).unwrap();
        let rig = p.scene.validate().unwrap();
        let (rest, pose) = (rig.evaluate(&p.scene, None, 0., false), rig.evaluate(&p.scene, Some(&a), 0., false));
        let at = &p.scene.attachments[0];
        let place = |q: &Pose| at.mesh.as_ref().unwrap().vertices.iter().map(|v| v.weights.iter().map(|w| q.world[rig.by_id[&w.bone]].transform_point2(Vec2::new(w.x, w.y)) * w.weight).sum::<Vec2>()).collect::<Vec<_>>();
        let (r, q) = (place(&rest), place(&pose));
        // The arm swings, everything below the chest and the other side stays.
        let (mut moved, mut still) = (0, 0);
        for (r, q) in r.iter().zip(&q) {
            if r.x > 230. && r.y > 210. && r.y < 320. { assert!(r.distance(*q) > 50., "{r} {q}"); moved += 1; }
            if r.x < 140. || r.y > 330. { assert!(r.distance(*q) < 4., "{r} {q}"); still += 1; }
        }
        assert!(moved > 10 && still > 100);
    }
    #[test] fn loose_dots_and_corners_still_make_one_net() {
        let mut img = RgbaImage::new(200, 200);
        capsule(&mut img, Vec2::new(30., 30.), Vec2::new(60., 60.), 9.); capsule(&mut img, Vec2::new(170., 160.), Vec2::new(170., 160.), 4.); capsule(&mut img, Vec2::new(20., 180.), Vec2::new(21., 180.), 3.);
        let m = shape_mesh(&img, 6).unwrap();
        assert!(m.vertices.len() > 30);
        assert!(shape_mesh(&RgbaImage::new(20, 20), 2).is_err());
    }
}
