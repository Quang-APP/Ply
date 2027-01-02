//! The course with Pip: what each step asks is looked up in the learner's own file, a shadow on the canvas shows the
//! pose to reach, and small figures in the panel show the point of the lesson.
use super::super::{editor::{Editor, Mode, Selection, Tree}, icons, theme::*};
use super::cast::{self, bone, book, picture, slot, soles, Book, Cast, GROUND};
use super::pip_plan::{chapter, part, Ask, Bend, Lesson, Show, LESSONS, SCRIPT};
use super::{Focus, Locate, Text};
use egui::{pos2, vec2, Color32, Rect, Sense, Ui};
use glam::Vec2;
use ply::{clips::{Flip, Keys}, constraints::PathFollower, document::Project, mixing::*, model::*, sway::{Sway, Swing}};
use std::{collections::HashMap, sync::{Arc, OnceLock}};

pub fn index(id: &str) -> Option<usize> { LESSONS.iter().position(|l| l.id == id) }

/// The lesson that works on whatever drawing is open, and has no file of its own.
pub fn own_file(lesson: usize) -> bool { LESSONS[lesson].id == "own-smock" }
/// The file a lesson starts from: everything of the lessons before it, nothing of its own.
pub fn start(lesson: usize) -> Result<Project> {
    let l = LESSONS[lesson];
    let mut p = book(l.cast).project.clone();
    if l.cast != Cast::Pip || chapter(lesson).0 > 0 { bare(&mut p, l)?; p.synchronize_version(); p.validate()?; return Ok(p); }
    p.name = "Pip".into();
    if lesson == 0 { return Ok(p); }
    let id = |p: &Project, n: &str| p.scene.bones.iter().find(|b| b.name == n).map(|b| b.id.clone());
    let keep = |clip: &str| LESSONS[..lesson].iter().skip(1).flat_map(|l| l.steps).any(|s| matches!(s.ask, Ask::Clip(c, ..) if c == clip));
    p.scene.animations.retain(|a| keep(&a.name));
    if lesson <= 3 { p.scene.sway.clear(); }
    if lesson == 5 {
        // The walk as the first half left it: two steps, nothing between them.
        let a = p.scene.animations.iter_mut().find(|a| a.name == "Walk").ok_or("No walk")?;
        bend(Cast::Pip, a, Bend::Skate);
    }
    if lesson == 1 {
        let root = p.scene.bones[0].id.clone();
        for n in ["Lower arm near", "Upper arm near"] {
            let b = id(&p, n).ok_or("No arm")?;
            let slot = p.scene.slots.iter().find(|s| s.bone == b).ok_or("No arm")?.id.clone();
            p.rebind_slot(&slot, &root)?;
            p.scene.bones.retain(|x| x.id != b);
        }
    }
    p.validate()?;
    Ok(p)
}
/// Takes out of a finished figure what its lesson asks for.
fn bare(p: &mut Project, l: &Lesson) -> Result<()> {
    let id = |p: &Project, n: &str| bone(&p.scene, n).map(|b| b.id.clone()).ok_or_else(|| format!("No bone {n}"));
    let clip = |p: &mut Project, n: &str, f: &mut dyn FnMut(&mut Animation)| { for a in p.scene.animations.iter_mut().filter(|a| a.name == n) { f(a) } };
    let only = |p: &mut Project, names: &[&str]| p.scene.animations.retain(|a| names.contains(&a.name.as_str()));
    match l.id {
        "mood-blink" => { only(p, &["Idle"]); clip(p, "Idle", &mut |a| a.attachment_tracks.clear()); }
        "mood-magic" => {
            only(p, &["Magic"]);
            let light = id(p, "Light")?;
            clip(p, "Magic", &mut |a| { a.attachment_tracks.clear(); a.color_tracks.clear(); a.tracks.retain(|t| t.bone != light); });
        }
        "mood-hurt" => only(p, &["Idle"]),
        "mood-sad" => only(p, &["Walk"]),
        "slime-hop" => p.scene.animations.clear(),
        "slime-net" => p.scene.sway.clear(),
        "slime-face" => only(p, &["Hop", "Wobble"]),
        "slime-spikes" => { only(p, &["Hop", "Wobble", "Spikes"]); clip(p, "Spikes", &mut |a| a.deform_tracks.clear()); }
        "trick-clothes" => {
            let gone: Vec<Id> = ["Hat", "Hat tip", "Body"].iter().filter_map(|n| slot(&p.scene, n)).map(|s| s.id.clone()).collect();
            for s in &mut p.scene.skins { s.slots.retain(|k, _| !gone.contains(k)); }
            only(p, &["Idle", "Run"]);
        }
        "trick-fireflies" => {
            only(p, &["Idle"]);
            let ring = id(p, "Ring")?;
            clip(p, "Idle", &mut |a| a.tracks.retain(|t| t.bone != ring));
            for c in &mut p.scene.path_constraints { c.followers.truncate(1); c.driver = None; }
        }
        "trick-dragon" => {
            let (b, c) = (id(p, "Pull 2")?, id(p, "Pull 3")?);
            clip(p, "Fly", &mut |a| { a.tracks.retain(|t| t.bone != b && t.bone != c); for k in a.tracks.iter_mut().flat_map(|t| &mut t.keys) { *k = Key::new(k.time, k.value); } });
        }
        "trick-portal" => {
            only(p, &["Arrive"]);
            let hips = id(p, "Hips")?;
            clip(p, "Arrive", &mut |a| a.tracks.retain(|t| t.bone != hips || t.property != Property::X));
        }
        "mix-fade" => { p.scene.mixes.clear(); only(p, &["Idle", "Run", "Jump"]); }
        "mix-mask" => { p.scene.mixes.retain(|m| m.name == "Run and hit"); for m in &mut p.scene.mixes { m.layers.truncate(1); } only(p, &["Run", "Attack"]); }
        "mix-aim" => {
            p.scene.mixes.retain(|m| m.name == "Aim");
            for m in &mut p.scene.mixes { if let MixSource::Directional { points, .. } = &mut m.layers[1].source { points.retain(|p| p.y != 0.); } }
            only(p, &["Run", "Aim up", "Aim ahead", "Aim down"]);
        }
        "own-kitten" => {
            p.scene.animations.clear();
            p.scene.sway.clear();
            p.scene.bones.truncate(1);
            let root = p.scene.bones[0].id.clone();
            let t = loose_kitten(p)?;
            for a in &mut p.scene.attachments { a.mesh = None; a.transform = t; }
            for s in &mut p.scene.slots { s.bone = root.clone(); }
        }
        "own-walk" => p.scene.animations.clear(),
        _ => {}
    }
    // The light belongs to one lesson only.
    if matches!(l.id, "mood-blink" | "mood-hurt" | "mood-sad") { let (b, s) = (id(p, "Light")?, slot(&p.scene, "Light").ok_or("No light")?.id.clone()); p.delete_slot(&s)?; p.scene.bones.retain(|x| x.id != b); }
    // Only what is still there can be mixed.
    let have: Vec<Id> = p.scene.animations.iter().map(|a| a.id.clone()).collect();
    p.scene.mixes.retain(|m| m.layers.iter().all(|l| match &l.source { MixSource::Clip { animation } => have.contains(animation), MixSource::Directional { points, .. } => points.iter().all(|p| have.contains(&p.animation)) }));
    Ok(())
}
/// Where the picture of the kitten lies, seen from the root.
fn loose_kitten(p: &Project) -> Result<Transform> { let root = p.scene.bones[0].rest.affine(); Transform::from_affine(root.inverse() * Transform::at(4., 4., 0.).affine()) }

fn bend(c: Cast, a: &mut Animation, how: Bend) {
    let drop = |a: &mut Animation, times: &[f32]| for t in &mut a.tracks { t.keys.retain(|k| !times.iter().any(|x| (k.time - x).abs() < 0.01)); };
    let scene = &book(c).project.scene;
    let name = |id: &str| scene.bone(id).map_or("", |b| b.name.as_str()).to_owned();
    match how {
        Bend::No | Bend::Stiff => {}
        Bend::Bellows => for t in &mut a.tracks { let v = t.keys[0].value; for k in &mut t.keys { k.value = v + (k.value - v) * 6.; } },
        Bend::Skate => drop(a, &[0.2, 0.6]),
        Bend::Wooden => {
            // The arms half a round late swing with the leg of their own side.
            let long = a.duration;
            for t in a.tracks.iter_mut().filter(|t| name(&t.bone).contains("arm") || name(&t.bone) == "Staff") {
                let old = t.clone();
                for k in &mut t.keys { k.value = old.sample((k.time + long / 2.) % long).unwrap_or(k.value); }
            }
        }
        Bend::Grounded => for t in &mut a.tracks {
            let n = name(&t.bone);
            let rest = scene.bone(&t.bone).map_or(0., |b| b.rest.get(t.property));
            for k in &mut t.keys { if t.property == Property::Y { k.value = rest + 14.; } else if n == "Chest" { k.value = rest; } else { k.value = rest + (k.value - rest) * 0.62; } }
        },
        Bend::Stare => a.attachment_tracks.clear(),
        Bend::NoLight => { a.color_tracks.clear(); a.attachment_tracks.clear(); }
        Bend::Lazy => for k in a.tracks.iter_mut().flat_map(|t| &mut t.keys) { if (k.time - 0.1).abs() < 0.01 { k.time = 0.32; } },
        Bend::Stone => a.tracks.retain(|t| !matches!(t.property, Property::ScaleX | Property::ScaleY)),
        Bend::Bones => a.deform_tracks.clear(),
        Bend::NoCrouch => drop(a, &[0.2]),
        Bend::NoWind => {
            drop(a, &[0.2, 0.3, 0.5]);
            for t in &mut a.tracks { for k in &mut t.keys { if (k.time - 0.4).abs() < 0.01 { k.interpolation = Interpolation::Linear; } } }
        }
    }
}
/// How fast the foot on the ground goes back, in units a second: how fast he has to go forward.
pub fn pace(clip: &str) -> f32 {
    let b = book(Cast::Pip);
    let Some(a) = b.project.scene.animations.iter().find(|a| a.name == clip) else { return 0. };
    // Heel and toe of each foot. The one that is lowest is the one that stands.
    let soles = soles(&b.project.scene, &b.rig);
    let at = |t: f32| { let p = b.rig.evaluate(&b.project.scene, Some(a), t, false); soles.iter().map(|&(i, v)| p.world[i].transform_point2(v)).collect::<Vec<_>>() };
    let (mut sum, mut n, step) = (0., 0., a.duration / 120.);
    for i in 0..120 {
        let (p, q) = (at(i as f32 * step), at((i + 1) as f32 * step));
        let k = (0..p.len()).max_by(|&x, &y| p[x].y.total_cmp(&p[y].y)).unwrap();
        if p[k].y > GROUND - 8. { sum += (p[k].x - q[k].x) / step; n += 1.; }
    }
    if n > 0. { sum / n } else { 0. }
}
pub fn script() -> String {
    SCRIPT.replace("WALK := 0.0", &format!("WALK := {:.1}", (pace("Walk") / 5.).round() * 5.)).replace("RUN := 0.0", &format!("RUN := {:.1}", (pace("Run") / 5.).round() * 5.))
}

/// What is known about the learner's file while a step is checked.
struct Seen<'a> { r: &'a Runtime, rig: &'a RigMap }
impl Seen<'_> {
    fn clip(&self, name: &str) -> Option<&Animation> { self.r.animations.iter().find(|a| a.name == name) }
    fn pose(&self, clip: &str, t: f32) -> Option<Pose> { Some(self.rig.evaluate(self.r, Some(self.clip(clip)?), t, false)) }
    fn at(&self, name: &str) -> Option<usize> { self.rig.by_id.get(&bone(self.r, name)?.id).copied() }
    /// Away from rest, in degrees.
    fn turn(&self, p: &Pose, name: &str) -> Option<f32> { let i = self.at(name)?; Some(short(p.local[i].rotation - self.r.bones[i].rest.rotation).to_degrees()) }
    fn place(&self, p: &Pose, name: &str) -> Option<Vec2> { Some(p.world[self.at(name)?].translation) }
    fn rest(&self, name: &str) -> Option<Vec2> { Some(self.rig.bind_world[self.at(name)?].translation) }
    fn keyed(&self, clip: &str, t: f32, name: &str, what: &[Property]) -> bool {
        self.clip(clip).zip(bone(self.r, name)).is_some_and(|(a, b)| a.tracks.iter().any(|k| k.bone == b.id && what.contains(&k.property) && k.keys.iter().any(|k| (k.time - t).abs() < 0.021)))
    }
    fn name(&self, bone: &str) -> &str { self.r.bone(bone).map_or("", |b| b.name.as_str()) }
    fn clip_name(&self, id: &str) -> &str { self.r.animation(id).map_or("", |a| a.name.as_str()) }
    /// The mix of the lesson: the newest one.
    fn mix(&self) -> Option<&MixPreset> { self.r.mixes.last() }
}
fn short(a: f32) -> f32 { (a + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI }
fn facing(p: &Pose, i: usize) -> Vec2 { p.world[i].matrix2.x_axis.normalize_or_zero() }

pub enum Check { Done, Not, Hint(String), /// With the bone it is about.
    At(String, String) }
fn say(en: impl Into<String>, vi: impl Into<String>) -> String { if super::super::i18n::vi() { vi.into() } else { en.into() } }
fn whereto(d: Vec2) -> String {
    let (x, y) = (d.x.abs() > d.y.abs() * 0.45, d.y.abs() > d.x.abs() * 0.45);
    let h = if d.x > 0. { Text("to the right", "sang phải") } else { Text("to the left", "sang trái") };
    let v = if d.y > 0. { Text("down", "xuống") } else { Text("up", "lên") };
    match (x, y) { (true, true) => say(format!("{} and {}", v.0, h.0), format!("{} và {}", v.1, h.1)), (true, _) => h.s().into(), _ => v.s().into() }
}
/// How far a limb may be from the shadow, in degrees.
fn leeway(name: &str) -> f32 { match name { "Chest" | "Head" => 7., "Staff" => 18., n if n.starts_with("Foot") => 18., _ => 13. } }

fn check(s: &Seen, ask: Ask, b: &Book) -> Check {
    let mine = Seen { r: &b.project.scene, rig: &b.rig };
    let no_clip = |c: &str| Check::Hint(say(format!("This file has no clip named {c} yet."), format!("File này chưa có clip tên {c}.")));
    match ask {
        Ask::Bone(n) => {
            let want = bone(mine.r, n).unwrap();
            let i = mine.at(n).unwrap();
            let (a, z) = (b.rig.bind_world[i].translation, b.rig.bind_world[i].transform_point2(Vec2::new(want.length, 0.)));
            let up = want.parent.as_ref().and_then(|p| mine.r.bone(p)).map_or("", |p| p.name.as_str());
            let near = |x: &Bone| s.rig.by_id.get(&x.id).is_some_and(|&i| s.rig.bind_world[i].translation.distance(a) < 20. && s.rig.bind_world[i].transform_point2(Vec2::new(x.length, 0.)).distance(z) < 24.);
            let Some(x) = s.r.bones.iter().find(|x| near(x)) else {
                return match bone(s.r, n) { Some(x) => Check::At(say("It is not on the two circles yet. Drag its ends there, or press Ctrl+Z and draw it again.", "Xương chưa nằm trên hai vòng tròn. Kéo hai đầu của nó vào đó, hoặc nhấn Ctrl+Z rồi vẽ lại."), x.name.clone()), None => Check::Not };
            };
            if x.parent.as_ref().and_then(|p| s.r.bone(p)).is_none_or(|p| p.name != up) { return Check::At(say(format!("Good place, but it hangs on the wrong bone. On the right, next to the chain, choose {up}."), format!("Đúng chỗ rồi, nhưng nó treo nhầm xương. Bên phải, cạnh biểu tượng móc xích, chọn {up}.")), x.name.clone()); }
            if x.name != n { return Check::At(say(format!("That is the place. Now its name: type {n} in the field at the top right."), format!("Đúng chỗ rồi. Giờ đặt tên: gõ {n} vào ô trên cùng bên phải.")), x.name.clone()); }
            Check::Done
        }
        Ask::Tie(n) => match (s.r.slots.iter().find(|x| x.name == n), bone(s.r, n)) {
            (Some(slot), Some(b)) if slot.bone == b.id => Check::Done,
            (Some(_), Some(_)) => Check::Not,
            (_, None) => Check::Hint(say(format!("The bone {n} is missing."), format!("Thiếu xương {n}."))),
            _ => Check::Hint(say(format!("The picture {n} is missing. Ctrl+Z brings it back."), format!("Thiếu hình {n}. Ctrl+Z để lấy lại."))),
        },
        Ask::Clip(n, long, looping) => match s.clip(n) {
            None => Check::Not,
            Some(a) if (a.duration - long).abs() > 0.011 => Check::Hint(say(format!("It is {:.2} s long. Next to the list of clips, set it to {long:.2} s.", a.duration), format!("Clip đang dài {:.2} giây. Cạnh danh sách clip, chỉnh thành {long:.2} giây.", a.duration))),
            Some(a) if a.looping != looping => Check::Hint(if looping { say("Turn Loop on, next to the length.", "Bật Lặp, ở cạnh độ dài.") } else { say("Turn Loop off, next to the length: this happens once.", "Tắt Lặp, ở cạnh độ dài: việc này chỉ xảy ra một lần.") }),
            _ => Check::Done,
        },
        Ask::Breath => {
            let Some(p) = s.pose("Idle", 1.) else { return no_clip("Idle") };
            let (Some(now), Some(rest)) = (s.place(&p, "Chest"), s.rest("Chest")) else { return Check::Not };
            let up = rest.y - now.y;
            if up < -1. { Check::At(say("The chest went down. Breathing in lifts it.", "Ngực đang đi xuống. Hít vào thì ngực phải nâng lên."), "Chest".into()) }
            else if up > 20. { Check::At(say("That is a gasp. Bring it down to about half.", "Vậy là thở hắt rồi. Hạ xuống còn khoảng một nửa."), "Chest".into()) }
            else if (now.x - rest.x).abs() > 14. { Check::At(say("It slipped to the side. Straight up is enough.", "Ngực lệch sang bên rồi. Chỉ cần kéo thẳng lên."), "Chest".into()) }
            else if up < 2. { Check::Not } else { Check::Done }
        }
        Ask::Turn(c, t, names, lo, hi) => {
            let Some(p) = s.pose(c, t) else { return no_clip(c) };
            for n in names {
                let d = s.turn(&p, n).unwrap_or(0.).abs();
                let w = part(n);
                if d > hi { return Check::At(say(format!("Too far with {}: {d:.0} degrees. About {:.0} is plenty.", w.0, (lo + hi) / 3.), format!("{} hơi quá tay: {d:.0} độ. Khoảng {:.0} độ là đủ.", upper(w.1), (lo + hi) / 3.)), n.to_string()); }
                if d < lo { return if names.iter().any(|m| s.turn(&p, m).is_some_and(|d| d.abs() >= lo)) { Check::At(say(format!("Good. Now {}.", w.0), format!("Tốt. Giờ tới {}.", w.1)), n.to_string()) } else { Check::Not }; }
            }
            Check::Done
        }
        Ask::Hips(c, t) | Ask::Place(c, t, _) => {
            let n = if let Ask::Place(.., n) = ask { n } else { "Hips" };
            let (Some(p), Some(q)) = (s.pose(c, t), mine.pose(c, t)) else { return no_clip(c) };
            let (Some(now), Some(rest), Some(want), Some(base)) = (s.place(&p, n), s.rest(n), mine.place(&q, n), mine.rest(n)) else { return Check::Not };
            let (d, goal) = (now - rest, want - base);
            let keyed = s.keyed(c, t, n, &[Property::X, Property::Y]);
            let off = goal - d;
            let (x, y) = if n == "Hips" { (18., 6.) } else { (18., 18.) };
            if off.y.abs() <= y && off.x.abs() < x && (keyed || t < 0.01) { return Check::Done; }
            if !keyed || d.length() < 1. && goal.length() > 30. { return Check::Not; }
            let w = part(n);
            Check::At(say(format!("Still {:.0} pixels off. Move {} {}.", off.length(), w.0, whereto(off)), format!("Còn lệch {:.0} pixel. Kéo {} {}.", off.length(), w.1, whereto(off))), n.into())
        }
        Ask::Pose(c, t, names) => {
            let (Some(p), Some(q)) = (s.pose(c, t), mine.pose(c, t)) else { return no_clip(c) };
            let mut fit = 0;
            let mut first = None;
            for n in names {
                let (Some(i), Some(j)) = (s.at(n), mine.at(n)) else { return Check::Hint(say(format!("The bone {n} is missing."), format!("Thiếu xương {n}."))) };
                let (now, want) = (facing(&p, i), facing(&q, j));
                let off = now.perp_dot(want).atan2(now.dot(want)).to_degrees();
                if off.abs() <= leeway(n) { fit += 1; } else if first.is_none() { first = Some((*n, want - now)); }
            }
            let Some((n, d)) = first else { return Check::Done };
            let w = part(n);
            Check::At(say(format!("{fit} of {} fit. Next {}: pull its end {}.", names.len(), w.0, whereto(d)), format!("Khớp {fit}/{} phần. Tiếp theo là {}: kéo đầu dưới của nó {}.", names.len(), w.1, whereto(d)).replace("đầu dưới của nó", if matches!(n, "Chest" | "Head" | "Staff") { "đầu trên của nó" } else { "đầu dưới của nó" })), n.into())
        }
        Ask::Paste(c, from, t, swap) => {
            let (Some(p), Some(q), Some(a)) = (s.pose(c, from), s.pose(c, t), s.clip(c)) else { return no_clip(c) };
            let keys = a.tracks.iter().filter(|k| k.keys.iter().any(|k| (k.time - t).abs() < 0.021)).count();
            if keys * 3 < a.tracks.len() * 2 || keys == 0 { return Check::Not; }
            let other = |n: &str| if !swap { n.to_owned() } else if let Some(x) = n.strip_suffix(" near") { format!("{x} far") } else if let Some(x) = n.strip_suffix(" far") { format!("{x} near") } else if let Some(x) = n.strip_suffix(" L") { format!("{x} R") } else if let Some(x) = n.strip_suffix(" R") { format!("{x} L") } else { n.to_owned() };
            for b in &s.r.bones {
                let (Some(x), Some(y)) = (s.turn(&p, &b.name), s.turn(&q, &other(&b.name))) else { continue };
                // The staff hangs on one hand only, so after a swap it is set upright by hand or not at all.
                if swap && b.name == "Staff" { continue; }
                let moved = !swap && s.at(&b.name).is_some_and(|i| { let (a, b) = (p.local[i], q.local[i]); Vec2::new(a.x - b.x, a.y - b.y).length() > 14. || Vec2::new(a.scale_x - b.scale_x, a.scale_y - b.scale_y).length() > 0.06 });
                if (x - y).abs() > 6. || moved {
                    let plain = swap && s.turn(&q, &b.name).is_some_and(|y| (x - y).abs() < 3.);
                    return Check::Hint(if plain { say("These are the same legs as before. Press Ctrl+Z, then paste with Shift held as well: Ctrl+Shift+V.", "Hai chân vẫn y như cũ. Nhấn Ctrl+Z, rồi dán kèm phím Shift: Ctrl+Shift+V.") } else { say(format!("This is not the pose from {from:.2} s. Copy it there again and paste it here."), format!("Đây không phải dáng ở giây {from:.2}. Về đó chép lại rồi dán vào đây.")) });
                }
            }
            Check::Done
        }
        Ask::Speed(c, at, v) => {
            let Some(a) = s.clip(c) else { return no_clip(c) };
            let keys: Vec<&Key> = a.tracks.iter().flat_map(|t| t.keys.iter().take(t.keys.len().saturating_sub(1))).filter(|k| at.is_none_or(|t| (k.time - t).abs() < 0.021)).collect();
            let n = keys.iter().filter(|k| v.is(k)).count();
            if n > 0 && n * 10 >= keys.len() * 9 { Check::Done } else if n > 0 { Check::Hint(say(format!("{n} of {} keys have it. Choose all of them first.", keys.len()), format!("Mới có {n}/{} key. Hãy chọn hết key trước.", keys.len()))) } else { Check::Not }
        }
        Ask::Late(c, n, t) => {
            let Some(a) = s.clip(c) else { return no_clip(c) };
            let Some(k) = bone(s.r, n).and_then(|b| a.track(&b.id, Property::Rotation)) else { return Check::Not };
            if k.keys.iter().any(|k| k.time > t + 0.06 && k.time < t + 0.5) { Check::Done } else { Check::Not }
        }
        Ask::Sway(n) => if bone(s.r, n).is_some_and(|b| s.r.sway.iter().any(|x| x.bone == b.id)) { Check::Done } else { Check::Not },
        Ask::Event(c, n, t) => {
            let Some(a) = s.clip(c) else { return no_clip(c) };
            match a.events.iter().find(|e| e.name == n) {
                Some(e) if (e.time - t).abs() < 0.06 => Check::Done,
                Some(e) => Check::Hint(say(format!("It sits at {:.2} s. Drag it to {t:.2} s, where the staff hits.", e.time), format!("Nó đang ở giây {:.2}. Kéo tới giây {t:.2}, lúc gậy đánh trúng.", e.time))),
                None if a.events.iter().any(|e| (e.time - t).abs() < 0.06) => Check::Hint(say(format!("There is a flag, but it is not named {n}."), format!("Đã có lá cờ, nhưng nó chưa tên là {n}."))),
                None => Check::Not,
            }
        }
        Ask::Swap(c, sl, t, want) => {
            let (Some(a), Some(sl)) = (s.clip(c), slot(s.r, sl)) else { return no_clip(c) };
            let keys = a.attachment_tracks.iter().find(|x| x.slot == sl.id).map_or(&[][..], |x| &x.keys);
            let pic = |id: &Option<Id>| id.as_ref().and_then(|i| s.r.attachment(i)).map_or("", |a| a.name.as_str()).to_owned();
            match keys.iter().find(|k| (k.time - t).abs() < 0.021) {
                Some(k) if pic(&k.value) == want => Check::Done,
                Some(_) if t < 0.01 => Check::Not,
                Some(k) => Check::Hint(say(format!("Here it says {}. Choose {want}.", pic(&k.value)), format!("Ở đây đang là {}. Hãy chọn {want}.", pic(&k.value)))),
                None => match keys.iter().find(|k| k.time > 0.01 && pic(&k.value) == want && keys.iter().all(|o| (o.time - t).abs() > 0.021)) {
                    Some(k) if (k.time - t).abs() < 0.3 => Check::Hint(say(format!("{want} sits at {:.2} s. Press Ctrl+Z, go to {t:.2} s and choose it there.", k.time), format!("{want} đang nằm ở giây {:.2}. Nhấn Ctrl+Z, tới giây {t:.2} rồi chọn lại.", k.time))),
                    _ => Check::Not,
                },
            }
        }
        Ask::Fade(c, sl, t, lo, hi) => {
            let (Some(a), Some(sl)) = (s.clip(c), slot(s.r, sl)) else { return no_clip(c) };
            match a.color_tracks.iter().find(|x| x.slot == sl.id).and_then(|x| x.keys.iter().find(|k| (k.time - t).abs() < 0.021)) {
                None => Check::Not,
                Some(k) if k.value[3] < lo => if k.value[3] < 0.02 { Check::Not } else { Check::Hint(say(format!("Only {:.0}% there. Pull the bar all the way to the right.", k.value[3] * 100.), format!("Mới hiện {:.0}%. Kéo thanh trượt sang phải hết cỡ.", k.value[3] * 100.))) },
                Some(k) if k.value[3] > hi => if k.value[3] > 0.98 { Check::Not } else { Check::Hint(say(format!("Still {:.0}% there. Pull the bar all the way to the left.", k.value[3] * 100.), format!("Vẫn còn {:.0}%. Kéo thanh trượt sang trái hết cỡ.", k.value[3] * 100.))) },
                _ => Check::Done,
            }
        }
        Ask::Size(c, t, n) => {
            let (Some(p), Some(q)) = (s.pose(c, t), mine.pose(c, t)) else { return no_clip(c) };
            let (Some(i), Some(j)) = (s.at(n), mine.at(n)) else { return Check::Not };
            let (a, w) = (p.local[i], q.local[j]);
            if !s.keyed(c, t, n, &[Property::ScaleX, Property::ScaleY]) { return Check::Not; }
            if (a.scale_x - w.scale_x).abs() > 0.1 { return Check::At(say(format!("Scale X is {:.2}. About {:.2} is right.", a.scale_x, w.scale_x), format!("Tỉ lệ X đang là {:.2}. Khoảng {:.2} là vừa.", a.scale_x, w.scale_x)), n.into()); }
            if (a.scale_y - w.scale_y).abs() > 0.1 { return Check::At(say(format!("Scale Y is {:.2}. About {:.2} is right.", a.scale_y, w.scale_y), format!("Tỉ lệ Y đang là {:.2}. Khoảng {:.2} là vừa.", a.scale_y, w.scale_y)), n.into()); }
            Check::Done
        }
        Ask::Value(c, t, n) => {
            let (Some(p), Some(q)) = (s.pose(c, t), mine.pose(c, t)) else { return no_clip(c) };
            let (Some(i), Some(j)) = (s.at(n), mine.at(n)) else { return Check::Not };
            if !s.keyed(c, t, n, &[Property::X]) { return Check::Not; }
            let (a, w) = (p.local[i].x, q.local[j].x);
            if (a - w).abs() < 0.04 { Check::Done } else { Check::At(say(format!("X is {a:.2}. Type {w:.2}."), format!("X đang là {a:.2}. Gõ {w:.2}.")), n.into()) }
        }
        Ask::Copy(from, new) => {
            let many = s.clip(from).map_or(0, |a| a.tracks.len());
            match s.clip(new) {
                Some(a) if many > 0 && a.tracks.len() * 10 >= many * 7 => Check::Done,
                Some(_) => Check::Hint(say(format!("{new} is empty. Remove it, go to {from} and duplicate that one."), format!("{new} đang trống. Xóa nó, về {from} rồi nhân bản clip đó."))),
                None if s.r.animations.iter().any(|a| a.name != from && a.name.starts_with(from) && a.tracks.len() >= many) => Check::Hint(say(format!("The copy is there. Now type {new} as its name, in the same little window."), format!("Đã có bản sao. Giờ gõ tên {new}, cũng trong cửa sổ nhỏ đó."))),
                None => Check::Not,
            }
        }
        Ask::Long(c, sec) => {
            let Some(a) = s.clip(c) else { return no_clip(c) };
            let last = a.tracks.iter().flat_map(|t| &t.keys).map(|k| k.time).fold(0., f32::max);
            if (a.duration - sec).abs() < 0.06 { if last > a.duration * 0.9 { Check::Done } else { Check::Hint(say("The clip is longer, but the steps are not slower. Press Ctrl+Z and use the button next to the name.", "Clip dài ra nhưng bước chân chưa chậm lại. Nhấn Ctrl+Z rồi dùng nút cạnh tên clip.")) } }
            else if last > a.duration * 0.9 && (a.duration - 0.8).abs() > 0.02 { Check::Hint(say(format!("It is {:.2} s long now. Go on to about {sec:.2} s.", a.duration), format!("Giờ clip dài {:.2} giây. Chỉnh tiếp tới khoảng {sec:.2} giây.", a.duration))) } else { Check::Not }
        }
        Ask::Bow(c) => {
            let Some(a) = s.clip(c) else { return no_clip(c) };
            let lean = |t: f32| -> f32 { s.pose(c, t).map_or(0., |p| ["Chest", "Head"].iter().filter_map(|n| s.turn(&p, n)).sum()) };
            let all: Vec<f32> = (0..9).map(|i| lean(a.duration * i as f32 / 8.)).collect();
            let (lo, hi) = (all.iter().copied().fold(f32::MAX, f32::min), all.iter().copied().fold(f32::MIN, f32::max));
            if hi < 12. { Check::Not }
            else if hi - lo > 8. { Check::Hint(say("He still lifts his head on the way. Delete the other keys of Chest and Head: drag a box around them and press Delete.", "Giữa đường Pip vẫn ngẩng lên. Xóa các key khác của Chest và Head: kéo một khung quanh chúng rồi nhấn Delete.")) }
            else if lo < 15. { Check::At(say(format!("Good direction. Let him hang lower: {lo:.0} of about 25 degrees."), format!("Đúng hướng rồi. Cho gục thêm: mới {lo:.0} trên khoảng 25 độ.")), "Head".into()) }
            else if hi > 60. { Check::At(say("That is a broken neck. Lift him a little.", "Vậy là gãy cổ mất. Nâng lên một chút."), "Head".into()) }
            else { Check::Done }
        }
        Ask::Net(n) => match picture(s.r, n).map(|a| a.mesh.as_ref().map_or(0, |m| m.vertices.len())) { Some(k) if k >= 12 => Check::Done, Some(k) if k > 0 => Check::Hint(say("This net is too coarse to bend. Press Auto-fit mesh.", "Lưới này thưa quá, không cong được. Bấm Khớp lưới tự động.")), _ => Check::Not },
        Ask::Soft(n) => {
            let Some(m) = picture(s.r, n).and_then(|a| a.mesh.as_ref()) else { return Check::Hint(say("It has no net yet. That is the step before.", "Hình chưa có lưới. Đó là bước trước.")) };
            let mut on: Vec<&str> = m.vertices.iter().flat_map(|v| &v.weights).filter(|w| w.weight > 0.3).map(|w| w.bone.as_str()).collect();
            on.sort_unstable();
            on.dedup();
            if on.len() >= 3 { Check::Done } else { Check::Not }
        }
        Ask::Face(n) => {
            let Some(m) = picture(s.r, n).and_then(|a| a.mesh.as_ref()) else { return Check::Not };
            let mid = bone(s.r, "Middle").map_or("", |b| b.id.as_str());
            let of: Vec<f32> = m.vertices.iter().filter(|v| cast::on_face(v, 0.9)).map(|v| v.weights.iter().filter(|w| w.bone == mid).map(|w| w.weight).sum()).collect();
            let held = of.iter().filter(|w| **w > 0.85).count();
            if !of.is_empty() && held * 10 >= of.len() * 9 { Check::Done } else { Check::Hint(say(format!("{held} of {} points of the face hold on to Middle.", of.len()), format!("{held}/{} điểm trên mặt đã bám chắc vào Middle.", of.len()))) }
        }
        Ask::Dent(c, t, out) => {
            let (Some(a), Some(pic)) = (s.clip(c), s.r.attachments.first()) else { return no_clip(c) };
            let Some(k) = a.deform_tracks.iter().find(|x| x.attachment == pic.id).and_then(|x| x.keys.iter().find(|k| (k.time - t).abs() < 0.021)) else { return Check::Not };
            let far = k.value.iter().filter(|v| Vec2::from_array(**v).length() > if out { 40. } else { 2. }).count();
            match (out, far) {
                (true, 3..) | (false, 0) => Check::Done,
                (true, n) => if k.value.iter().all(|v| Vec2::from_array(*v).length() < 2.) { Check::Not } else { Check::Hint(say(format!("{n} of 3 spikes. Pull them far, as long as one of his eyes is wide, twice over."), format!("Được {n}/3 cái gai. Kéo thật xa, chừng hai lần bề ngang con mắt."))) },
                _ => Check::Not,
            }
        }
        Ask::Under(n, up) => match bone(s.r, n) { Some(b) if b.parent.as_ref().is_some_and(|p| s.name(p) == up) => Check::Done, Some(_) => Check::Not, None => Check::Hint(say(format!("The bone {n} is missing."), format!("Thiếu xương {n}."))) },
        Ask::Reach(u, l, f) => {
            let on = |a: &str, b: &str, c: &str| s.name(a) == u && s.name(b) == l && s.name(c) == f;
            if !s.r.constraints.iter().any(|c| on(&c.upper, &c.lower, &c.target)) && !s.r.live_ik.iter().any(|c| on(&c.upper, c.lower.as_deref().unwrap_or(""), &c.target)) {
                return if s.r.constraints.iter().any(|c| s.name(&c.upper) == u) { Check::Hint(say("The three bones are not in the right places. Press Ctrl+Z and choose them again.", "Ba xương chưa đúng chỗ. Nhấn Ctrl+Z rồi chọn lại.")) } else { Check::Not };
            }
            let knee = |x: &Seen| x.place(&x.rig.evaluate(x.r, None, 0., false), l);
            match (knee(s), mine.rest(l)) { (Some(a), Some(b)) if a.distance(b) > 8. => Check::Hint(say("The knee bends the wrong way. Press the other one of Bend − and Bend +.", "Đầu gối gập ngược rồi. Bấm nút còn lại trong hai nút Gập − và Gập +.")), _ => Check::Done }
        }
        Ask::Wear(k, sl, n) => {
            let (Some(k), Some(sl)) = (s.r.skins.iter().find(|x| x.name == k), slot(s.r, sl)) else { return Check::Hint(say(format!("The skin {k} is missing."), format!("Thiếu skin {k}."))) };
            match k.slots.get(&sl.id).and_then(|a| s.r.attachment(a)) { Some(a) if a.name == n => Check::Done, Some(a) => Check::Hint(say(format!("That is {}. Choose {n}.", a.name), format!("Đó là {}. Hãy chọn {n}.", a.name))), None => Check::Not }
        }
        Ask::Follow(n, at) => match s.r.path_constraints.iter().flat_map(|c| &c.followers).find(|f| s.name(&f.bone) == n) {
            Some(f) if (f.position - at).abs() < 0.04 => Check::Done,
            Some(f) => Check::Hint(say(format!("It is on the ring, at {:.2}. Set Path position to {at:.2}.", f.position), format!("Nó đã ở trên vòng, tại {:.2}. Đặt Vị trí trên đường là {at:.2}.", f.position))),
            None => Check::Not,
        },
        Ask::Drive(n) => if s.r.path_constraints.iter().any(|c| c.driver.as_ref().is_some_and(|d| s.name(d) == n)) { Check::Done } else { Check::Not },
        Ask::Window(up, first, last) => {
            let Some(c) = s.r.clipping.last() else { return Check::Not };
            let at = |id: &str| s.r.slots.iter().position(|x| x.id == id);
            let want = |n: &str| slot(s.r, n).and_then(|x| at(&x.id));
            if s.name(&c.bone) != up { return Check::Hint(say(format!("The window hangs on {}. Set Mask bone to {up}.", s.name(&c.bone)), format!("Khung đang treo vào {}. Đổi Xương khung cắt thành {up}.", s.name(&c.bone)))); }
            if at(&c.start_slot) != want(first) { return Check::Hint(say(format!("First slot should be {first}, the one furthest back."), format!("Slot đầu phải là {first}, tấm nằm sau cùng."))); }
            if at(&c.end_slot) != want(last) { return Check::Hint(say(format!("Last slot should be {last}, the one in front of all."), format!("Slot cuối phải là {last}, tấm nằm trước hết."))); }
            Check::Done
        }
        Ask::Frame => {
            let (Some(c), w) = (s.r.clipping.last(), cast::WINDOW) else { return Check::Not };
            let fit = w.iter().filter(|a| c.polygon.iter().any(|b| Vec2::from_array(**a).distance(Vec2::from_array(*b)) < 32.)).count();
            if fit == w.len() { Check::Done } else if fit > 0 { Check::Hint(say(format!("{fit} of {} corners sit.", w.len()), format!("Đã khớp {fit}/{} góc.", w.len()))) } else { Check::Not }
        }
        Ask::NewMix(sec) => match s.mix() { None => Check::Not, Some(m) if (m.duration - sec).abs() > 0.06 => Check::Hint(say(format!("It lasts {:.2} s. Set Duration to {sec:.2} s.", m.duration), format!("Bản phối đang dài {:.2} giây. Đặt Thời lượng là {sec:.2} giây.", m.duration))), _ => Check::Done },
        Ask::Layer(i, n) => {
            let Some(m) = s.mix() else { return Check::Hint(say("Make a new mix first.", "Hãy tạo bản phối trước.")) };
            match m.layers.get(i).map(|l| &l.source) { None => Check::Not, Some(MixSource::Clip { animation }) if s.clip_name(animation) == n => Check::Done, Some(MixSource::Clip { animation }) => Check::Hint(say(format!("Layer {:02} plays {}. Choose {n} there.", i + 1, s.clip_name(animation)), format!("Lớp {:02} đang chạy {}. Chọn {n} ở đó.", i + 1, s.clip_name(animation)))), _ => Check::Hint(say("Set this layer back to Clip.", "Đổi lớp này về Đoạn.")) }
        }
        Ask::When(i, a, z) => {
            let Some((m, l)) = s.mix().and_then(|m| Some((m, m.layers.get(i)?))) else { return Check::Not };
            let end = l.end.unwrap_or(m.duration);
            if l.start < 0.01 && l.end.is_none() { Check::Not }
            else if (l.start - a).abs() > 0.06 { Check::Hint(say(format!("Start is {:.2} s. Set it to {a:.2} s.", l.start), format!("Bắt đầu đang là {:.2} giây. Đặt thành {a:.2} giây.", l.start))) }
            else if (end - z).abs() > 0.06 { Check::Hint(say(format!("Good. End is {end:.2} s. Set it to {z:.2} s."), format!("Tốt. Kết thúc đang là {end:.2} giây. Đặt thành {z:.2} giây."))) }
            else { Check::Done }
        }
        Ask::Soften(i, sec) => {
            let Some(l) = s.mix().and_then(|m| m.layers.get(i)) else { return Check::Not };
            let ok = |v: f32| (v - sec).abs() < 0.09 && v > 0.04;
            if ok(l.fade_in) && ok(l.fade_out) { Check::Done } else if ok(l.fade_in) { Check::Hint(say(format!("Now Fade out, {sec:.2} s as well."), format!("Giờ tới Giảm dần, cũng {sec:.2} giây."))) } else if ok(l.fade_out) { Check::Hint(say(format!("Now Fade in, {sec:.2} s as well."), format!("Giờ tới Tăng dần, cũng {sec:.2} giây."))) } else { Check::Not }
        }
        Ask::Mask(i, n) => {
            let Some(l) = s.mix().and_then(|m| m.layers.get(i)) else { return Check::Not };
            match &l.mask { None => Check::Not, Some(v) if v.len() == 1 && s.name(&v[0]) == n => Check::Done, Some(v) if v.is_empty() => Check::Hint(say(format!("Nothing is ticked now. Tick {n}."), format!("Giờ chưa chọn xương nào. Chọn {n}."))), Some(_) => Check::Hint(say(format!("Only {n} should have a tick. What hangs on it comes along by itself."), format!("Chỉ cần một dấu chọn ở {n}. Những gì treo vào nó sẽ tự đi theo."))) }
        }
        Ask::Steer(i, high) => match s.mix().and_then(|m| m.layers.get(i)).map(|l| &l.source) { Some(MixSource::Directional { y, .. }) if if high { *y > 0.6 } else { *y < -0.6 } => Check::Done, _ => Check::Not },
        Ask::Between(i, n) => match s.mix().and_then(|m| m.layers.get(i)).map(|l| &l.source) {
            Some(MixSource::Directional { points, .. }) if points.len() > 2 => match points.iter().find(|p| s.clip_name(&p.animation) == n) {
                Some(p) if p.x.abs() < 0.15 && p.y.abs() < 0.15 => Check::Done,
                Some(_) => Check::Hint(say("Set its X and Y to 0: that is the middle.", "Đặt X và Y của nó là 0: đó là chính giữa.")),
                None => Check::Hint(say(format!("The new point is there. Choose {n} for it."), format!("Đã có điểm mới. Chọn {n} cho nó."))),
            },
            _ => Check::Not,
        },
        Ask::Look(sl, n) => match slot(s.r, sl).and_then(|x| x.attachment.as_ref()).and_then(|a| s.r.attachment(a)) { Some(a) if a.name == n => Check::Done, _ => Check::Not },
        Ask::Legs => if s.r.bones.len() >= 15 { Check::Done } else { Check::Not },
        Ask::Tied => { let root = s.r.bones.first().map(|b| &b.id); if s.r.bones.len() > 3 && s.r.slots.iter().all(|x| Some(&x.bone) != root) { Check::Done } else { Check::Not } }
        Ask::Wag => if s.r.sway.is_empty() { Check::Not } else { Check::Done },
        Ask::Any(c, t) => {
            let Some(a) = s.clip(c) else { return no_clip(c) };
            let rest = |k: &Track| s.r.bone(&k.bone).map_or(0., |b| b.rest.rotation);
            if a.tracks.iter().any(|k| k.property == Property::Rotation && k.keys.iter().any(|x| (x.time - t).abs() < 0.021 && short(x.value - rest(k)).abs() > 0.03)) { Check::Done } else { Check::Not }
        }
        _ => Check::Not,
    }
}
fn upper(s: &str) -> String { let mut c = s.chars(); c.next().map_or(String::new(), |f| f.to_uppercase().collect::<String>() + c.as_str()) }

/// Does a step for the learner, the way it is done in the finished figure.
pub fn solve(p: &mut Project, ask: Ask, cast: Cast) -> Result<()> {
    let b = book(cast);
    let theirs = |p: &Project, n: &str| bone(&p.scene, n).map(|x| (x.id.clone(), x.rest)).ok_or_else(|| format!("No bone {n}"));
    let ours = |n: &str| { let i = b.rig.by_id[&bone(&b.project.scene, n).unwrap().id]; (i, b.project.scene.bones[i].rest) };
    let clip = |p: &Project, c: &str| p.scene.animations.iter().find(|a| a.name == c).map(|a| a.id.clone()).ok_or_else(|| format!("No clip {c}"));
    let book_pose = |c: &str, t: f32| b.rig.evaluate(&b.project.scene, b.project.scene.animations.iter().find(|a| a.name == c), t, false);
    let set = |p: &mut Project, c: &str, t: f32, n: &str, what: &[Property]| -> Result<()> {
        let q = book_pose(c, t);
        let ((id, rest), (i, base), cid) = (theirs(p, n)?, ours(n), clip(p, c)?);
        for &k in what { p.scene.animation_mut(&cid).unwrap().author_key(&id, k, t, rest.get(k) + q.local[i].get(k) - base.get(k), rest.get(k))?; }
        Ok(())
    };
    let pic = |p: &Project, n: &str| picture(&p.scene, n).map(|a| a.id.clone()).ok_or_else(|| format!("No picture {n}"));
    let on = |p: &Project, n: &str| slot(&p.scene, n).map(|a| a.id.clone()).ok_or_else(|| format!("No slot {n}"));
    fn layer(p: &mut Project, i: usize) -> Result<&mut MixLayer> { p.scene.mixes.last_mut().and_then(|m| m.layers.get_mut(i)).ok_or_else(|| "Make a new mix first.".into()) }
    match ask {
        Ask::Bone(n) => {
            let (i, _) = ours(n);
            let src = &b.project.scene.bones[i];
            let up = src.parent.as_ref().and_then(|u| b.project.scene.bone(u)).ok_or("No parent")?.name.clone();
            let up = theirs(p, &up)?.0;
let m = b.rig.bind_world[i];
            let rig = RigMap::new(&p.scene.bones)?;
            // One that lies there already only lacks its name or its parent.
            if let Some(x) = p.scene.bones.iter().position(|x| x.parent.is_some() && rig.by_id.get(&x.id).is_some_and(|&k| rig.bind_world[k].translation.distance(m.translation) < 20. && rig.bind_world[k].transform_point2(Vec2::new(x.length, 0.)).distance(m.transform_point2(Vec2::new(src.length, 0.))) < 24.)) {
                let x = p.scene.bones[x].id.clone();
                p.reparent(&x, Some(up))?;
                p.scene.bones.iter_mut().find(|b| b.id == x).unwrap().name = n.into();
                return Ok(());
            }
            if let Ok((old, _)) = theirs(p, n) { if p.scene.bones.iter().all(|x| x.parent.as_ref() != Some(&old)) && p.scene.slots.iter().all(|s| s.bone != old) { p.scene.bones.retain(|x| x.id != old); } }
            p.add_bone(n.into(), Some(up), m.translation, m.transform_point2(Vec2::new(src.length, 0.)))?;
        }
        Ask::Tie(n) => { let slot = p.scene.slots.iter().find(|s| s.name == n).ok_or("No picture")?.id.clone(); let b = theirs(p, n)?.0; p.rebind_slot(&slot, &b)?; }
        Ask::Clip(n, long, looping) => {
            let id = match clip(p, n) { Ok(id) => id, Err(_) => p.add_animation(n, long)? };
            let a = p.scene.animation_mut(&id).unwrap();
            a.looping = looping;
            if (a.duration - long).abs() > 0.001 { a.duration_set(long)?; }
        }
        Ask::Breath => set(p, "Idle", 1., "Chest", &[Property::X, Property::Y])?,
        Ask::Turn(c, t, names, ..) => for n in names { set(p, c, if *n == "Head" && c == "Idle" { 1.2 } else { t }, n, &[Property::Rotation])?; if *n == "Head" { let (id, cid) = (theirs(p, n)?.0, clip(p, c)?); for k in p.scene.animation_mut(&cid).unwrap().tracks.iter_mut().filter(|x| x.bone == id).flat_map(|x| &mut x.keys) { if (k.time - 1.2).abs() < 0.01 { k.time = t; } } } },
        Ask::Hips(c, t) => set(p, c, t, "Hips", &[Property::X, Property::Y])?,
        Ask::Place(c, t, n) => set(p, c, t, n, &[Property::X, Property::Y])?,
        Ask::Size(c, t, n) => set(p, c, t, n, &[Property::ScaleX, Property::ScaleY])?,
        Ask::Value(c, t, n) => set(p, c, t, n, &[Property::X])?,
        Ask::Swap(c, sl, t, n) => {
            let (cid, sl, a) = (clip(p, c)?, on(p, sl)?, pic(p, n)?);
            let base = p.scene.slot(&sl).and_then(|s| s.attachment.clone());
            let a0 = p.scene.animation_mut(&cid).unwrap();
            if t > 0.01 && a0.attachment_tracks.iter().all(|x| x.slot != sl) { a0.set_attachment(&sl, 0., base)?; }
            a0.set_attachment(&sl, t, Some(a))?;
        }
        Ask::Fade(c, sl, t, lo, hi) => {
            let (cid, sl) = (clip(p, c)?, on(p, sl)?);
            let base = p.scene.slot(&sl).map_or([1.; 4], |s| s.color);
            let a = p.scene.animation_mut(&cid).unwrap();
            if t > 0.01 && a.color_tracks.iter().all(|x| x.slot != sl) { a.set_color(&sl, 0., base)?; }
            a.set_color(&sl, t, [base[0], base[1], base[2], if lo > 0.5 { 1. } else { hi.min(0.) }])?;
        }
        Ask::Copy(from, new) => {
            let cid = match p.scene.animations.iter().find(|a| a.name != from && a.name.starts_with(from) && !a.tracks.is_empty()) { Some(a) if clip(p, new).is_err() => a.id.clone(), _ => { if let Ok(old) = clip(p, new) { p.scene.animations.retain(|a| a.id != old); } let from = clip(p, from)?; p.duplicate_animation(&from)? } };
            p.rename_animation(&cid, new)?;
        }
        Ask::Long(c, sec) => { let cid = clip(p, c)?; p.scene.animation_mut(&cid).unwrap().stretch(sec)?; }
        Ask::Bow(c) => {
            let cid = clip(p, c)?;
            for n in ["Chest", "Head"] { let id = theirs(p, n)?.0; p.scene.animation_mut(&cid).unwrap().tracks.retain(|t| t.bone != id || t.property != Property::Rotation); set(p, c, 0., n, &[Property::Rotation])?; }
        }
        Ask::Net(n) => {
            let id = pic(p, n)?;
            let a = p.scene.attachment(&id).unwrap();
            let net = ply::mesh_edit::auto_mesh(&p.textures[&a.texture].decode()?, 8, 7)?;
            p.scene.attachments.iter_mut().find(|a| a.id == id).unwrap().mesh = Some(net);
        }
        Ask::Soft(n) => { let id = pic(p, n)?; p.weights_of(&id, None)?; }
        Ask::Face(_) => cast::hold_face(p)?,
        Ask::Dent(c, t, out) => {
            let cid = clip(p, c)?;
            let a = p.scene.attachments.first().ok_or("No picture")?;
            let (id, v) = (a.id.clone(), cast::spikes(a.mesh.as_ref().ok_or("No net yet")?));
            let none = vec![[0.; 2]; v.len()];
            let a = p.scene.animation_mut(&cid).unwrap();
            if t > 0.01 && a.deform_tracks.iter().all(|x| x.attachment != id) { a.set_deform(&id, 0., none.clone())?; }
            a.set_deform(&id, t, if out { v } else { none })?;
        }
        Ask::Under(n, up) => { let (b, up) = (theirs(p, n)?.0, theirs(p, up)?.0); p.reparent(&b, Some(up))?; }
        Ask::Reach(u, ..) => {
            let side = if u.ends_with("near") { "near" } else { "far" };
            let id = theirs(p, u)?.0;
            p.scene.constraints.retain(|c| c.upper != id);
            cast::hold_foot(p, side)?;
        }
        Ask::Wear(k, sl, n) => { let (sl, a) = (on(p, sl)?, pic(p, n)?); p.scene.skins.iter_mut().find(|x| x.name == k).ok_or("No skin")?.slots.insert(sl, a); }
        Ask::Follow(n, at) => { let id = theirs(p, n)?.0; let c = p.scene.path_constraints.first_mut().ok_or("No path")?; c.followers.retain(|f| f.bone != id); c.followers.push(PathFollower { bone: id, position: at, rotation_offset: 0. }); }
        Ask::Drive(n) => { let id = theirs(p, n)?.0; p.scene.path_constraints.first_mut().ok_or("No path")?.driver = Some(id); }
        Ask::Window(up, first, last) => {
            let (b, a, z) = (theirs(p, up)?.0, on(p, first)?, on(p, last)?);
            match p.scene.clipping.last_mut() {
                Some(c) => (c.bone, c.start_slot, c.end_slot) = (b, a, z),
                None => { let id = p.id("constraint"); p.scene.clipping.push(ply::clipping::ClipWindow { id, name: "Window".into(), bone: b, polygon: vec![[-60., -60.], [60., -60.], [60., 60.], [-60., 60.]], start_slot: a, end_slot: z }); }
            }
        }
        Ask::Frame => p.scene.clipping.last_mut().ok_or("No window yet")?.polygon = cast::WINDOW.to_vec(),
        Ask::NewMix(sec) => match p.scene.mixes.last_mut() {
            Some(m) => m.duration = sec,
            None => { let id = p.id("mix"); let first = p.scene.animations.first().ok_or("No clip")?.id.clone(); p.scene.mixes.push(MixPreset { id, name: "Mix 1".into(), duration: sec, looping: true, layers: vec![MixLayer::clip(first)] }); }
        },
        Ask::Layer(i, n) => { let c = clip(p, n)?; let m = p.scene.mixes.last_mut().ok_or("Make a new mix first.")?; while m.layers.len() <= i { m.layers.push(MixLayer::clip(c.clone())); } m.layers[i].source = MixSource::Clip { animation: c }; }
        Ask::When(i, a, z) => { let l = layer(p, i)?; (l.start, l.end, l.fade_in, l.fade_out) = (a, Some(z), l.fade_in.min(z - a), l.fade_out.min(z - a)); }
        Ask::Soften(i, sec) => { let l = layer(p, i)?; (l.fade_in, l.fade_out) = (sec, sec); }
        Ask::Mask(i, n) => { let b = theirs(p, n)?.0; layer(p, i)?.mask = Some(vec![b]); }
        Ask::Steer(i, high) => if let MixSource::Directional { y, .. } = &mut layer(p, i)?.source { *y = if high { 1. } else { -1. }; },
        Ask::Between(i, n) => { let a = clip(p, n)?; if let MixSource::Directional { points, y, .. } = &mut layer(p, i)?.source { if points.len() > 2 { points.pop(); } points.push(DirectionPoint { animation: a, x: 0., y: 0. }); *y = 0.; } }
        Ask::Look(sl, n) => { let (sl, a) = (on(p, sl)?, pic(p, n)?); p.scene.slots.iter_mut().find(|x| x.id == sl).unwrap().attachment = Some(a); }
        Ask::Legs => { if p.scene.bones.len() > 1 { return Err("There are bones already. Ctrl+Z takes them back.".into()); } p.add_template(ply::templates::Template::Animal, false, super::super::editor::bone_word)?; }
        Ask::Tied => { p.tie_pictures()?; }
        // The bones of a skeleton are named in the language on screen, but they always come in the same order.
        Ask::Wag => { let i = b.project.scene.bones.iter().position(|x| x.name == "Tail").ok_or("No tail")?; let id = p.scene.bones.get(i).ok_or("No tail")?.id.clone(); p.scene.sway = vec![Sway { soft: 0.55, bounce: 0.6, ..Sway::tail(&id) }]; }
        Ask::Any(c, t) => {
            let cid = clip(p, c)?;
            for n in ["Neck", "Head"] {
                let (i, base) = ours(n);
                let x = p.scene.bones.get(i).ok_or("No head")?;
                let (id, rest, d) = (x.id.clone(), x.rest.rotation, book_pose(c, t).local[i].rotation - base.rotation);
                p.scene.animation_mut(&cid).unwrap().author_key(&id, Property::Rotation, t, rest + d, rest)?;
            }
        }
        Ask::Pose(c, t, names) => for n in names { set(p, c, t, n, &[Property::Rotation])?; },
        Ask::Paste(c, from, t, swap) => {
            let cid = clip(p, c)?;
            let mut a = p.scene.animation(&cid).unwrap().clone();
            Keys::pose(&p.scene, &a, from).put(&p.scene, &mut a, t, if swap { Flip::Swap } else { Flip::No })?;
            *p.scene.animation_mut(&cid).unwrap() = a;
        }
        Ask::Speed(c, at, v) => { let cid = clip(p, c)?; for k in p.scene.animation_mut(&cid).unwrap().tracks.iter_mut().flat_map(|t| &mut t.keys) { if at.is_none_or(|t| (k.time - t).abs() < 0.021) { v.set(k); } } }
        Ask::Late(c, n, t) => { let (id, cid) = (theirs(p, n)?.0, clip(p, c)?); for k in p.scene.animation_mut(&cid).unwrap().tracks.iter_mut().filter(|x| x.bone == id).flat_map(|x| &mut x.keys) { if (k.time - t).abs() < 0.021 { k.time = t + 0.2; } } }
        Ask::Sway(n) => { let id = theirs(p, n)?.0; p.scene.sway.retain(|s| s.bone != id); p.scene.sway.push(if matches!(n, "Hat" | "Middle") { Sway::hair(&id) } else { Sway::cloth(&id) }); }
        Ask::Event(c, n, t) => { let cid = clip(p, c)?; let a = p.scene.animation_mut(&cid).unwrap(); a.events.retain(|e| e.name != n); a.events.push(Event { time: t, name: n.into(), value: String::new() }); }
        _ => return Err("This one is for you.".into()),
    }
    p.synchronize_version();
    Ok(())
}
pub fn can_solve(ask: Ask) -> bool { !matches!(ask, Ask::Play(_) | Ask::Scrub(..) | Ask::Pull | Ask::Undo | Ask::Setup | Ask::Save | Ask::Godot | Ask::Script | Ask::On(_) | Ask::PlayMix | Ask::Drawn | Ask::Newest | Ask::Film(_)) }
/// Steps that are done while the figure is at rest.
pub fn at_rest(ask: Ask) -> bool { matches!(ask, Ask::Tie(_) | Ask::Bone(_) | Ask::Sway(_) | Ask::Net(_) | Ask::Soft(_) | Ask::Face(_) | Ask::Under(..) | Ask::Reach(..) | Ask::Wear(..) | Ask::On(_) | Ask::Follow(..) | Ask::Drive(_) | Ask::Window(..) | Ask::Frame | Ask::Look(..) | Ask::Legs | Ask::Tied | Ask::Wag) }
/// Steps in the mixer.
pub fn in_mixer(ask: Ask) -> bool { matches!(ask, Ask::PlayMix | Ask::NewMix(_) | Ask::Layer(..) | Ask::When(..) | Ask::Soften(..) | Ask::Mask(..) | Ask::Steer(..) | Ask::Between(..)) }
/// The clip and the time a step is about.
pub fn spot(ask: Ask) -> Option<(&'static str, f32)> {
    Some(match ask {
        Ask::Breath => ("Idle", 1.), Ask::Turn(c, t, ..) | Ask::Hips(c, t) | Ask::Pose(c, t, _) | Ask::Paste(c, _, t, _) | Ask::Event(c, _, t) | Ask::Place(c, t, _) | Ask::Size(c, t, _) | Ask::Value(c, t, _) | Ask::Swap(c, _, t, _) | Ask::Fade(c, _, t, ..) | Ask::Dent(c, t, _) | Ask::Any(c, t) => (c, t),
        Ask::Speed(c, t, _) => (c, t.unwrap_or(0.)), Ask::Late(c, ..) | Ask::Play(c) | Ask::Scrub(c, ..) | Ask::Copy(c, _) | Ask::Long(c, _) | Ask::Bow(c) => (c, 0.),
        _ => return None,
    })
}

/// Steps that are about a whole clip, not about one moment of it.
pub fn anytime(ask: Ask) -> bool { matches!(ask, Ask::Play(_) | Ask::Scrub(..) | Ask::Late(..) | Ask::Speed(_, None, _) | Ask::Copy(..) | Ask::Long(..)) }
pub enum Marks { Line(Vec2, Vec2), Points(Vec<Vec2>), /// Middle and half size.
    Zone(Vec2, Vec2) }

/// One lesson under way in the open file.
pub struct Session { pub lesson: usize, pub step: usize, pub done: bool, doc: u64, from: u64, sent: u64, films: u64, news: u64, time: f32, played: f32, pub note: Option<String>, pub at: Option<String>, pub confirmed: bool }
impl Session {
    pub fn new(e: &Editor, lesson: usize) -> Self {
        let (doc, rev, _) = e.course_stamp();
        Self { lesson, step: 0, done: false, doc, from: rev, sent: e.course_sent(), films: e.course_exports()[2], news: e.course_refresh_stamp(), time: e.time, played: 0., note: None, at: None, confirmed: false }
    }
    pub fn same_doc(&self, e: &Editor) -> bool { e.course_stamp().0 == self.doc }
    pub fn plan(&self) -> &'static Lesson { LESSONS[self.lesson] }
    pub fn ask(&self) -> Ask { self.plan().steps[self.step].ask }
    fn check(&self, e: &Editor, ask: Ask) -> Check { check(&Seen { r: &e.project.scene, rig: &e.rig }, ask, book(self.plan().cast)) }
    fn step_ok(&mut self, e: &Editor, ask: Ask) -> Check {
        let on = |c: &str| e.mode == Mode::Animate && e.current_animation().is_some_and(|a| a.name == c);
        match ask {
            Ask::Play(c) => {
                if on(c) && e.playing { let long = e.duration(); self.played += (e.time - self.time).abs().min(0.25); if self.played >= (long * 0.9).min(1.6) { return Check::Done; } }
                if e.playing && !on(c) { return Check::Hint(say(format!("This is another clip. Choose {c} in the list under the canvas."), format!("Đây là clip khác. Chọn {c} trong danh sách dưới vùng vẽ."))); }
                Check::Not
            }
            Ask::Scrub(c, a, b) => if !on(c) { Check::Not } else if !e.playing && e.time >= a && e.time <= b { Check::Done } else if !e.playing && e.time > 0. { Check::Hint(if e.time < a { say("A little further to the right.", "Kéo thêm sang phải một chút.") } else { say("Too far. Back to the left.", "Quá rồi. Kéo lùi sang trái.") }) } else { Check::Not },
            Ask::Pull => if e.course_stamp().1 != self.from { Check::Done } else if e.mode != Mode::Animate { Check::Hint(say("Press Animate first.", "Bấm Hoạt ảnh trước đã.")) } else { Check::Not },
            Ask::Undo => if e.course_stamp().1 == self.from { Check::Done } else { Check::Not },
            Ask::Setup => if e.mode == Mode::Setup { Check::Done } else { Check::Not },
            Ask::Save => if e.course_saved() { Check::Done } else { Check::Not },
            Ask::Godot => if e.course_sent() != self.sent { Check::Done } else { Check::Not },
            Ask::Script => if self.confirmed { Check::Done } else { Check::Not },
            Ask::On(n) => if e.skin.as_ref().is_some_and(|k| e.project.scene.skins.iter().any(|s| s.id == *k && s.name == n)) { Check::Done } else { Check::Not },
            Ask::PlayMix => { if e.mix_open && e.playing && e.project.scene.mixes.last().is_some() { let long = e.duration(); self.played += (e.time - self.time).abs().min(0.25); if self.played >= (long * 0.9).min(2.2) { return Check::Done; } } Check::Not }
            Ask::Drawn => if e.project.links.is_empty() { Check::Not } else { Check::Done },
            Ask::Newest => if e.course_refresh_stamp() != self.news { Check::Done } else { Check::Not },
            Ask::Film(k) => if e.course_exports()[2] != self.films { if e.film.kind == k { Check::Done } else { Check::Hint(say("Saved, but as the other kind. Choose the right one at the top of the window.", "Đã lưu, nhưng là loại kia. Chọn đúng loại ở đầu cửa sổ.")) } } else { Check::Not },
            _ => self.check(e, ask),
        }
    }
    pub fn update(&mut self, e: &Editor) {
        let steps = self.plan().steps;
        let still = !e.busy() && !e.course_edit_in_progress() && e.canvas_drag.is_none() && e.timeline_drag.is_none();
        if self.done { self.time = e.time; return; }
        // What was done and is undone again is next again. What was only looked at stays looked at.
        if still { for k in 0..self.step { if can_solve(steps[k].ask) && !softened(steps, k) && !matches!(self.check(e, steps[k].ask), Check::Done) { self.step = k; break; } } }
        for _ in 0..steps.len() {
            (self.note, self.at) = (None, None);
            match self.step_ok(e, steps[self.step].ask) {
                Check::Done if still => { self.played = 0.; (self.films, self.news) = (e.course_exports()[2], e.course_refresh_stamp()); if matches!(steps[self.step].ask, Ask::Pull) || !can_solve(steps[self.step].ask) { self.step += 1; if self.step == steps.len() { self.step -= 1; self.done = true; } break; } self.step += 1; if self.step == steps.len() { self.step -= 1; self.done = true; break; } }
                Check::Done => break,
                Check::Not => break,
                Check::Hint(t) => { self.note = Some(t); break; }
                Check::At(t, b) => { self.note = Some(t); self.at = Some(b); break; }
            }
        }
        self.time = e.time;
    }
    pub fn focus(&self) -> Option<Focus> {
        if self.done { return None; }
        let ask = self.ask();
        if in_mixer(ask) { return Some(Focus::Timeline); }
        Some(match ask {
            Ask::Play(_) | Ask::Scrub(..) | Ask::Clip(..) | Ask::Paste(..) | Ask::Speed(..) | Ask::Late(..) | Ask::Event(..) | Ask::Copy(..) | Ask::Long(..) | Ask::Bow(_) => Focus::Timeline,
            Ask::Setup | Ask::Save | Ask::Godot | Ask::Film(_) | Ask::Drawn => Focus::Header,
            Ask::Swap(..) | Ask::Fade(..) | Ask::Size(..) | Ask::Value(..) => Focus::Inspector,
            Ask::Script => return None,
            a if at_rest(a) && !matches!(a, Ask::Bone(_) | Ask::Face(_) | Ask::Frame) => Focus::Inspector,
            _ => Focus::Canvas,
        })
    }
    /// What is drawn over the canvas: where the next bone goes, where a corner belongs, which part is meant.
    pub fn marks(&self, e: &Editor) -> Option<Marks> {
        if self.done { return None; }
        let b = book(self.plan().cast);
        let r = &b.project.scene;
        match self.ask() {
            Ask::Bone(n) if e.mode == Mode::Setup => { let x = bone(r, n)?; let m = b.rig.bind_world[b.rig.by_id[&x.id]]; Some(Marks::Line(m.translation, m.transform_point2(Vec2::new(x.length, 0.)))) }
            Ask::Frame if e.mode == Mode::Setup => { let m = b.rig.bind_world[0]; Some(Marks::Points(cast::WINDOW.iter().map(|q| m.transform_point2(Vec2::from_array(*q))).collect())) }
            Ask::Face(_) if e.mesh_active() => { let i = b.rig.by_id[&r.slots[0].bone]; let m = b.rig.bind_world[i] * r.attachments[0].transform.affine(); let (at, half) = cast::FACE; Some(Marks::Zone(m.transform_point2(Vec2::from_array(at)), Vec2::from_array(half))) }
            Ask::Dent(c, t, true) if self.away(e).is_none() => {
                let mesh = r.attachments[0].mesh.as_ref()?;
                let pose = b.rig.evaluate(r, r.animations.iter().find(|a| a.name == c), t, false);
                let (pos, ..) = pose.vertices(&b.rig, &r.slots[0], &r.attachments[0])?;
                Some(Marks::Points(cast::spikes(mesh).iter().zip(&pos).filter(|(v, _)| **v != [0.; 2]).map(|(_, p)| *p).collect()))
            }
            _ => None,
        }
    }
    pub fn away(&self, e: &Editor) -> Option<(&'static str, f32)> {
        let ask = self.ask();
        let (c, t) = spot(ask)?;
        let right = e.mode == Mode::Animate && e.current_animation().is_some_and(|a| a.name == c);
        let loose = anytime(ask);
        (!self.done && e.project.scene.animations.iter().any(|a| a.name == c) && !(right && (loose || (e.time - t).abs() < 0.02))).then_some((c, t))
    }
}
/// A later step may change what an earlier one asked for.
fn softened(steps: &[super::pip_plan::Step], k: usize) -> bool {
    // Pulled one way and then the other: the next pull takes the last one back.
    if matches!(steps[k].ask, Ask::Steer(..)) { return steps[k + 1..].iter().any(|s| matches!(s.ask, Ask::Steer(..) | Ask::Between(..) | Ask::PlayMix)); }
    let (Some((c, t)), true) = (spot(steps[k].ask), matches!(steps[k].ask, Ask::Turn(..) | Ask::Breath)) else { return false };
    steps[k + 1..].iter().any(|s| matches!(s.ask, Ask::Late(d, n, u) if d == c && (u - t).abs() < 0.01 && matches!(steps[k].ask, Ask::Turn(_, _, names, ..) if names.contains(&n))))
}

/// Whether the open file is a Pip this lesson can go on with.
pub fn fits(e: &Editor, lesson: usize) -> bool {
    if own_file(lesson) { return true; }
    // The later chapters bring their figures along.
    if chapter(lesson).0 > 0 { return false; }
    let (b, r) = (book(Cast::Pip), &e.project.scene);
    let pictures = b.project.scene.slots.iter().filter(|s| r.slots.iter().any(|x| x.name == s.name)).count();
    if lesson == 0 || pictures + 2 < b.project.scene.slots.len() { return false; }
    // What already holds this lesson has nothing left to do in it.
    let seen = Seen { r, rig: &e.rig };
    let steps = LESSONS[lesson].steps;
    let mut work = steps.iter().enumerate().filter(|(k, s)| can_solve(s.ask) && !softened(steps, *k)).peekable();
    if work.peek().is_some() && work.all(|(_, s)| matches!(check(&seen, s.ask, b), Check::Done)) { return false; }
    let bones = b.project.scene.bones.iter().all(|x| bone(r, &x.name).is_some() || lesson == 1 && x.name.contains("arm near"));
    let has = |c: &str| r.animations.iter().any(|a| a.name == c);
    bones && match LESSONS[lesson].id { "pip-walk2" => has("Walk"), "pip-godot" => ["Idle", "Walk", "Run", "Jump", "Attack"].iter().all(|c| has(c)), "pip-sway" => has("Idle"), _ => true }
}

/// The pose to reach, as a shadow.
#[derive(Clone)]
/// The last of each part: whether it belongs to the arm or leg nearest to the viewer.
pub struct Ghost { pub parts: Arc<Vec<(egui::TextureId, Vec<Vec2>, Vec<Vec2>, Vec<u32>, bool)>>, /// How high the ground is, where there is one.
    pub ground: Option<f32>, key: (usize, usize) }

enum Moves { Clip(Animation), Mix(Box<(MixPlan, MixPreset, MixScratch)>) }
struct Small { m: Moves, long: f32, round: f32, swing: Option<Swing>, still: bool, pose: Pose, draw: DrawList }
struct Set { small: Vec<Small>, clock: f32, /// Since the last look.
    dt: f32, seen: f64 }
/// Pictures for the small figures and the shadow.
#[derive(Default)]
pub struct Stage { art: HashMap<(Cast, String), egui::TextureHandle>, same: HashMap<(usize, bool), egui::TextureHandle>, sets: HashMap<usize, Set>, ghost: Option<Ghost> }
impl Stage {
    /// The pictures of a figure. Several figures wear the same ones, so each is uploaded once.
    fn load(&mut self, ctx: &egui::Context, c: Cast) {
        for (n, t) in &book(c).project.textures { if !self.art.contains_key(&(c, n.clone())) { if let Some(h) = self.texture(ctx, t, false) { self.art.insert((c, n.clone()), h); } } }
    }
    fn texture(&mut self, ctx: &egui::Context, t: &ply::document::Texture, shadow: bool) -> Option<egui::TextureHandle> {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        t.png.hash(&mut h);
        let key = (h.finish() as usize, shadow);
        if let Some(h) = self.same.get(&key) { return Some(h.clone()); }
        let img = t.decode().ok()?;
        let size = [img.width() as usize, img.height() as usize];
        let o = egui::TextureOptions { mipmap_mode: Some(egui::TextureFilter::Linear), ..egui::TextureOptions::LINEAR };
        let data = if shadow { egui::ColorImage::from_rgba_unmultiplied(size, &img.pixels().flat_map(|p| [255, 255, 255, p.0[3]]).collect::<Vec<u8>>()) } else { egui::ColorImage::from_rgba_unmultiplied(size, img.as_raw()) };
        let h = ctx.load_texture(format!("course-{}-{shadow}", key.0), data, o);
        self.same.insert(key, h.clone());
        Some(h)
    }
    fn set(&mut self, ctx: &egui::Context, key: usize, shows: &[Show]) -> Set {
        let now = ctx.input(|i| i.time);
        // What has not been on screen for a while starts from the beginning.
        if let Some(mut s) = self.sets.remove(&key).filter(|s| now - s.seen < 1.) { s.dt = (now - s.seen).min(0.1) as f32; s.seen = now; return s; }
        self.sets.retain(|_, s| now - s.seen < 1.);
        for s in shows { self.load(ctx, s.cast); }
        let small = shows.iter().map(|s| {
            let b = book(s.cast);
            let r = &b.project.scene;
            let (m, long, round) = match r.mixes.iter().find(|m| m.name == s.clip) {
                Some(m) => (Moves::Mix(Box::new((MixPlan::new(r, &b.rig, m).unwrap(), m.clone(), MixScratch::default()))), m.duration, m.duration),
                None => { let mut a = r.animations.iter().find(|a| a.name == s.clip).unwrap_or_else(|| panic!("No clip {} in {:?}", s.clip, s.cast)).clone(); bend(s.cast, &mut a, s.bend); let d = a.duration; (Moves::Clip(a.clone()), d, if a.looping { d } else { d + 0.7 }) }
            };
            Small { m, long, round, swing: None, still: matches!(s.bend, Bend::Stiff), pose: Pose::default(), draw: DrawList::new(r, &b.rig, active_skin(r)) }
        }).collect();
        Set { small, clock: 0., dt: 0., seen: now }
    }
    /// The small figures, side by side.
    pub fn show(&mut self, ui: &mut Ui, key: usize, shows: &[Show], calm: bool) {
        if shows.is_empty() { return; }
        let ctx = ui.ctx().clone();
        let mut set = self.set(&ctx, key, shows);
        let t = theme();
        let dt = if calm { 0. } else { set.dt };
        set.clock += dt;
        let w = ((ui.available_width() - 6. * (shows.len() - 1) as f32) / shows.len() as f32).max(40.);
        let h = (w * 1.28).clamp(112., 168.);
        let words: Vec<_> = shows.iter().map(|s| ui.painter().layout(s.say.s().into(), font(11.5), t.dim, w - 18.)).collect();
        let foot = words.iter().map(|g| g.size().y).fold(0., f32::max) + 8.;
        let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), h + foot), Sense::hover());
        for (k, (s, show)) in set.small.iter_mut().zip(shows).enumerate() {
            let card = Rect::from_min_size(r.min + vec2(k as f32 * (w + 6.), 0.), vec2(w, h));
            self.figure(ui, card, 9., s, show, set.clock, dt, calm);
            let g = words[k].clone();
            let mark = match show.good { Some(true) => Some((icons::CHECK, t.good)), Some(false) => Some((icons::X, t.bad)), None => None };
            let wide = g.size().x + if mark.is_some() { 16. } else { 0. };
            let left = card.center().x - wide / 2.;
            let p = ui.painter();
            if let Some((i, c)) = mark { i.paint(p, pos2(left + 5., card.bottom() + 11.), 11., false, c); }
            p.galley(pos2(left + wide - g.size().x, card.bottom() + 4.), g, t.dim);
        }
        self.sets.insert(key, set);
        if !calm { ctx.request_repaint_after(std::time::Duration::from_millis(33)); }
    }
    /// One small figure in a given place.
    pub fn portrait(&mut self, ui: &Ui, card: Rect, key: usize, show: &Show, calm: bool) {
        if !ui.clip_rect().intersects(card) { return; }
        let ctx = ui.ctx().clone();
        // Nobody looks at the list while another window has the keyboard.
        let awake = ctx.input(|i| i.focused);
        let mut set = self.set(&ctx, key, std::slice::from_ref(show));
        let dt = if calm || !awake { 0. } else { set.dt };
        set.clock += dt;
        self.figure(ui, card, 9., &mut set.small[0], show, set.clock, dt, calm);
        self.sets.insert(key, set);
        if !calm && awake { ctx.request_repaint_after(std::time::Duration::from_millis(42)); }
    }
    #[allow(clippy::too_many_arguments)]
    fn figure(&self, ui: &Ui, card: Rect, round: f32, s: &mut Small, show: &Show, clock: f32, dt: f32, calm: bool) {
        let (b, t) = (book(show.cast), theme());
        let r = &b.project.scene;
        let p = ui.painter().with_clip_rect(card.intersect(ui.clip_rect()));
        p.rect_filled(card, round, t.raised);
        // What swings wide gets more room around it.
        let (mid, tall, low) = show.view.map_or_else(|| { let wide = matches!(show.clip, "Attack" | "Run and hit" | "Whole body" | "Magic"); (b.mid + if wide { 75. } else { 0. }, b.height * if wide { 1.22 } else { 1. }, b.ground) }, |v| (v[0], v[1], v[2]));
        // A portrait has no room to spare.
        let (edge, foot) = if card.height() < 90. { (11., 7.) } else { (22., 13.) };
        // Long ones have to fit from nose to tail.
        let broad = match show.cast { _ if show.view.is_some() => 0., Cast::Dragon => 960., Cast::Portal | Cast::PortalOpen => 900., Cast::Cat | Cast::CatWalk => 570., _ => 0. };
        let tall = tall.max((card.height() - edge) * broad / card.width());
        let scale = (card.height() - edge) / tall;
        let floor = b.floor && show.view.is_none();
        let (x, ground) = (card.center().x, if b.floor { card.bottom() - if show.view.is_some() { 0. } else { foot } } else { card.center().y + (b.ground - 285.) * scale });
        // A clip that runs once rests a moment before it comes again.
        let time = if calm { s.long * rest_at(show) } else { (clock % s.round).min(s.long) };
        match &mut s.m {
            Moves::Clip(a) => b.rig.evaluate_into(r, Some(a), time, false, &mut s.pose),
            Moves::Mix(m) => { let (plan, mix, scratch) = &mut **m; plan.evaluate_into(r, &b.rig, mix, time, true, &mut s.pose, scratch); }
        }
        if !s.still && !calm { let g = s.swing.get_or_insert_with(|| Swing::new(r, &b.rig)); g.go(r, &b.rig, &mut s.pose, dt, 0.5); }
        s.draw.deform(r, &s.pose);
        if floor {
            // The ground goes by as fast as his feet push it back.
            p.hline(card.x_range(), ground, egui::Stroke::new(1., t.line));
            let gap = 34.;
            let slide = (clock * speed(show) * scale).rem_euclid(gap);
            let mut q = card.left() - slide;
            while q < card.right() { p.line_segment([pos2(q, ground + 4.), pos2(q + 9., ground + 4.)], egui::Stroke::new(1.5, t.line)); q += gap; }
        }
        let leap_at = match show.clip { "Jump" => time, "Run and jump" | "Cut" => time - 1.2, _ => -1. };
        let lift = if calm { 0. } else { leap(leap_at) * 150. };
        let at = |v: Vec2| pos2(x + (v.x - mid) * scale, ground + (v.y - low - lift) * scale);
        for d in s.draw.items.iter().filter(|d| d.visible && d.color[3] > 0.) {
            let Some(tex) = self.art.get(&(show.cast, r.attachments[d.attachment].texture.clone())) else { continue };
            let (pos, uv, tri) = d.render_geometry();
            let c = d.color.map(|v| (v.clamp(0., 1.) * 255.).round() as u8);
            let color = Color32::from_rgba_unmultiplied(c[0], c[1], c[2], c[3]);
            let mut m = egui::Mesh::with_texture(tex.id());
            m.vertices.extend(pos.iter().zip(uv).map(|(&v, &u)| egui::epaint::Vertex { pos: at(v), uv: pos2(u.x, u.y), color }));
            m.indices.extend_from_slice(tri);
            p.add(egui::Shape::mesh(m));
        }
    }
    /// The pose the learner works towards, when the clip and the time are right.
    pub fn ghost(&mut self, ctx: &egui::Context, s: &Session, e: &Editor) -> Option<Ghost> {
        let (c, t) = match s.ask() { Ask::Hips(c, t) | Ask::Pose(c, t, _) | Ask::Place(c, t, _) | Ask::Size(c, t, _) => (c, t), _ => return None };
        if s.done || e.playing || s.away(e).is_some() { return None; }
        let key = (s.lesson, s.step);
        if self.ghost.as_ref().is_none_or(|g| g.key != key) {
            let b = book(s.plan().cast);
            let r = &b.project.scene;
            let pose = b.rig.evaluate(r, r.animations.iter().find(|a| a.name == c), t, false);
            let mut draw = DrawList::new(r, &b.rig, None);
            draw.deform(r, &pose);
            let parts = draw.items.iter().filter(|d| d.visible && d.color[3] > 0.5).filter_map(|d| {
                let name = r.slots[d.slot].name.as_str();
                if name == "Portal" { return None; }
                let tex = self.texture(ctx, &b.project.textures[&r.attachments[d.attachment].texture], true)?;
                let (p, u, i) = d.render_geometry();
                Some((tex.id(), p.to_vec(), u.to_vec(), i.to_vec(), name.ends_with("near")))
            }).collect();
            self.ghost = Some(Ghost { parts: Arc::new(parts), ground: b.floor.then_some(b.ground), key });
        }
        self.ghost.clone()
    }
}
fn speed(s: &Show) -> f32 {
    static P: OnceLock<[f32; 2]> = OnceLock::new();
    let [walk, run] = *P.get_or_init(|| [pace("Walk"), pace("Run")]);
    match (s.cast, s.clip) {
        (Cast::CatWalk, _) => 250., (Cast::Mix, _) | (_, "Run") => run, (_, "Walk") => walk, (_, "Sad") => walk * 0.8 / 1.2, _ => 0.,
    }
}
/// Which part of the clip stands for it when nothing may move.
fn rest_at(s: &Show) -> f32 { match s.clip { "Hop" | "Magic" | "Spikes" => 0.45, "Hurt" => 0.17, "Bounce" => 0.5, "Hats off" => 0.45, "Wobble" | "Jump" | "Attack" => 0.25, "Arrive" => 0.4, _ => 0.02 } }
/// How high he is in the small picture of the jump, from 0 to 1.
fn leap(t: f32) -> f32 { let u = (t - 0.3) / 0.36; if (0. ..1.).contains(&u) { 4. * u * (1. - u) } else { 0. } }

/// What a lesson looks like when it is done.
pub fn finished(lesson: usize) -> Cast {
    match LESSONS[lesson].id { "slime-hop" | "slime-net" | "slime-face" => Cast::Slime, "trick-feet" => Cast::Feet, "trick-clothes" | "own-smock" => Cast::Fire, "trick-portal" => Cast::Portal, "own-cut" => Cast::CutRound, _ => LESSONS[lesson].cast }
}
impl Session {
    /// What this step is about, if something else is chosen now.
    pub fn meant(&self, e: &Editor) -> Option<Locate> {
        let r = &e.project.scene;
        let of_bone = |n: &str| bone(r, n).filter(|b| !e.picked(&Selection::Bone(b.id.clone()))).map(|b| Locate::Bone(b.id.clone()));
        let of_slot = |n: &str| slot(r, n).filter(|s| !e.picked(&Selection::Slot(s.id.clone()))).map(|s| Locate::Slot(s.id.clone()));
        let of_rule = |id: Option<&Id>| id.filter(|i| e.selected_rule() != Some(i)).map(|i| Locate::Rule(i.clone()));
        if let Some(n) = &self.at { return of_bone(n); }
        match self.ask() {
            Ask::Sway(n) | Ask::Under(n, _) => of_bone(n),
            Ask::Bone(n) => of_bone(&parent(n)?),
            Ask::Size(_, _, n) | Ask::Value(_, _, n) | Ask::Place(_, _, n) => of_bone(n),
            Ask::Tie(n) | Ask::Swap(_, n, ..) | Ask::Fade(_, n, ..) | Ask::Look(n, _) => of_slot(n),
            Ask::Net(n) | Ask::Soft(n) | Ask::Face(n) => (e.selected_attachment() != picture(r, n).map(|a| a.id.clone())).then(|| picture(r, n).map(|a| Locate::Picture(a.id.clone())))?,
            Ask::Dent(..) => { let a = r.attachments.first()?; (e.selected_attachment().as_ref() != Some(&a.id)).then(|| Locate::Picture(a.id.clone())) }
            Ask::On(n) | Ask::Wear(n, ..) => r.skins.iter().find(|s| s.name == n).filter(|s| !e.shows_skin(&s.id)).map(|s| Locate::Skin(s.id.clone())),
            Ask::Follow(..) | Ask::Drive(_) => of_rule(r.path_constraints.first().map(|c| &c.id)),
            Ask::Frame => of_rule(r.clipping.last().map(|c| &c.id)),
            Ask::Reach(..) | Ask::Window(..) => (e.tree != Tree::Ik).then_some(Locate::Tree(Tree::Ik)),
            _ => None,
        }
    }
}
/// The bone a part of Pip hangs on.
fn parent(name: &str) -> Option<String> { let r = &book(Cast::Pip).project.scene; r.bone(bone(r, name)?.parent.as_ref()?).map(|b| b.name.clone()) }

#[cfg(test)]
mod tests {
    use super::*;
    fn ok(p: &Project, ask: Ask, c: Cast) -> bool { let rig = p.scene.validate().unwrap(); matches!(check(&Seen { r: &p.scene, rig: &rig }, ask, book(c)), Check::Done) }
    #[test]
    fn every_step_starts_open_and_can_be_done() {
        for (k, l) in LESSONS.iter().enumerate() {
            let mut p = start(k).unwrap();
            if chapter(k).0 == 0 { assert_eq!(p.scene.bones.len() + if k == 1 { 2 } else { 0 }, book(Cast::Pip).project.scene.bones.len()); }
            for (i, s) in l.steps.iter().enumerate().filter(|(_, s)| can_solve(s.ask)) {
                assert!(!ok(&p, s.ask, l.cast), "{} step {} is done before it starts", l.id, i + 1);
                solve(&mut p, s.ask, l.cast).unwrap_or_else(|e| panic!("{} step {}: {e}", l.id, i + 1));
                p.validate().unwrap();
                let rig = p.scene.validate().unwrap();
                if let Check::Hint(t) | Check::At(t, _) = check(&Seen { r: &p.scene, rig: &rig }, s.ask, book(l.cast)) { panic!("{} step {}: {t}", l.id, i + 1); }
                assert!(ok(&p, s.ask, l.cast), "{} step {} is not done", l.id, i + 1);
            }
            for (i, s) in l.steps.iter().enumerate().filter(|(i, s)| can_solve(s.ask) && !softened(l.steps, *i)) { assert!(ok(&p, s.ask, l.cast), "{} step {} is undone by a later one", l.id, i + 1); }
        }
    }
    #[test]
    fn his_feet_give_the_speed() {
        let (w, r) = (pace("Walk"), pace("Run"));
        assert!(w > 100. && r > w * 1.5, "{w} {r}");
        assert!(!script().contains(":= 0.0"));
    }
    #[test]
    fn every_line_is_there_in_both_languages() {
        let mut ids = std::collections::HashSet::new();
        for l in LESSONS.iter() {
            assert!(ids.insert(l.id), "{} twice", l.id);
            assert!(l.steps.len() > 1 && !l.shows.is_empty() || l.id == "pip-bones", "{}", l.id);
            for t in [l.name, l.goal, l.idea, l.end].into_iter().chain(l.steps.iter().flat_map(|s| [s.name, s.act, s.why])).chain(l.shows.iter().map(|s| s.say)) { assert!(!t.0.is_empty() && !t.1.is_empty() && !t.1.contains('—') && !t.0.contains('—'), "{}: {}", l.id, t.0); }
        }
    }
}
