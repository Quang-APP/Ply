//! The course with Pip: what each step asks is looked up in the learner's own file, a shadow on the canvas shows the
//! pose to reach, and small figures in the panel show the point of the lesson.
use super::super::{editor::{Editor, Mode}, icons, theme::*};
use super::pip_plan::{part, Ask, Bend, Lesson, Show, LESSONS, SCRIPT};
use super::plan::Text;
use super::{build::Locate, Focus};
use egui::{pos2, vec2, Color32, Rect, Sense, Ui};
use glam::Vec2;
use ply::{clips::{Flip, Keys}, document::Project, model::*, sway::{Sway, Swing}};
use std::{collections::HashMap, sync::{Arc, OnceLock}};

const FILE: &[u8] = include_bytes!("../../../assets/course/Pip.ply");
/// Where he stands, in the units of the project.
pub const GROUND: f32 = 1014. * 0.72;

pub struct Book { pub project: Project, rig: RigMap }
/// The finished Pip.
pub fn book() -> &'static Book {
    static B: OnceLock<Book> = OnceLock::new();
    B.get_or_init(|| { let project = serde_json::from_slice::<Project>(FILE).expect("Pip"); let rig = project.scene.validate().expect("Pip"); Book { project, rig } })
}
pub fn index(id: &str) -> Option<usize> { LESSONS.iter().position(|l| l.id == id) }

/// The file a lesson starts from: everything of the lessons before it, nothing of its own.
pub fn start(lesson: usize) -> Result<Project> {
    let mut p = book().project.clone();
    p.name = "Pip".into();
    if lesson == 0 { return Ok(p); }
    let id = |p: &Project, n: &str| p.scene.bones.iter().find(|b| b.name == n).map(|b| b.id.clone());
    let keep = |clip: &str| LESSONS[..lesson].iter().skip(1).flat_map(|l| l.steps).any(|s| matches!(s.ask, Ask::Clip(c, ..) if c == clip));
    p.scene.animations.retain(|a| keep(&a.name));
    if lesson <= 3 { p.scene.sway.clear(); }
    if lesson == 5 {
        // The walk as the first half left it: two steps, nothing between them.
        let a = p.scene.animations.iter_mut().find(|a| a.name == "Walk").ok_or("No walk")?;
        bend(a, Bend::Skate);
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

fn bone<'a>(r: &'a Runtime, name: &str) -> Option<&'a Bone> { r.bones.iter().find(|b| b.name == name) }
fn bend(a: &mut Animation, how: Bend) {
    let drop = |a: &mut Animation, times: &[f32]| for t in &mut a.tracks { t.keys.retain(|k| !times.iter().any(|x| (k.time - x).abs() < 0.01)); };
    let name = |id: &str| book().project.scene.bone(id).map_or("", |b| b.name.as_str()).to_owned();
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
            let rest = book().project.scene.bone(&t.bone).map_or(0., |b| b.rest.get(t.property));
            for k in &mut t.keys { if t.property == Property::Y { k.value = rest + 14.; } else if n == "Chest" { k.value = rest; } else { k.value = rest + (k.value - rest) * 0.62; } }
        },
        Bend::NoCrouch => drop(a, &[0.2]),
        Bend::NoWind => {
            drop(a, &[0.2, 0.3, 0.5]);
            for t in &mut a.tracks { for k in &mut t.keys { if (k.time - 0.4).abs() < 0.01 { k.interpolation = Interpolation::Linear; } } }
        }
    }
}
/// How fast the foot on the ground goes back, in units a second: how fast he has to go forward.
pub fn pace(clip: &str) -> f32 {
    let b = book();
    let Some(a) = b.project.scene.animations.iter().find(|a| a.name == clip) else { return 0. };
// Heel and toe of each foot. The one that is lowest is the one that stands.
    let soles: Vec<(usize, Vec2)> = [("Foot near", 0.), ("Foot far", 70.)].iter().flat_map(|(n, x)| {
        let i = b.rig.by_id[&bone(&b.project.scene, n).unwrap().id];
        [376., 498.].map(|at| (i, b.rig.bind_world[i].inverse().transform_point2(Vec2::new((at + x) * 0.72, GROUND))))
    }).collect();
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

fn check(s: &Seen, ask: Ask) -> Check {
    let b = book();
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
        Ask::Hips(c, t) => {
            let (Some(p), Some(q)) = (s.pose(c, t), mine.pose(c, t)) else { return no_clip(c) };
            let (Some(now), Some(rest), Some(want), Some(base)) = (s.place(&p, "Hips"), s.rest("Hips"), mine.place(&q, "Hips"), mine.rest("Hips")) else { return Check::Not };
            let (d, goal) = (now - rest, want - base);
            let keyed = s.clip(c).is_some_and(|a| a.tracks.iter().any(|k| s.r.bone(&k.bone).is_some_and(|b| b.name == "Hips") && k.property == Property::Y && k.keys.iter().any(|k| (k.time - t).abs() < 0.021)));
            let off = goal - d;
            if off.y.abs() <= 6. && off.x.abs() < 18. && (keyed || t < 0.01) { return Check::Done; }
            if !keyed { return Check::Not; }
            Check::At(say(format!("Still {:.0} pixels off. Move the hips {}.", off.length(), whereto(off)), format!("Còn lệch {:.0} pixel. Kéo hông {}.", off.length(), whereto(off))), "Hips".into())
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
            let other = |n: &str| if !swap { n.to_owned() } else if let Some(x) = n.strip_suffix(" near") { format!("{x} far") } else if let Some(x) = n.strip_suffix(" far") { format!("{x} near") } else { n.to_owned() };
            for b in &s.r.bones {
                let (Some(x), Some(y)) = (s.turn(&p, &b.name), s.turn(&q, &other(&b.name))) else { continue };
                // The staff hangs on one hand only, so after a swap it is set upright by hand or not at all.
                if swap && b.name == "Staff" { continue; }
                if (x - y).abs() > 6. {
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
        _ => Check::Not,
    }
}
fn upper(s: &str) -> String { let mut c = s.chars(); c.next().map_or(String::new(), |f| f.to_uppercase().collect::<String>() + c.as_str()) }

/// Does a step for the learner, the way it is done in the finished Pip.
pub fn solve(p: &mut Project, ask: Ask) -> Result<()> {
    let b = book();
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
        Ask::Pose(c, t, names) => for n in names { set(p, c, t, n, &[Property::Rotation])?; },
        Ask::Paste(c, from, t, swap) => {
            let cid = clip(p, c)?;
            let mut a = p.scene.animation(&cid).unwrap().clone();
            Keys::pose(&p.scene, &a, from).put(&p.scene, &mut a, t, if swap { Flip::Swap } else { Flip::No })?;
            *p.scene.animation_mut(&cid).unwrap() = a;
        }
        Ask::Speed(c, at, v) => { let cid = clip(p, c)?; for k in p.scene.animation_mut(&cid).unwrap().tracks.iter_mut().flat_map(|t| &mut t.keys) { if at.is_none_or(|t| (k.time - t).abs() < 0.021) { v.set(k); } } }
        Ask::Late(c, n, t) => { let (id, cid) = (theirs(p, n)?.0, clip(p, c)?); for k in p.scene.animation_mut(&cid).unwrap().tracks.iter_mut().filter(|x| x.bone == id).flat_map(|x| &mut x.keys) { if (k.time - t).abs() < 0.021 { k.time = t + 0.2; } } }
        Ask::Sway(n) => { let id = theirs(p, n)?.0; p.scene.sway.retain(|s| s.bone != id); p.scene.sway.push(if n == "Hat" { Sway::hair(&id) } else { Sway::cloth(&id) }); }
        Ask::Event(c, n, t) => { let cid = clip(p, c)?; let a = p.scene.animation_mut(&cid).unwrap(); a.events.retain(|e| e.name != n); a.events.push(Event { time: t, name: n.into(), value: String::new() }); }
        _ => return Err("This one is for you.".into()),
    }
    p.scene.synchronize_version();
    Ok(())
}
pub fn can_solve(ask: Ask) -> bool { !matches!(ask, Ask::Play(_) | Ask::Scrub(..) | Ask::Pull | Ask::Undo | Ask::Setup | Ask::Save | Ask::Godot | Ask::Script) }
/// The clip and the time a step is about.
pub fn spot(ask: Ask) -> Option<(&'static str, f32)> {
    Some(match ask {
        Ask::Breath => ("Idle", 1.), Ask::Turn(c, t, ..) | Ask::Hips(c, t) | Ask::Pose(c, t, _) | Ask::Paste(c, _, t, _) | Ask::Event(c, _, t) => (c, t),
        Ask::Speed(c, t, _) => (c, t.unwrap_or(0.)), Ask::Late(c, ..) | Ask::Play(c) => (c, 0.),
        _ => return None,
    })
}

/// One lesson under way in the open file.
pub struct Session { pub lesson: usize, pub step: usize, pub done: bool, doc: u64, from: u64, sent: u64, time: f32, played: f32, pub note: Option<String>, pub at: Option<String>, pub confirmed: bool }
impl Session {
    pub fn new(e: &Editor, lesson: usize) -> Self {
        let (doc, rev, _) = e.course_stamp();
        Self { lesson, step: 0, done: false, doc, from: rev, sent: e.course_sent(), time: e.time, played: 0., note: None, at: None, confirmed: false }
    }
    pub fn same_doc(&self, e: &Editor) -> bool { e.course_stamp().0 == self.doc }
    pub fn plan(&self) -> &'static Lesson { &LESSONS[self.lesson] }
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
            _ => check(&Seen { r: &e.project.scene, rig: &e.rig }, ask),
        }
    }
    pub fn update(&mut self, e: &Editor) {
        let steps = self.plan().steps;
        let still = !e.busy() && !e.course_edit_in_progress() && e.canvas_drag.is_none() && e.timeline_drag.is_none();
        if self.done { self.time = e.time; return; }
        // What was done and is undone again is next again. What was only looked at stays looked at.
        if still { for k in 0..self.step { if can_solve(steps[k].ask) && !matches!(check(&Seen { r: &e.project.scene, rig: &e.rig }, steps[k].ask), Check::Done) && !softened(steps, k) { self.step = k; break; } } }
        for _ in 0..steps.len() {
            (self.note, self.at) = (None, None);
            match self.step_ok(e, steps[self.step].ask) {
                Check::Done if still => { self.played = 0.; if matches!(steps[self.step].ask, Ask::Pull) || !can_solve(steps[self.step].ask) { self.step += 1; if self.step == steps.len() { self.step -= 1; self.done = true; } break; } self.step += 1; if self.step == steps.len() { self.step -= 1; self.done = true; break; } }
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
        Some(match self.plan().steps[self.step].ask { Ask::Play(_) | Ask::Scrub(..) | Ask::Clip(..) | Ask::Paste(..) | Ask::Speed(..) | Ask::Late(..) | Ask::Event(..) => Focus::Timeline, Ask::Setup | Ask::Save | Ask::Godot => Focus::Header, Ask::Sway(_) | Ask::Tie(_) => Focus::Inspector, Ask::Script => return None, _ => Focus::Canvas })
    }
    /// Where the next bone goes.
    pub fn guide(&self) -> Option<(Vec2, Vec2)> {
        let Ask::Bone(n) = self.plan().steps[self.step].ask else { return None };
        let b = book();
        let x = bone(&b.project.scene, n)?;
        let m = b.rig.bind_world[b.rig.by_id[&x.id]];
        (!self.done).then(|| (m.translation, m.transform_point2(Vec2::new(x.length, 0.))))
    }
    pub fn away(&self, e: &Editor) -> Option<(&'static str, f32)> {
        let ask = self.plan().steps[self.step].ask;
        let (c, t) = spot(ask)?;
        let right = e.mode == Mode::Animate && e.current_animation().is_some_and(|a| a.name == c);
        let loose = matches!(ask, Ask::Play(_) | Ask::Late(..) | Ask::Speed(_, None, _));
        (!self.done && e.project.scene.animations.iter().any(|a| a.name == c) && !(right && (loose || (e.time - t).abs() < 0.02))).then_some((c, t))
    }
}
/// A later step may change what an earlier one asked for.
fn softened(steps: &[super::pip_plan::Step], k: usize) -> bool {
    let (Some((c, t)), true) = (spot(steps[k].ask), matches!(steps[k].ask, Ask::Turn(..) | Ask::Breath)) else { return false };
    steps[k + 1..].iter().any(|s| matches!(s.ask, Ask::Late(d, n, u) if d == c && (u - t).abs() < 0.01 && matches!(steps[k].ask, Ask::Turn(_, _, names, ..) if names.contains(&n))))
}

/// Whether the open file is a Pip this lesson can go on with.
pub fn fits(e: &Editor, lesson: usize) -> bool {
    let (b, r) = (book(), &e.project.scene);
    let pictures = b.project.scene.slots.iter().filter(|s| r.slots.iter().any(|x| x.name == s.name)).count();
    if lesson == 0 || pictures + 2 < b.project.scene.slots.len() { return false; }
    // What already holds this lesson has nothing left to do in it.
    let seen = Seen { r, rig: &e.rig };
    let steps = LESSONS[lesson].steps;
    let mut work = steps.iter().enumerate().filter(|(k, s)| can_solve(s.ask) && !softened(steps, *k)).peekable();
    if work.peek().is_some() && work.all(|(_, s)| matches!(check(&seen, s.ask), Check::Done)) { return false; }
    let bones = b.project.scene.bones.iter().all(|x| bone(r, &x.name).is_some() || lesson == 1 && x.name.contains("arm near"));
    let has = |c: &str| r.animations.iter().any(|a| a.name == c);
    bones && match LESSONS[lesson].id { "pip-walk2" => has("Walk"), "pip-godot" => ["Idle", "Walk", "Run", "Jump", "Attack"].iter().all(|c| has(c)), "pip-sway" => has("Idle"), _ => true }
}

/// The pose to reach, as a shadow.
#[derive(Clone)]
/// The last of each part: whether it belongs to the arm or leg nearest to the viewer.
pub struct Ghost { pub parts: Arc<Vec<(egui::TextureId, Vec<Vec2>, Vec<Vec2>, Vec<u32>, bool)>>, key: (usize, usize) }

struct Small { a: Animation, swing: Option<Swing>, still: bool, pose: Pose, draw: DrawList }
/// Pictures for the small figures and the shadow.
pub struct Stage { art: HashMap<String, (egui::TextureHandle, egui::TextureHandle)>, lesson: usize, small: Vec<Small>, clock: f32, ghost: Option<Ghost> }
impl Stage {
    pub fn new(ctx: &egui::Context) -> Self {
        let o = egui::TextureOptions { mipmap_mode: Some(egui::TextureFilter::Linear), ..egui::TextureOptions::LINEAR };
        let art = book().project.textures.iter().filter_map(|(n, t)| {
            let img = t.decode().ok()?;
            let size = [img.width() as usize, img.height() as usize];
            let white: Vec<u8> = img.pixels().flat_map(|p| [255, 255, 255, p.0[3]]).collect();
            Some((n.clone(), (ctx.load_texture(format!("pip-{n}"), egui::ColorImage::from_rgba_unmultiplied(size, img.as_raw()), o), ctx.load_texture(format!("pip-shadow-{n}"), egui::ColorImage::from_rgba_unmultiplied(size, &white), o))))
        }).collect();
        Self { art, lesson: usize::MAX, small: vec![], clock: 0., ghost: None }
    }
    fn set(&mut self, lesson: usize, shows: &[Show]) {
        if self.lesson == lesson { return; }
        let b = book();
        (self.lesson, self.clock) = (lesson, 0.);
        self.small = shows.iter().map(|s| {
            let mut a = b.project.scene.animations.iter().find(|a| a.name == s.clip).unwrap().clone();
            bend(&mut a, s.bend);
            Small { a, swing: None, still: matches!(s.bend, Bend::Stiff), pose: Pose::default(), draw: DrawList::new(&b.project.scene, &b.rig, None) }
        }).collect();
    }
    /// The small figures, side by side.
    pub fn show(&mut self, ui: &mut Ui, lesson: usize, shows: &[Show], calm: bool) {
        self.set(lesson, shows);
        if shows.is_empty() { return; }
        let (b, t) = (book(), theme());
        let dt = if calm { 0. } else { ui.ctx().input(|i| i.stable_dt).min(0.1) };
        self.clock += dt;
        let w = ((ui.available_width() - 6. * (shows.len() - 1) as f32) / shows.len() as f32).max(40.);
        let h = (w * 1.28).clamp(112., 168.);
        let words: Vec<_> = shows.iter().map(|s| ui.painter().layout(s.say.s().into(), font(11.5), t.dim, w - 18.)).collect();
        let foot = words.iter().map(|g| g.size().y).fold(0., f32::max) + 8.;
        let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), h + foot), Sense::hover());
        for (k, (s, show)) in self.small.iter_mut().zip(shows).enumerate() {
            let card = Rect::from_min_size(r.min + vec2(k as f32 * (w + 6.), 0.), vec2(w, h));
            let p = ui.painter().with_clip_rect(card.intersect(ui.clip_rect()));
            p.rect_filled(card, 9., t.raised);
            let wide = show.clip == "Attack";
            let scale = (h - 22.) / if wide { 1000. } else { 815. };
            let (x, ground) = (card.center().x - if wide { 75. * scale } else { 0. }, card.bottom() - 13.);
            // A clip that runs once rests a moment before it comes again.
            let round = if s.a.looping { s.a.duration } else { s.a.duration + 0.7 };
            let time = if calm { s.a.duration * if s.a.looping { 0.02 } else { 0.25 } } else { (self.clock % round).min(s.a.duration) };
            b.rig.evaluate_into(&b.project.scene, Some(&s.a), time, false, &mut s.pose);
            if !s.still && !calm { let g = s.swing.get_or_insert_with(|| Swing::new(&b.project.scene, &b.rig)); g.go(&b.project.scene, &b.rig, &mut s.pose, dt, 0.5); }
            s.draw.deform(&b.project.scene, &s.pose);
            // The ground goes by as fast as his feet push it back.
            p.hline(card.x_range(), ground, egui::Stroke::new(1., t.line));
            let speed = match show.clip { "Walk" | "Run" => pace_of(show.clip), _ => 0. };
            let gap = 34.;
            let slide = (self.clock * speed * scale).rem_euclid(gap);
            let mut q = card.left() - slide;
            while q < card.right() { p.line_segment([pos2(q, ground + 4.), pos2(q + 9., ground + 4.)], egui::Stroke::new(1.5, t.line)); q += gap; }
            let lift = if show.clip == "Jump" && !calm { leap(time) * 150. } else { 0. };
            let at = |v: Vec2| pos2(x + (v.x - 335.) * scale, ground + (v.y - GROUND - lift) * scale);
            for d in s.draw.items.iter().filter(|d| d.visible && d.color[3] > 0.) {
                let Some((tex, _)) = self.art.get(&b.project.scene.attachments[d.attachment].texture) else { continue };
                let (pos, uv, tri) = d.render_geometry();
                let mut m = egui::Mesh::with_texture(tex.id());
                m.vertices.extend(pos.iter().zip(uv).map(|(&v, &u)| egui::epaint::Vertex { pos: at(v), uv: pos2(u.x, u.y), color: Color32::WHITE }));
                m.indices.extend_from_slice(tri);
                p.add(egui::Shape::mesh(m));
            }
            let g = words[k].clone();
            let mark = match show.good { Some(true) => Some((icons::CHECK, t.good)), Some(false) => Some((icons::X, t.bad)), None => None };
            let wide = g.size().x + if mark.is_some() { 16. } else { 0. };
            let left = card.center().x - wide / 2.;
            let p = ui.painter();
            if let Some((i, c)) = mark { i.paint(p, pos2(left + 5., card.bottom() + 11.), 11., false, c); }
            p.galley(pos2(left + wide - g.size().x, card.bottom() + 4.), g, t.dim);
        }
        if !calm { ui.ctx().request_repaint(); }
    }
    /// The pose the learner works towards, when the clip and the time are right.
    pub fn ghost(&mut self, s: &Session, e: &Editor) -> Option<Ghost> {
        let step = &s.plan().steps[s.step];
        let (c, t) = match step.ask { Ask::Hips(c, t) | Ask::Pose(c, t, _) => (c, t), _ => return None };
        if s.done || e.playing || s.away(e).is_some() { return None; }
        let key = (s.lesson, s.step);
        if self.ghost.as_ref().is_none_or(|g| g.key != key) {
            let b = book();
            let pose = b.rig.evaluate(&b.project.scene, b.project.scene.animations.iter().find(|a| a.name == c), t, false);
            let mut draw = DrawList::new(&b.project.scene, &b.rig, None);
            draw.deform(&b.project.scene, &pose);
            let parts = draw.items.iter().filter(|d| d.visible).filter_map(|d| { let (_, tex) = self.art.get(&b.project.scene.attachments[d.attachment].texture)?; let (p, u, i) = d.render_geometry(); Some((tex.id(), p.to_vec(), u.to_vec(), i.to_vec(), b.project.scene.slots[d.slot].name.ends_with("near"))) }).collect();
            self.ghost = Some(Ghost { parts: Arc::new(parts), key });
        }
        self.ghost.clone()
    }
}
fn pace_of(clip: &str) -> f32 { static P: OnceLock<[f32; 2]> = OnceLock::new(); let p = P.get_or_init(|| [pace("Walk"), pace("Run")]); if clip == "Run" { p[1] } else { p[0] } }
/// How high he is in the small picture of the jump, from 0 to 1.
fn leap(t: f32) -> f32 { let u = (t - 0.3) / 0.36; if (0. ..1.).contains(&u) { 4. * u * (1. - u) } else { 0. } }

/// The bone a part of Pip hangs on.
pub fn parent(name: &str) -> Option<String> { let r = &book().project.scene; r.bone(bone(r, name)?.parent.as_ref()?).map(|b| b.name.clone()) }
pub fn locate(e: &Editor, name: &str) -> Option<Locate> { bone(&e.project.scene, name).map(|b| Locate::Bone(b.id.clone())) }

#[cfg(test)]
mod tests {
    use super::*;
    fn ok(p: &Project, ask: Ask) -> bool { let rig = p.scene.validate().unwrap(); matches!(check(&Seen { r: &p.scene, rig: &rig }, ask), Check::Done) }
    #[test]
    fn every_step_starts_open_and_can_be_done() {
        for (k, l) in LESSONS.iter().enumerate() {
            let mut p = start(k).unwrap();
            assert_eq!(p.scene.bones.len() + if k == 1 { 2 } else { 0 }, book().project.scene.bones.len());
            for (i, s) in l.steps.iter().enumerate().filter(|(_, s)| can_solve(s.ask)) {
                assert!(!ok(&p, s.ask), "{} step {} is done before it starts", l.id, i + 1);
                solve(&mut p, s.ask).unwrap();
                p.validate().unwrap();
                let rig = p.scene.validate().unwrap();
                if let Check::Hint(t) | Check::At(t, _) = check(&Seen { r: &p.scene, rig: &rig }, s.ask) { panic!("{} step {}: {t}", l.id, i + 1); }
                assert!(ok(&p, s.ask), "{} step {} is not done", l.id, i + 1);
            }
            for (i, s) in l.steps.iter().enumerate().filter(|(i, s)| can_solve(s.ask) && !softened(l.steps, *i)) { assert!(ok(&p, s.ask), "{} step {} is undone by a later one", l.id, i + 1); }
        }
    }
    #[test]
    fn his_feet_give_the_speed() {
        let (w, r) = (pace("Walk"), pace("Run"));
        assert!(w > 100. && r > w * 1.5, "{w} {r}");
        assert!(!script().contains(":= 0.0"));
        println!("{}", script());
        for l in LESSONS { for t in [l.name, l.goal, l.idea, l.end].into_iter().chain(l.steps.iter().flat_map(|s| [s.name, s.act, s.why])).chain(l.shows.iter().map(|s| s.say)) { assert!(!t.0.is_empty() && !t.1.is_empty() && !t.1.contains('—') && !t.0.contains('—')); } }
    }
}
