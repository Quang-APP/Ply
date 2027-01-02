//! The figures of the course, finished the way a learner leaves them. Each one is put together when it is first
//! needed, out of Pip's file and the pictures in assets/course. All art here was drawn for Ply.
use glam::Vec2;
use ply::{clipping::ClipWindow, clips::Speed, constraints::*, document::*, mixing::*, model::*, sway::Sway, templates::Template};
use std::sync::OnceLock;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Cast {
    Pip, Moods, Slime, /// Without a net: one stiff picture.
    SlimeStiff, /// With a net, but nothing holds the face together.
    SlimeMelt,
    Feet, /// Without the rule that holds the feet.
    FeetLoose,
    Clothes, Fire, Orbit, Dragon, Portal, /// Without the window.
    PortalOpen,
    Mix, /// His head cut off where the hat begins.
    Cut, CutRound, Cat, /// With its legs on layers of their own.
    CatWalk,
}
pub const CASTS: [Cast; 18] = [Cast::Pip, Cast::Moods, Cast::Slime, Cast::SlimeStiff, Cast::SlimeMelt, Cast::Feet, Cast::FeetLoose, Cast::Clothes, Cast::Fire, Cast::Orbit, Cast::Dragon, Cast::Portal, Cast::PortalOpen, Cast::Mix, Cast::Cut, Cast::CutRound, Cast::Cat, Cast::CatWalk];
pub struct Book {
    pub project: Project,
    pub rig: RigMap,
    /// How the small picture looks at it: the middle, how much of it from top to ground, and the ground.
    pub mid: f32, pub height: f32, pub ground: f32,
    /// Whether there is a ground to stand on.
    pub floor: bool,
}
/// Where Pip stands, in the units of the project.
pub const GROUND: f32 = 1014. * S;
const S: f32 = 0.72;
const PIP: &[u8] = include_bytes!("../../../assets/course/Pip.ply");
macro_rules! art { ($f:literal) => { Texture::from_png(include_bytes!(concat!("../../../assets/course/", $f)).to_vec()) } }

pub fn book(c: Cast) -> &'static Book {
    static ALL: [OnceLock<Book>; CASTS.len()] = [const { OnceLock::new() }; CASTS.len()];
    ALL[c as usize].get_or_init(|| {
        let p = make(c).unwrap_or_else(|e| panic!("{c:?}: {e}"));
        let rig = p.scene.validate().unwrap_or_else(|e| panic!("{c:?}: {e}"));
        let (mid, height, ground, floor) = match c {
            Cast::Slime | Cast::SlimeStiff | Cast::SlimeMelt => (320., 500., 580., true),
            Cast::Dragon => (500., 480., 540., false),
            Cast::Portal | Cast::PortalOpen => (430., 815., GROUND, true),
            Cast::Cat | Cast::CatWalk => (300., 500., 486., true),
            _ => (335., 815., GROUND, true),
        };
        Book { project: p, rig, mid, height, ground, floor }
    })
}
pub fn bone<'a>(r: &'a Runtime, name: &str) -> Option<&'a Bone> { r.bones.iter().find(|b| b.name == name) }
pub fn slot<'a>(r: &'a Runtime, name: &str) -> Option<&'a Slot> { r.slots.iter().find(|b| b.name == name) }
pub fn picture<'a>(r: &'a Runtime, name: &str) -> Option<&'a Attachment> { r.attachments.iter().find(|b| b.name == name) }

type Pose = [(&'static str, f32)];
struct Make(Project);
impl Make {
    fn bone(&self, n: &str) -> Result<Id> { bone(&self.0.scene, n).map(|b| b.id.clone()).ok_or_else(|| format!("No bone {n}")) }
    fn slot(&self, n: &str) -> Result<Id> { slot(&self.0.scene, n).map(|b| b.id.clone()).ok_or_else(|| format!("No slot {n}")) }
    fn pic(&self, n: &str) -> Result<Id> { picture(&self.0.scene, n).map(|b| b.id.clone()).ok_or_else(|| format!("No picture {n}")) }
    fn clip(&mut self, n: &str) -> Result<&mut Animation> { self.0.scene.animations.iter_mut().find(|a| a.name == n).ok_or_else(|| format!("No clip {n}")) }
    fn clip_id(&self, n: &str) -> Result<Id> { self.0.scene.animations.iter().find(|a| a.name == n).map(|a| a.id.clone()).ok_or_else(|| format!("No clip {n}")) }
    fn new_clip(&mut self, n: &str, long: f32, looping: bool) -> Result<()> { let id = self.0.add_animation(n, long)?; self.0.scene.animation_mut(&id).unwrap().looping = looping; Ok(()) }
    fn add(&mut self, n: &str, up: &str, a: [f32; 2], b: [f32; 2]) -> Result<()> { self.0.synchronize_version(); let up = self.bone(up)?; self.0.add_bone(n.into(), Some(up), a.into(), b.into())?; Ok(()) }
    fn key(&mut self, c: &str, t: f32, n: &str, k: Property, off: f32) -> Result<()> {
        let b = bone(&self.0.scene, n).ok_or_else(|| format!("No bone {n}"))?;
        let (id, v) = (b.id.clone(), if matches!(k, Property::ScaleX | Property::ScaleY) { off } else { b.rest.get(k) + off });
        self.clip(c)?.set_key(&id, k, t, v)
    }
    fn pose(&mut self, c: &str, t: f32, p: &Pose) -> Result<()> { for (n, d) in p { self.key(c, t, n, Property::Rotation, d.to_radians())?; } Ok(()) }
    fn put(&mut self, c: &str, t: f32, n: &str, x: f32, y: f32) -> Result<()> { self.key(c, t, n, Property::X, x)?; self.key(c, t, n, Property::Y, y) }
    fn size(&mut self, c: &str, t: f32, n: &str, x: f32, y: f32) -> Result<()> { self.key(c, t, n, Property::ScaleX, x)?; self.key(c, t, n, Property::ScaleY, y) }
    fn ease(&mut self, c: &str, at: Option<f32>, v: Speed) -> Result<()> { for k in self.clip(c)?.tracks.iter_mut().flat_map(|t| &mut t.keys) { if at.is_none_or(|t| (k.time - t).abs() < 0.01) { v.set(k); } } Ok(()) }
    fn swap(&mut self, c: &str, s: &str, t: f32, pic: &str) -> Result<()> { let (s, a) = (self.slot(s)?, self.pic(pic)?); self.clip(c)?.set_attachment(&s, t, Some(a)) }
    /// Puts Pip's lower foot on the ground at a time, `x` to the side of where he stands.
    fn stand(&mut self, c: &str, t: f32, x: f32) -> Result<()> {
        self.put(c, t, "Hips", x, 0.)?;
        self.0.synchronize_version();
        let rig = self.0.scene.validate()?;
        let a = self.0.scene.animations.iter().find(|a| a.name == c).ok_or("No clip")?;
        let q = rig.evaluate(&self.0.scene, Some(a), t, false);
        let low = soles(&self.0.scene, &rig).iter().map(|&(i, v)| q.world[i].transform_point2(v).y).fold(f32::MIN, f32::max);
        self.put(c, t, "Hips", x, GROUND - low)
    }
    fn done(mut self, name: &str) -> Result<Project> { self.0.name = name.into(); self.0.synchronize_version(); self.0.validate()?; Ok(self.0) }
}
/// Heel and toe of both feet, seen from their bones.
pub fn soles(r: &Runtime, rig: &RigMap) -> Vec<(usize, Vec2)> {
    let x0 = bone(r, "Root").map_or(0., |b| b.rest.x - 450. * S);
    [("Foot near", 0.), ("Foot far", 70.)].iter().filter_map(|(n, x)| Some((*rig.by_id.get(&bone(r, n)?.id)?, *x))).flat_map(|(i, x)| [376., 498.].map(|at| (i, rig.bind_world[i].inverse().transform_point2(Vec2::new((at + x) * S + x0, GROUND))))).collect()
}
fn pip() -> Make { Make(serde_json::from_slice::<Project>(PIP).expect("Pip")) }

fn make(c: Cast) -> Result<Project> {
    match c {
        Cast::Pip => Ok(pip().0),
        Cast::Moods => moods(),
        Cast::Slime | Cast::SlimeStiff | Cast::SlimeMelt => slime(c),
        Cast::Feet | Cast::FeetLoose => feet(c == Cast::Feet),
        Cast::Clothes | Cast::Fire => clothes(c == Cast::Fire),
        Cast::Orbit => orbit(),
        Cast::Dragon => dragon(),
        Cast::Portal | Cast::PortalOpen => portal(c == Cast::Portal),
        Cast::Mix => mix(),
        Cast::Cut | Cast::CutRound => cut(c == Cast::CutRound),
        // Ready files: finding the joints and weaving the nets takes a second. Made by examples/make_kitten.rs.
        Cast::Cat => serde_json::from_slice(include_bytes!("../../../assets/course/Kitten.ply")).map_err(|e| e.to_string()),
        Cast::CatWalk => serde_json::from_slice(include_bytes!("../../../assets/course/KittenWalk.ply")).map_err(|e| e.to_string()),
    }
}

fn moods() -> Result<Project> {
    let mut m = pip();
    let head = m.slot("Head")?;
    for (n, t) in [("Eyes closed", art!("pip/head-blink.png")?), ("Ouch", art!("pip/head-ouch.png")?), ("Wow", art!("pip/head-wow.png")?), ("Sad", art!("pip/head-sad.png")?)] { m.0.add_alternate(&head, n.into(), t)?; }
    // A blink: closed for three frames.
    m.swap("Idle", "Head", 0., "Head")?;
    m.swap("Idle", "Head", 1.4, "Eyes closed")?;
    m.swap("Idle", "Head", 1.5, "Head")?;
    // Magic: the staff goes up, light grows at its top and fades.
    m.add("Light", "Staff", [608. * S, 458. * S], [614. * S, 400. * S])?;
    m.0.synchronize_version();
    let (up, root) = (m.bone("Light")?, m.0.scene.bones[0].id.clone());
    let (s, _) = m.0.add_image("Light".into(), &root, art!("pip/light.png")?, Transform::at(608. * S - 144. - 450. * S, 458. * S - 144. - GROUND, 0.), true)?;
    m.0.rebind_slot(&s, &up)?;
    // Nobody sees it until an animation says so.
    m.0.scene.slots.iter_mut().find(|x| x.id == s).unwrap().color[3] = 0.;
    m.new_clip("Magic", 1., false)?;
    let none: &Pose = &[("Chest", 0.), ("Head", 0.), ("Upper arm far", 0.), ("Lower arm far", 0.), ("Staff", 0.), ("Upper arm near", 0.), ("Lower arm near", 0.)];
    let high: &Pose = &[("Chest", -5.), ("Head", -7.), ("Upper arm far", -112.), ("Lower arm far", -34.), ("Staff", 158.), ("Upper arm near", 34.), ("Lower arm near", -26.)];
    m.pose("Magic", 0., none)?; m.pose("Magic", 0.15, &[("Chest", 7.), ("Head", 4.), ("Upper arm far", 14.), ("Lower arm far", -8.), ("Staff", -16.), ("Upper arm near", -10.), ("Lower arm near", -8.)])?;
    m.pose("Magic", 0.4, high)?; m.pose("Magic", 0.7, high)?; m.pose("Magic", 1., none)?;
    m.ease("Magic", None, Speed::Smooth)?;
    for (t, a) in [(0., 0.), (0.4, 1.), (0.9, 0.)] { m.clip("Magic")?.set_color(&s, t, [1., 1., 1., a])?; }
    for (t, k) in [(0., 0.2), (0.4, 1.3)] { m.size("Magic", t, "Light", k, k)?; }
    m.swap("Magic", "Head", 0., "Head")?; m.swap("Magic", "Head", 0.4, "Wow")?; m.swap("Magic", "Head", 0.9, "Head")?;
    // Hurt: thrown back in three frames, slow to recover.
    m.new_clip("Hurt", 0.6, false)?;
    let stand: &Pose = &[("Chest", 0.), ("Head", 0.), ("Upper leg near", 0.), ("Lower leg near", 0.), ("Foot near", 0.), ("Upper leg far", 0.), ("Lower leg far", 0.), ("Foot far", 0.), ("Upper arm near", 0.), ("Lower arm near", 0.), ("Upper arm far", 0.), ("Lower arm far", 0.), ("Staff", 0.)];
    m.pose("Hurt", 0., stand)?; m.stand("Hurt", 0., 0.)?;
    m.pose("Hurt", 0.1, &[("Chest", -24.), ("Head", 16.), ("Upper leg near", -40.), ("Lower leg near", 34.), ("Foot near", -6.), ("Upper leg far", -12.), ("Lower leg far", 46.), ("Foot far", 12.), ("Upper arm near", -66.), ("Lower arm near", -40.), ("Upper arm far", -52.), ("Lower arm far", -34.), ("Staff", 72.)])?;
    m.stand("Hurt", 0.1, -46.)?;
    m.pose("Hurt", 0.6, stand)?; m.stand("Hurt", 0.6, 0.)?;
    m.ease("Hurt", Some(0.1), Speed::Smooth)?;
    m.swap("Hurt", "Head", 0., "Ouch")?; m.swap("Hurt", "Head", 0.4, "Head")?;
    // The same walk, slow and with a hanging head.
    let w = m.clip_id("Walk")?;
    let id = m.0.duplicate_animation(&w)?;
    m.0.rename_animation(&id, "Sad")?;
    m.clip("Sad")?.stretch(1.2)?;
    let (chest, head_bone) = (m.bone("Chest")?, m.bone("Head")?);
    m.clip("Sad")?.tracks.retain(|t| t.property != Property::Rotation || t.bone != chest && t.bone != head_bone);
    m.pose("Sad", 0., &[("Chest", 12.), ("Head", 14.)])?;
    m.swap("Sad", "Head", 0., "Sad")?;
    m.0.scene.sway.iter_mut().for_each(|s| s.wind = s.wind.max(-0.1));
    m.done("Pip")
}

/// The face in the picture of the slime: middle and half size.
pub const FACE: ([f32; 2], [f32; 2]) = ([264., 232.], [112., 76.]);
fn slime(c: Cast) -> Result<Project> {
    let mut m = Make(Project::empty("Slime", Canvas { width: 640, height: 670 }));
    let root = m.0.scene.bones[0].id.clone();
    m.0.scene.bones[0].rest = Transform::at(320., 580., 0.);
    m.add("Slime", "Root", [320., 580.], [320., 495.])?; m.add("Middle", "Slime", [320., 495.], [320., 385.])?; m.add("Top", "Middle", [320., 385.], [320., 270.])?;
    let (s, a) = m.0.add_image("Slime".into(), &root, art!("slime/slime.png")?, Transform::at(95. - 320., 130. - 470., 0.), true)?;
    let low = m.bone("Slime")?; m.0.rebind_slot(&s, &low)?;
    // A hop: flat, long in the air, flat again. Wide when low, narrow when tall: it stays the same amount of slime.
    m.new_clip("Hop", 1., true)?;
    for (t, x, y, up) in [(0., 1., 1., 0.), (0.2, 1.25, 0.72, 0.), (0.45, 0.86, 1.18, -150.), (0.7, 1.25, 0.72, 0.), (1., 1., 1., 0.)] { m.size("Hop", t, "Slime", y, x)?; m.put("Hop", t, "Slime", 0., up)?; }
    m.ease("Hop", Some(0.2), Speed::SlowEnd)?; m.ease("Hop", Some(0.45), Speed::SlowStart)?;
    m.new_clip("Wobble", 1.2, true)?;
    for (t, a, b) in [(0., 0., 0.), (0.3, 10., 17.), (0.9, -10., -17.), (1.2, 0., 0.)] { m.pose("Wobble", t, &[("Middle", a), ("Top", b)])?; }
    m.ease("Wobble", None, Speed::Smooth)?;
    if c != Cast::SlimeStiff {
        let img = art!("slime/slime.png")?.decode()?;
        m.0.scene.attachments[0].mesh = Some(ply::mesh_edit::auto_mesh(&img, 9, 8)?);
        m.0.weights_of(&a, None)?;
        m.0.scene.sway = vec![Sway { soft: 0.5, bounce: 0.72, weight: 0., wind: 0., bone: m.bone("Middle")? }];
        if c == Cast::Slime { hold_face(&mut m.0)?; }
        m.new_clip("Spikes", 0.8, false)?;
        m.size("Spikes", 0., "Slime", 1., 1.)?; m.size("Spikes", 0.15, "Slime", 0.8, 1.16)?; m.size("Spikes", 0.3, "Slime", 1.06, 0.97)?; m.size("Spikes", 0.8, "Slime", 1., 1.)?;
        let v = spikes(m.0.scene.attachments[0].mesh.as_ref().unwrap());
        let n = v.len();
        for (t, v) in [(0., vec![[0.; 2]; n]), (0.15, vec![[0.; 2]; n]), (0.3, v.clone()), (0.5, v), (0.8, vec![[0.; 2]; n])] { m.clip("Spikes")?.set_deform(&a, t, v)?; }
    }
    m.done("Slime")
}
/// Everything around the eyes and the mouth follows one bone, so the face keeps its shape.
pub fn hold_face(p: &mut Project) -> Result<()> {
    p.synchronize_version();
    let rig = p.scene.validate()?;
    let pose = rig.evaluate(&p.scene, None, 0., false);
    let mid = bone(&p.scene, "Middle").ok_or("No bone Middle")?.id.clone();
    let i = p.scene.attachments.iter().position(|a| a.name == "Slime").ok_or("No picture")?;
    let world = pose.slot_transform(&rig, p.scene.slot(&p.scene.attachments[i].slot).ok_or("No slot")?, &p.scene.attachments[i]).ok_or("No bone")?;
    for v in &mut p.scene.attachments[i].mesh.as_mut().ok_or("No net yet")?.vertices { if on_face(v, 1.) { bind_vertex(v, world, &rig, &pose, &[(mid.clone(), 1.)])?; } }
    Ok(())
}
pub fn on_face(v: &Vertex, grow: f32) -> bool { ((v.x - FACE.0[0]) / FACE.1[0]).hypot((v.y - FACE.0[1]) / FACE.1[1]) < grow }
/// Three points of the rim pulled far out.
pub fn spikes(m: &Mesh) -> Vec<[f32; 2]> {
    let mid = Vec2::new(225., 250.);
    let mut out = vec![[0.; 2]; m.vertices.len()];
    for (at, by) in [([95., 100.], 92.), ([225., 30.], 84.), ([355., 100.], 92.)] {
        let at = Vec2::from_array(at);
        // The point of the rim in that direction.
        let score = |i: usize| { let d = Vec2::new(m.vertices[i].x, m.vertices[i].y) - mid; d.length() - 900. * (1. - d.normalize_or_zero().dot((at - mid).normalize())) };
        let Some(i) = (0..m.vertices.len()).max_by(|&a, &b| score(a).total_cmp(&score(b))) else { continue };
        out[i] = ((at - mid).normalize() * by).to_array();
    }
    out
}

fn feet(held: bool) -> Result<Project> {
    let mut m = pip();
    m.0.scene.animations.clear();
    // Without the staff: it would go through the floor.
    let staff = m.slot("Staff")?;
    m.0.delete_slot(&staff)?;
    if held { for side in ["near", "far"] { hold_foot(&mut m.0, side)?; } }
    m.new_clip("Bounce", 1., true)?;
    for (t, y) in [(0., 0.), (0.5, 62.), (1., 0.)] { m.put("Bounce", t, "Hips", 0., y)?; }
    m.ease("Bounce", None, Speed::Smooth)?;
    m.done("Pip")
}
/// The foot hangs on the ground, and the leg reaches for it.
pub fn hold_foot(p: &mut Project, side: &str) -> Result<()> {
    let id = |p: &Project, n: &str| bone(&p.scene, &format!("{n} {side}")).map(|b| b.id.clone()).ok_or_else(|| format!("No bone {n} {side}"));
    let (u, l, f) = (id(p, "Upper leg")?, id(p, "Lower leg")?, id(p, "Foot")?);
    let root = p.scene.bones[0].id.clone();
    p.reparent(&f, Some(root))?;
    let old = p.scene.validate()?.bind_world[p.scene.validate()?.by_id[&l]];
    if !p.scene.constraints.iter().any(|c| c.upper == u) {
        let c = p.add_ik(&u, &l, &f)?;
        // The knee stays on the side it was drawn on.
        let at = |p: &Project| -> Result<Vec2> { let rig = p.scene.validate()?; Ok(rig.evaluate(&p.scene, None, 0., false).world[rig.by_id[&l]].translation) };
        let one = at(p)?.distance(old.translation);
        p.scene.constraints.iter_mut().find(|x| x.id == c).unwrap().bend = -1;
        if at(p)?.distance(old.translation) > one { p.scene.constraints.iter_mut().find(|x| x.id == c).unwrap().bend = 1; }
    }
    Ok(())
}

pub const RED: [(&str, &str); 7] = [("Hat", "Red hat"), ("Hat tip", "Red hat tip"), ("Body", "Orange shirt"), ("Upper arm near", "Orange sleeve near"), ("Upper arm far", "Orange sleeve far"), ("Upper leg near", "Red shorts near"), ("Upper leg far", "Red shorts far")];
fn clothes(on: bool) -> Result<Project> {
    let mut m = pip();
    let art = [art!("pip/red-hat.png")?, art!("pip/red-hat-tip.png")?, art!("pip/red-body.png")?, art!("pip/red-upper-arm-near.png")?, art!("pip/red-upper-arm-far.png")?, art!("pip/red-upper-leg-near.png")?, art!("pip/red-upper-leg-far.png")?];
    let fire = m.0.add_skin("Fire");
    for ((s, n), t) in RED.into_iter().zip(art) {
        m.0.synchronize_version();
        let id = m.slot(s)?;
        let net = picture(&m.0.scene, s).and_then(|a| a.mesh.clone());
        let a = m.0.add_alternate(&id, n.into(), t)?;
        m.0.scene.attachments.iter_mut().find(|x| x.id == a).unwrap().mesh = net;
        m.0.scene.skins.iter_mut().find(|x| x.id == fire).unwrap().slots.insert(id, a);
    }
    m.0.scene.default_skin = on.then_some(fire);
    m.done("Pip")
}

fn orbit() -> Result<Project> {
    let mut m = pip();
    let root = m.0.scene.bones[0].id.clone();
    let o = Vec2::new(450. * S, GROUND);
    m.add("Ring", "Root", o.to_array(), [o.x + 24., o.y])?;
    for i in 0..3 {
        let n = format!("Firefly {}", i + 1);
        let at = [o.x + 230. - 80. * i as f32, o.y - 250.];
        m.add(&n, "Root", at, [at[0] + 20., at[1]])?;
        let b = m.bone(&n)?;
        let (s, _) = m.0.add_image(n, &root, art!("pip/firefly.png")?, Transform::at(at[0] - 50. - o.x, at[1] - 50. - o.y, 0.), true)?;
        m.0.rebind_slot(&s, &b)?;
    }
    // A flat ring around his chest, in four bows.
    let (c, rx, ry, k) = (Vec2::new(0., -250.), 262., 74., 0.5523);
    let at = |x: f32, y: f32| PathPoint::at(root.clone(), c.x + rx * x, c.y + ry * y);
    let points = vec![at(1., 0.), at(1., k), at(k, 1.), at(0., 1.), at(-k, 1.), at(-1., k), at(-1., 0.), at(-1., -k), at(-k, -1.), at(0., -1.), at(k, -1.), at(1., -k), at(1., 0.)];
    let followers = (0..3).map(|i| Ok(PathFollower { bone: m.bone(&format!("Firefly {}", i + 1))?, position: i as f32 / 3., rotation_offset: 0. })).collect::<Result<_>>()?;
    let id = m.0.id("constraint");
    let driver = Some(m.bone("Ring")?);
    m.0.scene.path_constraints.push(PathConstraint { id, name: "Ring".into(), closed: true, points, followers, driver, position: 0., translate_mix: 1., rotate_mix: 0. });
    for (t, v) in [(0., 0.), (2., 1.)] { m.key("Idle", t, "Ring", Property::X, v)?; }
    m.done("Pip")
}

fn dragon() -> Result<Project> {
    let mut m = Make(Project::empty("Dragon", Canvas { width: 1000, height: 560 }));
    let root = m.0.scene.bones[0].id.clone();
    let y = 285.;
    for (n, x) in [("Pull 1", 190.), ("Pull 2", 490.), ("Pull 3", 790.)] { m.add(n, "Root", [x, y], [x, y - 60.])?; }
    let names: Vec<String> = std::iter::once("Tail".into()).chain((1..=8).map(|i| format!("Body {i}"))).chain(["Head".into()]).collect();
    let (x0, x1) = (110., 860.);
    let mut followers = vec![];
    for (i, n) in names.iter().enumerate() {
        let at = match i { 0 => 0.02, 9 => 0.985, i => 0.13 + 0.1 * (i - 1) as f32 };
        let x = x0 + (x1 - x0) * at;
        m.add(n, "Root", [x, y], [x + 50., y])?;
        let (t, dx, dy) = match i { 0 => (art!("dragon/tail.png")?, -112., -66.), 9 => (art!("dragon/head.png")?, -96., -104.), 2 | 6 => (art!("dragon/legs.png")?, -60., -78.), _ => (art!("dragon/body.png")?, -60., -78.) };
        let b = m.bone(n)?;
        let (s, _) = m.0.add_image(n.clone(), &root, t, Transform::at(x + dx, y + dy, 0.), true)?;
        m.0.rebind_slot(&s, &b)?;
        followers.push(PathFollower { bone: b, position: at, rotation_offset: 0. });
    }
    // Seven points on three handles: pulling a handle bends the whole back.
    let mut points = vec![];
    for (x, n) in [(x0, 1), (230., 1), (350., 2), (490., 2), (630., 2), (750., 3), (x1, 3)] {
        let n = format!("Pull {n}");
        let (b, rest) = { let b = bone(&m.0.scene, &n).ok_or("No handle")?; (b.id.clone(), b.rest) };
        let v = rest.affine().inverse().transform_point2(Vec2::new(x, y));
        points.push(PathPoint::at(b, v.x, v.y));
    }
    let id = m.0.id("constraint");
    m.0.scene.path_constraints.push(PathConstraint { id, name: "Back".into(), closed: false, points, followers, driver: None, position: 0., translate_mix: 1., rotate_mix: 1. });
    m.new_clip("Fly", 1.6, true)?;
    for (t, a) in [(0., 0.), (0.4, -110.), (1.2, 110.), (1.6, 0.)] { m.put("Fly", t, "Pull 1", 0., a)?; }
    for (t, a) in [(0., 120.), (0.8, -120.), (1.6, 120.)] { m.put("Fly", t, "Pull 2", 0., a)?; }
    for (t, a) in [(0., 0.), (0.4, 110.), (1.2, -110.), (1.6, 0.)] { m.put("Fly", t, "Pull 3", 0., a)?; }
    m.ease("Fly", None, Speed::Smooth)?;
    m.done("Dragon")
}

/// The window Pip is seen through, from his root: everything to the right of the middle of the portal.
pub const WINDOW: [[f32; 2]; 4] = [[-318., -740.], [250., -740.], [250., 40.], [-318., 40.]];
fn portal(window: bool) -> Result<Project> {
    let mut m = pip();
    m.0.scene.canvas = Canvas { width: 1060, height: 806 };
    m.0.scene.bones[0].rest.x = 620.;
    let root = m.0.scene.bones[0].id.clone();
    let t = art!("pip/portal.png")?;
    let (w, h) = (t.width as f32, t.height as f32);
    let (s, _) = m.0.add_image("Portal".into(), &root, t, Transform::at(-318. - w / 2., 26. - h, 0.), true)?;
    // The portal stands behind him.
    let i = m.0.scene.slots.iter().position(|x| x.id == s).unwrap();
    let x = m.0.scene.slots.remove(i);
    m.0.scene.slots.insert(0, x);
    if window {
        let id = m.0.id("constraint");
        let (a, z) = (m.slot("Scarf end")?, m.slot("Upper arm near")?);
        m.0.scene.clipping.push(ClipWindow { id, name: "Window".into(), bone: root, polygon: WINDOW.to_vec(), start_slot: a, end_slot: z });
    }
    // Two rounds of his walk, without a place to go yet.
    let long = m.clip("Walk")?.duration;
    let walk = m.clip("Walk")?.clone();
    m.new_clip("Arrive", long * 2., false)?;
    for t in &walk.tracks { for k in &t.keys { for r in [0., long] { let a = m.clip("Arrive")?; a.set_key(&t.bone, t.property, k.time + r, k.value)?; if let Some(x) = a.tracks.iter_mut().find(|x| x.bone == t.bone && x.property == t.property).and_then(|x| x.keys.iter_mut().find(|x| (x.time - k.time - r).abs() < 0.001)) { (x.interpolation, x.curve) = (k.interpolation, k.curve); } } } }
    for (t, v) in [(0., -500.), (long * 2., 0.)] { m.key("Arrive", t, "Hips", Property::X, v)?; }
    m.done("Pip")
}

fn mix() -> Result<Project> {
    let mut m = pip();
    // Three still poses: where the staff points.
    let aims: [(&str, &Pose); 3] = [
        ("Aim up", &[("Chest", -8.), ("Head", -16.), ("Upper arm far", -98.), ("Lower arm far", -12.), ("Staff", 118.)]),
        ("Aim ahead", &[("Chest", 2.), ("Head", 0.), ("Upper arm far", -66.), ("Lower arm far", -14.), ("Staff", 140.)]),
        ("Aim down", &[("Chest", 12.), ("Head", 14.), ("Upper arm far", -38.), ("Lower arm far", -10.), ("Staff", 150.)]),
    ];
    for (n, p) in aims { m.new_clip(n, 0.5, true)?; m.pose(n, 0., p)?; }
    let (run, jump, hit) = (m.clip_id("Run")?, m.clip_id("Jump")?, m.clip_id("Attack")?);
    let (up, ahead, down) = (m.clip_id("Aim up")?, m.clip_id("Aim ahead")?, m.clip_id("Aim down")?);
    let chest = m.bone("Chest")?;
    let mut add = |name: &str, long: f32, layers: Vec<MixLayer>| { let id = m.0.id("mix"); m.0.scene.mixes.push(MixPreset { id, name: name.into(), duration: long, looping: true, layers }); };
    let over = |c: &Id, start: f32, fade: f32| MixLayer { start, end: Some(start + 1.), fade_in: fade, fade_out: fade, ..MixLayer::clip(c.clone()) };
    add("Run and jump", 2.4, vec![MixLayer::clip(run.clone()), over(&jump, 1.2, 0.2)]);
    add("Cut", 2.4, vec![MixLayer::clip(run.clone()), over(&jump, 1.2, 0.)]);
    let part = |mask: bool| MixLayer { mask: mask.then(|| vec![chest.clone()]), end: Some(1.4), fade_in: 0.1, fade_out: 0.1, ..over(&hit, 0.6, 0.) };
    add("Run and hit", 1.8, vec![MixLayer::clip(run.clone()), part(true)]);
    add("Whole body", 1.8, vec![MixLayer::clip(run.clone()), part(false)]);
    let aim = |y: f32| MixLayer { source: MixSource::Directional { points: vec![DirectionPoint { animation: down.clone(), x: 0., y: -1. }, DirectionPoint { animation: ahead.clone(), x: 0., y: 0. }, DirectionPoint { animation: up.clone(), x: 0., y: 1. }], x: 0., y }, mask: Some(vec![chest.clone()]), ..MixLayer::clip(ahead.clone()) };
    for (n, y) in [("Aim", 0.), ("High", 1.), ("Low", -1.)] { add(n, 1.2, vec![MixLayer::clip(run.clone()), aim(y)]); }
    m.done("Pip")
}

fn cut(round: bool) -> Result<Project> {
    let mut m = pip();
    m.0.scene.animations.clear();
    // His own head was cut off where the hat begins. This one goes on, 70 pixels further up.
    let s = m.slot("Head")?;
    let old = m.pic("Head")?;
    let keep = m.0.scene.attachment(&old).unwrap().transform;
    let a = m.0.add_alternate(&s, "Goes on under the hat".into(), art!("pip/head-full.png")?)?;
    for x in &mut m.0.scene.attachments { if x.id == a { x.transform = Transform::from_affine(keep.affine() * Transform::at(0., -70., 0.).affine())?; } else if x.id == old { x.name = "Cut at the hat".into(); } }
    if round { m.0.scene.slots.iter_mut().find(|x| x.id == s).unwrap().attachment = Some(a); }
    let (hat, on) = (m.slot("Hat")?, m.bone("Hat")?);
    m.0.rebind_slot(&hat, &on)?;
    m.new_clip("Hats off", 1.8, true)?;
    for (t, up, turn) in [(0., 0., 0.), (0.35, 120., -14.), (0.8, 132., -8.), (1.25, 120., -14.), (1.5, 0., 0.), (1.8, 0., 0.)] { m.put("Hats off", t, "Hat", up, up * 0.12)?; m.pose("Hats off", t, &[("Hat", turn)])?; }
    m.ease("Hats off", None, Speed::Smooth)?;
    m.done("Pip")
}

/// The kitten as one picture that bends, and the same one with its legs on layers of their own.
#[allow(dead_code)]
pub fn make_cat(whole: bool) -> Result<Project> {
    let mut m = Make(Project::empty("Kitten", Canvas { width: 600, height: 520 }));
    let root = m.0.scene.bones[0].id.clone();
    if whole { m.0.add_image("Kitten".into(), &root, art!("cat/cat.png")?, Transform::at(4., 4., 0.), true)?; }
    else {
        for (n, t, x, y) in [("Back leg far", art!("cat/back-far.png")?, 205., 332.), ("Front leg far", art!("cat/front-far.png")?, 357., 353.), ("Back leg near", art!("cat/back-near.png")?, 152., 332.), ("Front leg near", art!("cat/front-near.png")?, 320., 332.), ("Body", art!("cat/body.png")?, 50., 42.)] { m.0.add_image(n.into(), &root, t, Transform::at(x + 4., y + 4., 0.), true)?; }
    }
    m.0.add_template(Template::Animal, false, |s| s.into())?;
    if !whole {
        // The far legs are the near ones once more, a little further on.
        for leg in ["front leg", "back leg"] { for (k, part) in ["Upper ", "Lower ", ""].into_iter().enumerate() {
            let n = if part.is_empty() { format!("{} paw", if leg == "front leg" { "Front" } else { "Back" }) } else { format!("{part}{leg}") };
            let near = bone(&m.0.scene, &format!("{n} L")).ok_or("No leg")?.clone();
            let rig = m.0.scene.validate()?;
            let up = rig.bind_world[rig.by_id[near.parent.as_ref().ok_or("No body")?]];
            let b = m.0.scene.bones.iter_mut().find(|b| b.name == format!("{n} R")).ok_or("No leg")?;
            (b.rest, b.length) = (near.rest, near.length);
            if k == 0 { let d = up.inverse().transform_vector2(Vec2::new(if leg == "front leg" { 36. } else { 53. }, 0.)); b.rest.x += d.x; b.rest.y += d.y; }
        } }
    }
    m.0.tie_pictures()?;
    if !whole {
        for (leg, k) in [("Front leg", "front leg"), ("Back leg", "back leg")] { for (side, s) in [("near", "L"), ("far", "R")] {
            let ids = [format!("Upper {k} {s}"), format!("Lower {k} {s}"), format!("{} paw {s}", &leg[..leg.len() - 4])].iter().map(|n| m.bone(n)).collect::<Result<Vec<_>>>()?;
            let (slot, pic) = (m.slot(&format!("{leg} {side}"))?, m.pic(&format!("{leg} {side}"))?);
            m.0.rebind_slot(&slot, &ids[0])?;
            let a = m.0.scene.attachment(&pic).ok_or("No picture")?;
            let (w, h, img) = (a.width as f32, a.height as f32, m.0.textures[&a.texture].decode()?);
            let mut net = ply::templates::shape_mesh(&img, 3)?;
            for v in &mut net.vertices { (v.x, v.y) = (v.u * w, v.v * h); }
            m.0.scene.attachments.iter_mut().find(|a| a.id == pic).unwrap().mesh = Some(net);
            m.0.weights_of(&pic, Some(&ids))?;
        } }
    }
    m.0.scene.sway = vec![Sway { soft: 0.55, bounce: 0.6, ..Sway::tail(&m.bone("Tail")?) }];
    if whole {
        // It breathes, and looks up once.
        m.new_clip("Idle", 2., true)?;
        for (t, y, n, h) in [(0., 0., 0., 0.), (1., 5., -7., -5.), (2., 0., 0., 0.)] { m.put("Idle", t, "Body", 0., y)?; m.pose("Idle", t, &[("Neck", n), ("Head", h)])?; }
        m.ease("Idle", None, Speed::Smooth)?;
        return m.done("Kitten");
    }
    m.new_clip("Walk", 0.8, true)?;
    // Opposite legs go together: near front with far back.
    let step = |a: f32| -> Vec<(&'static str, f32)> { vec![("Upper front leg L", -20. * a), ("Lower front leg L", if a < 0. { 12. } else { 0. }), ("Upper front leg R", 20. * a), ("Lower front leg R", if a > 0. { 12. } else { 0. }), ("Upper back leg L", 20. * a), ("Lower back leg L", if a > 0. { 12. } else { 0. }), ("Upper back leg R", -20. * a), ("Lower back leg R", if a < 0. { 12. } else { 0. })] };
    let pass = |l: bool| -> Vec<(&'static str, f32)> { let x = |up: bool| if up { (-18., 36.) } else { (0., 0.) }; let (a, b) = (x(l), x(!l)); vec![("Upper front leg L", a.0), ("Lower front leg L", a.1), ("Upper front leg R", b.0), ("Lower front leg R", b.1), ("Upper back leg L", b.0), ("Lower back leg L", b.1), ("Upper back leg R", a.0), ("Lower back leg R", a.1)] };
    for (t, p, y, h) in [(0., step(1.), 7., 3.), (0.2, pass(false), 0., 0.), (0.4, step(-1.), 7., 3.), (0.6, pass(true), 0., 0.), (0.8, step(1.), 7., 3.)] { m.pose("Walk", t, &p)?; m.put("Walk", t, "Body", 0., y)?; m.pose("Walk", t, &[("Neck", h)])?; }
    m.done("Kitten")
}
