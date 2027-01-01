//! Hair, tails and clothes that follow by themselves. Each bone that sways keeps its tip as a small weight on a
//! spring: it is pulled to where the animation wants it, a little late, and swings past it. The Godot player
//! (godot/addons/ply/runtime/ply_sway.gd) does exactly the same, so what moves here moves alike in the game.
use crate::model::*;
use glam::{Affine2, Vec2};
use serde::{Deserialize, Serialize};
use std::{collections::HashSet, f32::consts::TAU};

/// How a bone sways, and all bones below it that do not say otherwise.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Sway {
    pub bone: Id,
    /// From stiff (0) to loose (1).
    pub soft: f32,
    /// How long it goes on swinging, from not at all (0) to long (1).
    pub bounce: f32,
    /// How much it hangs down: 0 keeps the drawn shape.
    pub weight: f32,
    /// A breeze to the right, or to the left when negative.
    pub wind: f32,
}
impl Sway {
    pub fn hair(bone: &str) -> Self { Self { bone: bone.into(), soft: 0.5, bounce: 0.45, weight: 0.15, wind: 0. } }
    pub fn tail(bone: &str) -> Self { Self { bone: bone.into(), soft: 0.6, bounce: 0.65, weight: 0., wind: 0. } }
    pub fn cloth(bone: &str) -> Self { Self { bone: bone.into(), soft: 0.4, bounce: 0.2, weight: 0.35, wind: 0.15 } }
}
/// The numbers of a spring for a bone of length one; the force grows with the length, so size does not matter.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spring { pub pull: f32, pub drag: f32, pub fall: f32, pub wind: f32 }
impl From<&Sway> for Spring {
    fn from(s: &Sway) -> Self {
        let turn = TAU * 4.5 * (0.75f32 / 4.5).powf(s.soft);
        let pull = turn * turn;
        Self { pull, drag: 2. * turn * (0.8 - 0.68 * s.bounce), fall: pull * s.weight, wind: pull * s.wind * 0.7 }
    }
}
pub(crate) fn validate(r: &Runtime, rig: &RigMap) -> Result<()> {
    let mut seen = HashSet::new();
    for s in &r.sway {
        let ok = |v: f32, least: f32| v.is_finite() && (least..=1.).contains(&v);
        if !rig.by_id.contains_key(&s.bone) || !seen.insert(&s.bone) || !ok(s.soft, 0.) || !ok(s.bounce, 0.) || !ok(s.weight, 0.) || !ok(s.wind, -1.) { return Err("Invalid sway.".into()); }
    }
    Ok(())
}
/// The spring of every bone: its own, or that of the nearest bone above that has one.
pub fn springs(r: &Runtime, rig: &RigMap) -> Vec<Option<Spring>> {
    let mut all: Vec<Option<Spring>> = vec![None; r.bones.len()];
    for s in &r.sway { if let Some(&i) = rig.by_id.get(&s.bone) { all[i] = Some(s.into()); } }
    // Parents come before their children.
    for i in 0..all.len() { if all[i].is_none() { all[i] = rig.parent[i].and_then(|p| all[p]); } }
    all
}
/// The strength of the breeze at a time: it comes and goes, `rate` times a second.
pub fn gust(time: f32, rate: f32) -> f32 { let a = TAU * rate * time; 0.55 + 0.3 * a.sin() + 0.15 * (2. * a + 1.3).sin() }
/// Slow enough for a breeze, and a whole number of times in a clip so that a loop has no seam.
pub fn gusts(duration: f32) -> f32 { (duration * 0.5).round().max(1.) / duration.max(0.01) }

pub const STEP: f32 = 1. / 60.;
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Tip { at: Vec2, speed: Vec2 }
/// The swinging of one figure.
#[derive(Clone, Debug, Default)]
pub struct Swing { springs: Vec<Option<Spring>>, tips: Vec<Option<Tip>>, world: Vec<Affine2> }
impl Swing {
    pub fn new(r: &Runtime, rig: &RigMap) -> Self { Self { springs: springs(r, rig), tips: vec![None; r.bones.len()], world: vec![] } }
    pub fn same_bones(&self, r: &Runtime) -> bool { self.tips.len() == r.bones.len() }
    /// Takes over changed settings and goes on swinging.
    pub fn tune(&mut self, r: &Runtime, rig: &RigMap) { self.springs = springs(r, rig); for (t, s) in self.tips.iter_mut().zip(&self.springs) { if s.is_none() { *t = None; } } }
    /// Lets `dt` seconds pass and moves the bones of `pose` to where they swing. Without time it only moves them.
    pub fn go(&mut self, r: &Runtime, rig: &RigMap, pose: &mut Pose, dt: f32, wind: f32) {
        let n = (dt / STEP).ceil().clamp(1., 8.);
        for _ in 0..n as usize { self.step(r, rig, pose, if dt > 0. { (dt / n).min(STEP) } else { 0. }, wind); }
        pose.world.clone_from(&self.world);
    }
    /// A push across each bone, to see how it swings.
    pub fn push(&mut self, strength: f32) {
        for (i, t) in self.tips.iter_mut().enumerate() { if let (Some(t), Some(s), Some(w)) = (t, self.springs[i], self.world.get(i)) { t.speed += (t.at - w.translation).perp() * s.pull.sqrt() * strength; } }
    }
    fn step(&mut self, r: &Runtime, rig: &RigMap, pose: &Pose, dt: f32, wind: f32) {
        self.world.clone_from(&pose.world);
        let mut moved = vec![false; self.world.len()];
        for i in 0..self.world.len() {
            if let Some(p) = rig.parent[i].filter(|p| moved[*p]) { self.world[i] = self.world[p] * (pose.world[p].inverse() * pose.world[i]); moved[i] = true; }
            let Some(s) = self.springs[i] else { continue };
            let m = self.world[i];
            let (joint, goal) = (m.translation, m.transform_point2(Vec2::new(r.bones[i].length, 0.)));
            let long = joint.distance(goal);
            if !long.is_finite() || long < 0.5 { self.tips[i] = None; continue; }
            let tip = self.tips[i].get_or_insert(Tip { at: goal, speed: Vec2::ZERO });
            if dt > 0. {
                let force = (goal - tip.at) * s.pull + Vec2::new(s.wind * wind, s.fall) * long;
                // The drag is solved for the end of the step, which never blows up.
                tip.speed = (tip.speed + force * dt) / (1. + s.drag * dt);
                tip.at += tip.speed * dt;
            }
            let way = (tip.at - joint).normalize_or(goal - joint).normalize_or(Vec2::X);
            tip.at = joint + way * long;
            // What goes along the bone is taken up by it.
            tip.speed -= way * tip.speed.dot(way);
            let turn = (goal - joint).angle_to(way * long);
            if !turn.is_finite() { self.tips[i] = None; continue; }
            self.world[i] = Affine2::from_translation(joint) * Affine2::from_angle(turn) * Affine2::from_translation(-joint) * m;
            moved[i] = true;
        }
    }
}

/// The frames of a clip, one after the other, with everything that sways already swinging at the first one.
/// A loop is run a few times before, so that its last frame leads back into its first.
pub struct Frames<'a> { r: &'a Runtime, rig: &'a RigMap, swing: Option<Swing>, rate: f32, time: f32 }
impl<'a> Frames<'a> {
    pub fn new(r: &'a Runtime, rig: &'a RigMap, duration: f32, fps: u32, looping: bool, mut at: impl FnMut(f32, &mut Pose)) -> Self {
        let mut me = Self { r, rig, swing: (!r.sway.is_empty()).then(|| Swing::new(r, rig)), rate: gusts(duration), time: 0. };
        if let Some(s) = &mut me.swing {
            let mut pose = Pose::default();
            // At least four seconds, in whole rounds.
            let rounds = if looping { (4. / duration).ceil().max(1.) } else { 1. };
            let long = if looping { duration } else { 4. };
            // In the steps that the frames will take as well.
            let fine = 1. / fps as f32 / (1. / fps as f32 / STEP - 1e-3).ceil().max(1.);
            let n = (long / fine).round().max(1.) as usize;
            let dt = long / n as f32;
            for k in 0..rounds as usize * n {
                let t = if looping { (k % n) as f32 * dt } else { 0. };
                at(t, &mut pose);
                s.go(r, rig, &mut pose, if k == 0 { 0. } else { dt }, gust(t, me.rate));
            }
            me.time = -dt;
        }
        me
    }
    /// The pose at `t`, which never goes back.
    pub fn pose(&mut self, t: f32, pose: &mut Pose, mut at: impl FnMut(f32, &mut Pose)) {
        if let Some(s) = &mut self.swing {
            let n = ((t - self.time) / STEP - 1e-3).ceil().max(1.) as usize;
            let (from, dt) = (self.time, (t - self.time) / n as f32);
            for k in 1..=n { let now = from + dt * k as f32; at(now.max(0.), pose); s.go(self.r, self.rig, pose, dt, gust(now, self.rate)); }
            self.time = t;
        } else { at(t, pose); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::document::Project;
    fn tail() -> (Project, Id) {
        let mut p = Project::empty("Cat", Canvas { width: 200, height: 200 });
        let root = p.scene.bones[0].id.clone();
        let body = p.add_bone("Body".into(), Some(root), Vec2::new(100., 100.), Vec2::new(100., 60.)).unwrap();
        let mut up = body.clone();
        let mut first = String::new();
        for i in 0..3 { up = p.add_bone(format!("Tail {i}"), Some(up), Vec2::new(100. + 20. * i as f32, 100.), Vec2::new(120. + 20. * i as f32, 100.)).unwrap(); if i == 0 { first = up.clone(); } }
        let a = p.add_animation("Turn", 1.).unwrap();
        let rest = p.scene.bone(&body).unwrap().rest.rotation;
        let a = p.scene.animation_mut(&a).unwrap();
        for (t, v) in [(0., 0.), (0.5, 0.6), (1., 0.)] { a.set_key(&body, Property::Rotation, t, rest + v).unwrap(); }
        (p, first)
    }
    fn end(r: &Runtime, rig: &RigMap, pose: &Pose) -> Vec2 { let i = r.bones.len() - 1; let _ = rig; pose.world[i].transform_point2(Vec2::new(r.bones[i].length, 0.)) }
    #[test] fn it_hangs_back_and_comes_to_rest() {
        let (mut p, first) = tail();
        p.scene.sway.push(Sway::tail(&first));
        let rig = p.validate().unwrap();
        assert_eq!(springs(&p.scene, &rig).iter().filter(|s| s.is_some()).count(), 3);
        let a = &p.scene.animations[0];
        let mut s = Swing::new(&p.scene, &rig);
        let mut pose = Pose::default();
        let mut most = 0f32;
        for k in 0..30 { rig.evaluate_into(&p.scene, Some(a), k as f32 / 60., false, &mut pose); let want = end(&p.scene, &rig, &pose); s.go(&p.scene, &rig, &mut pose, STEP, 0.); most = most.max(want.distance(end(&p.scene, &rig, &pose))); }
        assert!(most > 4., "{most}");
        // Bones keep their length and stay together.
        for i in 3..5 { let m = pose.world[i - 1].transform_point2(Vec2::new(20., 0.)); assert!(m.distance(pose.world[i].translation) < 0.01); }
        for _ in 0..600 { rig.evaluate_into(&p.scene, Some(a), 0.5, false, &mut pose); s.go(&p.scene, &rig, &mut pose, STEP, 0.); }
        let mut still = Pose::default(); rig.evaluate_into(&p.scene, Some(a), 0.5, false, &mut still);
        assert!(end(&p.scene, &rig, &still).distance(end(&p.scene, &rig, &pose)) < 0.05);
    }
    #[test] fn weight_hangs_and_wind_blows_alike_at_any_size() {
        let (mut p, first) = tail();
        p.scene.sway.push(Sway { bone: first, soft: 0.5, bounce: 0.3, weight: 0.5, wind: 0. });
        let rig = p.validate().unwrap();
        let settle = |r: &Runtime| { let rig = r.validate().unwrap(); let mut s = Swing::new(r, &rig); let mut pose = Pose::default(); for _ in 0..600 { rig.evaluate_into(r, None, 0., false, &mut pose); s.go(r, &rig, &mut pose, STEP, 1.); } end(r, &rig, &pose) };
        let low = settle(&p.scene); let free = end(&p.scene, &rig, &rig.evaluate(&p.scene, None, 0., false));
        assert!(low.y > free.y + 10., "{low} {free}");
        let mut big = p.scene.clone(); for b in &mut big.bones { b.rest.x *= 4.; b.rest.y *= 4.; b.length *= 4.; }
        assert!(settle(&big).distance(low * 4.) < 0.5);
        p.scene.sway[0].wind = -0.8;
        assert!(settle(&p.scene).x < low.x - 5.);
    }
    #[test] fn a_loop_has_no_seam() {
        let (mut p, first) = tail();
        p.scene.sway.push(Sway { wind: 0.4, ..Sway::tail(&first) });
        let rig = p.validate().unwrap(); let r = &p.scene; let a = &r.animations[0];
        let mut at = |t: f32, pose: &mut Pose| rig.evaluate_into(r, Some(a), t, true, pose);
        let mut f = Frames::new(r, &rig, 1., 24, true, &mut at);
        let mut pose = Pose::default(); let mut all = vec![];
        for k in 0..=24 { f.pose(k as f32 / 24., &mut pose, &mut at); all.push(end(r, &rig, &pose)); }
        assert!(all[0].distance(all[24]) < 0.05, "{} {}", all[0], all[24]);
        assert!(all.iter().any(|p| p.distance(all[0]) > 5.));
    }
    #[test] fn a_still_bone_without_sway_is_left_alone() {
        let (p, _) = tail(); let rig = p.validate().unwrap(); let mut pose = rig.evaluate(&p.scene, None, 0., false); let was = pose.world.clone();
        Swing::new(&p.scene, &rig).go(&p.scene, &rig, &mut pose, STEP, 1.);
        assert_eq!(was, pose.world);
    }
}
