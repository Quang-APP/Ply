//! Builds assets/course/Pip.ply, the finished figure of the course, out of the pictures in assets/course/pip.
//! Every pose is written down here as angles away from the rest pose, in degrees; positive turns clockwise.
//! cargo run --no-default-features --example make_pip
use glam::Vec2;
use ply::{clips::Speed, document::*, model::*, sway::Sway};
use std::path::Path;

const S: f32 = 0.72;
const GROUND: f32 = 1014.;
/// Name, parent, from, to, in the units of the drawing.
const BONES: [(&str, &str, [f32; 2], [f32; 2]); 18] = [
    ("Hips", "Root", [450., 745.], [450., 655.]), ("Chest", "Hips", [450., 655.], [450., 535.]),
    ("Scarf", "Chest", [402., 545.], [308., 592.]), ("Scarf 2", "Scarf", [308., 592.], [212., 598.]),
    ("Head", "Chest", [452., 520.], [452., 340.]), ("Hat", "Head", [430., 205.], [330., 108.]), ("Hat 2", "Hat", [330., 108.], [212., 196.]),
    ("Upper arm far", "Chest", [500., 574.], [536., 664.]), ("Lower arm far", "Upper arm far", [536., 664.], [578., 750.]), ("Staff", "Lower arm far", [578., 750.], [607., 440.]),
    ("Upper arm near", "Chest", [398., 578.], [366., 676.]), ("Lower arm near", "Upper arm near", [366., 676.], [406., 772.]),
    ("Upper leg far", "Hips", [486., 738.], [486., 846.]), ("Lower leg far", "Upper leg far", [486., 846.], [483., 948.]), ("Foot far", "Lower leg far", [483., 948.], [552., 1000.]),
    ("Upper leg near", "Hips", [416., 738.], [416., 846.]), ("Lower leg near", "Upper leg near", [416., 846.], [413., 948.]), ("Foot near", "Lower leg near", [413., 948.], [482., 1000.]),
];
/// Which bone holds a picture.
fn holder(n: &str) -> &str { match n { "Body" => "Chest", "Scarf end" => "Scarf", "Scarf" => "Chest", "Hat tip" => "Hat", "Hat" => "Head", n => n } }

type Pose<'a> = &'a [(&'a str, f32)];
/// `hips`: how far above the height that puts his lowest foot on the ground. `plant`: the near foot stays where it stands at rest.
struct Key<'a> { t: f32, pose: Pose<'a>, hips: f32, feet: bool, plant: bool }

fn main() {
    let dir = Path::new("assets/course/pip");
    let parts: Vec<(String, String, f32, f32)> = serde_json::from_slice(&std::fs::read(dir.join("parts.json")).unwrap()).unwrap();
    let mut p = Project::empty("Pip", Canvas { width: (900. * S) as u32, height: (1120. * S) as u32, ..Default::default() });
    let root = p.scene.bones[0].id.clone();
    p.move_root(Vec2::new(450., GROUND) * S);
    let mut id = std::collections::HashMap::from([("Root", root.clone())]);
    for (n, up, a, b) in BONES { let b = p.add_bone(n.into(), Some(id[up].clone()), Vec2::from_array(a) * S, Vec2::from_array(b) * S).unwrap(); id.insert(n, b); }
    for (n, file, x, y) in &parts {
        let tex = Texture::from_file(&dir.join(file)).unwrap();
        let (slot, _) = p.add_image(n.clone(), &root, tex, Transform::at(*x - 450. * S, *y - GROUND * S, 0.), true).unwrap();
        p.rebind_slot(&slot, &id[holder(n)]).unwrap();
    }
    // What bends gets a net.
    for (slot, bones) in [("Hat tip", ["Hat", "Hat 2"]), ("Scarf end", ["Scarf", "Scarf 2"])] {
        let s = p.scene.slots.iter().find(|s| s.name == slot).unwrap().id.clone();
        let a = p.scene.attachments.iter().find(|a| a.slot == s).unwrap().clone();
        let img = p.textures[&a.texture].decode().unwrap();
        p.scene.attachments.iter_mut().find(|x| x.id == a.id).unwrap().mesh = Some(ply::templates::shape_mesh(&img, 2).unwrap());
        p.weights_of(&a.id, Some(&bones.map(|b| id[b].clone()))).unwrap();
    }
    p.scene.sway = vec![Sway { soft: 0.45, bounce: 0.5, ..Sway::hair(&id["Hat"]) }, Sway { soft: 0.5, weight: 0.3, wind: -0.1, ..Sway::cloth(&id["Scarf"]) }];

    // The sole of the lowest foot, seen from the root, for a pose.
    let low = |p: &Project, a: &Animation, t: f32| {
        let rig = p.scene.validate().unwrap();
        let q = rig.evaluate(&p.scene, Some(a), t, false);
        ["Foot far", "Foot near"].iter().flat_map(|f| { let (i, x) = (rig.by_id[&id[f]], if *f == "Foot far" { 70. } else { 0. }); [[374., 1014.], [500., 1014.]].map(|v| { let rest = rig.bind_world[i].inverse().transform_point2(Vec2::new(v[0] + x, v[1]) * S); q.world[i].transform_point2(rest).y }) }).fold(f32::MIN, f32::max)
    };
    let toe = |p: &Project, a: Option<&Animation>, t: f32| {
        let rig = p.scene.validate().unwrap();
        let i = rig.by_id[&id["Foot near"]];
        let rest = rig.bind_world[i].inverse().transform_point2(Vec2::new(480., 1014.) * S);
        rig.evaluate(&p.scene, a, t, false).world[i].transform_point2(rest).x
    };
    let clip = |p: &mut Project, name: &str, seconds: f32, looping: bool, keys: &[Key], ease: bool| {
        let aid = p.add_animation(name, seconds).unwrap();
        let mut a = p.scene.animation(&aid).unwrap().clone();
        a.looping = looping;
        let mut used: Vec<&str> = keys.iter().flat_map(|k| k.pose.iter().map(|x| x.0)).collect();
        used.sort(); used.dedup();
        let rest = |p: &Project, n: &str| p.scene.bone(&id[n]).unwrap().rest;
        for k in keys {
            for n in &used { let d = k.pose.iter().find(|x| x.0 == *n).map_or(0., |x| x.1); a.set_key(&id[n], Property::Rotation, k.t, rest(p, n).rotation + d.to_radians()).unwrap(); }
            a.set_key(&id["Hips"], Property::Y, k.t, rest(p, "Hips").y).unwrap();
            if k.plant || keys.iter().any(|k| k.plant) {
                a.set_key(&id["Hips"], Property::X, k.t, rest(p, "Hips").x).unwrap();
                let off = if k.plant { toe(p, None, 0.) - toe(p, Some(&a), k.t) } else { 0. };
                a.set_key(&id["Hips"], Property::X, k.t, rest(p, "Hips").x + off).unwrap();
            }
            let lift = if k.feet { GROUND * S - low(p, &a, k.t) } else { 0. };
            a.set_key(&id["Hips"], Property::Y, k.t, rest(p, "Hips").y + lift - k.hips * S).unwrap();
        }
        if ease { for t in &mut a.tracks { for k in &mut t.keys { k.interpolation = Interpolation::Bezier; k.curve = [0.4, 0., 0.6, 1.]; } } }
        *p.scene.animation_mut(&aid).unwrap() = a;
        aid
    };
    /// The same pose with near and far swapped.
    fn other(p: Pose<'static>) -> Vec<(&'static str, f32)> {
        const N: [(&str, &str); 5] = [("Upper arm near", "Upper arm far"), ("Lower arm near", "Lower arm far"), ("Upper leg near", "Upper leg far"), ("Lower leg near", "Lower leg far"), ("Foot near", "Foot far")];
        p.iter().map(|(n, v)| (N.iter().find_map(|(a, b)| if a == n { Some(*b) } else if b == n { Some(*a) } else { None }).unwrap_or(n), *v)).collect()
    }

    // Standing and breathing: small, slow, and not everything at once.
    let idle = clip(&mut p, "Idle", 2., true, &[
        Key { t: 0., pose: &[], hips: 0., feet: true, plant: false },
        Key { t: 1., pose: &[("Head", -2.5), ("Upper arm near", 5.), ("Lower arm near", -4.), ("Upper arm far", -4.), ("Lower arm far", 2.), ("Staff", 2.)], hips: 0., feet: true, plant: false },
        Key { t: 2., pose: &[], hips: 0., feet: true, plant: false },
    ], true);
    let x = p.scene.bone(&id["Chest"]).unwrap().rest.x;
    let a = p.scene.animation_mut(&idle).unwrap();
    for (t, up) in [(0., 0.), (1., 7.), (2., 0.)] { a.set_key(&id["Chest"], Property::X, t, x + up).unwrap(); }
    for t in &mut a.tracks {
        if t.bone == id["Head"] { t.keys[1].time = 1.2; }
        for k in &mut t.keys { k.interpolation = Interpolation::Bezier; k.curve = [0.4, 0., 0.6, 1.]; }
    }

    let contact: Pose<'static> = &[("Chest", 3.), ("Head", -2.), ("Upper leg near", -33.), ("Lower leg near", 5.), ("Foot near", -5.), ("Upper leg far", 31.), ("Lower leg far", 28.), ("Foot far", 4.), ("Upper arm near", 26.), ("Lower arm near", -12.), ("Upper arm far", -16.), ("Lower arm far", -14.), ("Staff", 20.)];
    let pass: Pose<'static> = &[("Chest", 2.), ("Head", -1.), ("Upper leg near", -1.), ("Lower leg near", 2.), ("Foot near", -1.), ("Upper leg far", -30.), ("Lower leg far", 78.), ("Foot far", -22.), ("Upper arm near", 4.), ("Lower arm near", -14.), ("Upper arm far", 2.), ("Lower arm far", -10.), ("Staff", 6.)];
    // The staff stays upright whatever the arm does: it turns back by as much as the arm turns.
    let upright = |mut p: Vec<(&'static str, f32)>, lean: f32| { let sum: f32 = p.iter().filter(|x| ["Chest", "Upper arm far", "Lower arm far"].contains(&x.0)).map(|x| x.1).sum(); for x in &mut p { if x.0 == "Staff" { x.1 = lean - sum; } } p };
    let (c2, p2) = (upright(other(contact), 2.), upright(other(pass), 0.));
    let (c1, p1) = (upright(contact.to_vec(), -3.), upright(pass.to_vec(), 0.));
    clip(&mut p, "Walk", 0.8, true, &[
        Key { t: 0., pose: &c1, hips: 0., feet: true, plant: false }, Key { t: 0.2, pose: &p1, hips: 0., feet: true, plant: false },
        Key { t: 0.4, pose: &c2, hips: 0., feet: true, plant: false }, Key { t: 0.6, pose: &p2, hips: 0., feet: true, plant: false },
        Key { t: 0.8, pose: &c1, hips: 0., feet: true, plant: false },
    ], false);

    // Both feet off the ground at the long pose, the weight caught on a bent knee in between.
    let fly: Pose<'static> = &[("Chest", 13.), ("Head", -7.), ("Upper leg near", -58.), ("Lower leg near", 52.), ("Foot near", -6.), ("Upper leg far", 36.), ("Lower leg far", 26.), ("Foot far", 34.), ("Upper arm near", 48.), ("Lower arm near", -62.), ("Upper arm far", -36.), ("Lower arm far", -50.), ("Staff", 62.)];
    let land: Pose<'static> = &[("Chest", 11.), ("Head", -6.), ("Upper leg near", -34.), ("Lower leg near", 62.), ("Foot near", -28.), ("Upper leg far", -4.), ("Lower leg far", 96.), ("Foot far", 20.), ("Upper arm near", 8.), ("Lower arm near", -66.), ("Upper arm far", 0.), ("Lower arm far", -52.), ("Staff", 50.)];
    let (f2, l2) = (upright(other(fly), 34.), upright(other(land), 40.));
    let (f1, l1) = (upright(fly.to_vec(), 34.), upright(land.to_vec(), 40.));
    clip(&mut p, "Run", 0.6, true, &[
        Key { t: 0., pose: &f1, hips: 58., feet: true, plant: false }, Key { t: 0.1, pose: &l1, hips: 0., feet: true, plant: false },
        Key { t: 0.3, pose: &f2, hips: 58., feet: true, plant: false }, Key { t: 0.4, pose: &l2, hips: 0., feet: true, plant: false },
        Key { t: 0.6, pose: &f1, hips: 58., feet: true, plant: false },
    ], false);

    let crouch: Pose = &[("Hips", 0.), ("Chest", 24.), ("Head", -12.), ("Upper leg near", -62.), ("Lower leg near", 88.), ("Foot near", -26.), ("Upper leg far", -62.), ("Lower leg far", 88.), ("Foot far", -26.), ("Upper arm near", 52.), ("Lower arm near", -14.), ("Upper arm far", 42.), ("Lower arm far", -24.), ("Staff", -6.)];
    let stretch: Pose = &[("Chest", -4.), ("Head", 4.), ("Upper leg near", 10.), ("Lower leg near", 6.), ("Foot near", 40.), ("Upper leg far", 4.), ("Lower leg far", 10.), ("Foot far", 40.), ("Upper arm near", -118.), ("Lower arm near", -24.), ("Upper arm far", -78.), ("Lower arm far", -24.), ("Staff", 88.)];
    let tuck: Pose = &[("Chest", 10.), ("Head", -4.), ("Upper leg near", -64.), ("Lower leg near", 78.), ("Foot near", 10.), ("Upper leg far", -38.), ("Lower leg far", 70.), ("Foot far", 16.), ("Upper arm near", -76.), ("Lower arm near", -34.), ("Upper arm far", -56.), ("Lower arm far", -34.), ("Staff", 74.)];
    let reach: Pose = &[("Chest", 2.), ("Head", 6.), ("Upper leg near", -18.), ("Lower leg near", 14.), ("Foot near", 8.), ("Upper leg far", -6.), ("Lower leg far", 16.), ("Foot far", 12.), ("Upper arm near", -104.), ("Lower arm near", -18.), ("Upper arm far", -70.), ("Lower arm far", -20.), ("Staff", 80.)];
    let jump = clip(&mut p, "Jump", 1., false, &[
        Key { t: 0., pose: &[], hips: 0., feet: true, plant: false }, Key { t: 0.2, pose: crouch, hips: 0., feet: true, plant: true }, Key { t: 0.3, pose: stretch, hips: 0., feet: true, plant: true },
        Key { t: 0.5, pose: tuck, hips: 30., feet: false, plant: false }, Key { t: 0.6, pose: reach, hips: 0., feet: true, plant: true }, Key { t: 0.7, pose: crouch, hips: 0., feet: true, plant: true }, Key { t: 1., pose: &[], hips: 0., feet: true, plant: false },
    ], false);
    ease(&mut p, &jump, &[(0.3, Speed::SlowEnd), (0.5, Speed::SlowStart)]);

    let ready: Pose = &[("Chest", 4.), ("Upper leg near", -20.), ("Lower leg near", 24.), ("Foot near", -4.), ("Upper leg far", -12.), ("Lower leg far", 24.), ("Foot far", -12.), ("Upper arm near", 14.), ("Lower arm near", -52.), ("Upper arm far", -6.), ("Lower arm far", -24.), ("Staff", 16.)];
    let wind: Pose = &[("Hips", 0.), ("Chest", -16.), ("Head", 8.), ("Upper leg near", -36.), ("Lower leg near", 46.), ("Foot near", -10.), ("Upper leg far", -52.), ("Lower leg far", 36.), ("Foot far", -2.), ("Upper arm near", -34.), ("Lower arm near", -60.), ("Upper arm far", -152.), ("Lower arm far", -46.), ("Staff", 92.)];
    let strike: Pose = &[("Hips", 0.), ("Chest", 24.), ("Head", -14.), ("Upper leg near", 40.), ("Lower leg near", 8.), ("Foot near", 14.), ("Upper leg far", -58.), ("Lower leg far", 54.), ("Foot far", 4.), ("Upper arm near", 62.), ("Lower arm near", -30.), ("Upper arm far", -40.), ("Lower arm far", -12.), ("Staff", 104.)];
    let after: Pose = &[("Hips", 0.), ("Chest", 29.), ("Head", -16.), ("Upper leg near", 42.), ("Lower leg near", 8.), ("Foot near", 16.), ("Upper leg far", -61.), ("Lower leg far", 60.), ("Foot far", 1.), ("Upper arm near", 70.), ("Lower arm near", -30.), ("Upper arm far", -28.), ("Lower arm far", -8.), ("Staff", 112.)];
    let attack = clip(&mut p, "Attack", 0.8, false, &[
        Key { t: 0., pose: ready, hips: 0., feet: true, plant: true }, Key { t: 0.2, pose: wind, hips: 0., feet: true, plant: true }, Key { t: 0.3, pose: wind, hips: 0., feet: true, plant: true },
        Key { t: 0.4, pose: strike, hips: 0., feet: true, plant: true }, Key { t: 0.5, pose: after, hips: 0., feet: true, plant: true }, Key { t: 0.8, pose: ready, hips: 0., feet: true, plant: true },
    ], false);
    ease(&mut p, &attack, &[(0.5, Speed::SlowStart)]);
    p.scene.animation_mut(&attack).unwrap().events.push(Event { time: 0.4, name: "hit".into(), value: String::new() });
    p.scene.synchronize_version();
    p.validate().unwrap();
    let out = std::env::args().nth(1).unwrap_or("assets/course/Pip.ply".into());
    save(Path::new(&out), &p, None).ok().or_else(|| { std::fs::remove_file(&out).unwrap(); save(Path::new(&out), &p, None).ok() }).unwrap();
    if let Some(dir) = std::env::args().nth(2) {
        for a in &p.scene.animations { let m = ply::film::save_gif(&Path::new(&dir).join(format!("{}.gif", a.name)), &p, &ply::film::Shot { clips: vec![&a.id], fps: 24, height: 300, skin: None, ground: Some([250, 250, 250]) }).unwrap(); println!("{} {} {}x{} {}", a.name, m.frames, m.width, m.height, m.bytes); }
    }
}
fn ease(p: &mut Project, clip: &str, at: &[(f32, Speed)]) { for (t, s) in at { for k in p.scene.animation_mut(clip).unwrap().tracks.iter_mut().flat_map(|x| &mut x.keys) { if (k.time - t).abs() < 0.001 { s.set(k); } } } }
trait Root { fn move_root(&mut self, to: Vec2); }
impl Root for Project { fn move_root(&mut self, to: Vec2) { let r = &mut self.scene.bones[0].rest; (r.x, r.y) = (to.x, to.y); } }
