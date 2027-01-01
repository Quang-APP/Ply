//! An animation as pictures: a GIF to show, or sheets of frames with what Godot's AnimatedSprite2D needs to play them.
use crate::document::{encode_png, publish_dir, render_area, stage_dir, write_file, write_notices, Project, RasterCache};
use crate::model::*;
use glam::Vec2;
use image::{Rgba, RgbaImage};
use std::fmt::Write as _;
use std::path::Path;

pub struct Shot<'a> {
    /// Clips or mixes, by id.
    pub clips: Vec<&'a str>,
    pub fps: u32,
    /// How tall the figure is in the picture.
    pub height: u32,
    pub skin: Option<&'a str>,
    /// The ground behind it. Nothing keeps it clear.
    pub ground: Option<[u8; 3]>,
}
pub struct Strip { pub name: String, pub looping: bool, pub seconds: f32, pub frames: Vec<RgbaImage> }

/// How many frames a clip makes. A loop leaves out its end, which is its start again.
pub fn count(seconds: f32, fps: u32, looping: bool) -> usize { ((seconds * fps as f32).round() as usize).max(1) + !looping as usize }

/// Draws every frame. All pictures have the same size, and the figure stands in the same place in each of them.
pub fn shoot(p: &Project, shot: &Shot) -> Result<Vec<Strip>> {
    if !(1..=60).contains(&shot.fps) { return Err("FPS must be 1–60.".into()); }
    if !(8..=4096).contains(&shot.height) { return Err("Choose a height from 8 to 4096 pixels.".into()); }
    if shot.clips.is_empty() { return Err("Choose an animation first".into()); }
    let rig = p.validate()?;
    let cache = RasterCache::new(p)?;
    let mut scratch = crate::mixing::MixScratch::default();
    let mut draw = crate::model::DrawList::new(&p.scene, &rig, shot.skin);
    let (mut lo, mut hi) = (Vec2::INFINITY, Vec2::NEG_INFINITY);
    let mut out: Vec<Strip> = vec![];
    let mut place = (Vec2::ZERO, 1., 1, 0, 0);
    // First where the figure goes, then the pictures.
    for look in [true, false] {
        for id in &shot.clips {
            let a = p.scene.animation(id);
            let mix = p.scene.mixes.iter().find(|m| m.id == *id);
            let (seconds, name, looping) = a.map(|a| (a.duration, &a.name, a.looping)).or_else(|| mix.map(|m| (m.duration, &m.name, m.looping))).ok_or("Choose an animation first")?;
            let plan = mix.map(|m| crate::mixing::MixPlan::new(&p.scene, &rig, m)).transpose()?;
            let mut at = |t: f32, pose: &mut Pose| if let (Some(m), Some(plan)) = (mix, &plan) { plan.evaluate_into(&p.scene, &rig, m, t, false, pose, &mut scratch); } else { rig.evaluate_into(&p.scene, a, t, false, pose); };
            let n = count(seconds, shot.fps, looping);
            if n > 1200 { return Err("This animation is too long. Choose fewer frames a second.".into()); }
            let step = seconds / (n - !looping as usize) as f32;
            let mut frames = crate::sway::Frames::new(&p.scene, &rig, seconds, shot.fps, looping, &mut at);
            let mut pose = Pose::default();
            let mut strip = Strip { name: name.clone(), looping, seconds, frames: vec![] };
            for i in 0..n {
                frames.pose((i as f32 * step).min(seconds), &mut pose, &mut at);
                draw.deform(&p.scene, &pose);
                if look {
                    for d in draw.items.iter().filter(|d| d.visible && d.color[3] > 0.) { let (at, _, tri) = d.render_geometry(); for i in tri { let v = at[*i as usize]; if v.is_finite() { lo = lo.min(v); hi = hi.max(v); } } }
                } else {
                    let (origin, scale, k, w, h) = place;
                    strip.frames.push(shrink(&render_area(p, &draw, &cache, origin, scale * k as f32, w * k, h * k)?, k));
                }
            }
            if !look { out.push(strip); }
        }
        if look {
            let size = hi - lo;
            if !(size.x > 0. && size.y > 0.) { return Err("There is nothing to see in this animation.".into()); }
            let c = Vec2::new(p.scene.canvas.width as f32, p.scene.canvas.height as f32);
            // What flew far off the canvas is not worth a picture of that size.
            lo = lo.max(-c); hi = hi.min(c * 2.);
            let size = (hi - lo).max(Vec2::ONE);
            let scale = (shot.height as f32 - 2.).max(1.) / size.y;
            let (w, h) = ((size.x * scale).ceil() as u32 + 2, shot.height);
            if w > 4096 { return Err("The picture gets too wide. Choose a smaller height.".into()); }
            let total: usize = shot.clips.iter().map(|id| p.scene.animation(id).map(|a| count(a.duration, shot.fps, a.looping)).or_else(|| p.scene.mixes.iter().find(|m| m.id == *id).map(|m| count(m.duration, shot.fps, m.looping))).unwrap_or(1)).sum();
            if total as u64 * w as u64 * h as u64 > 200 * 1024 * 1024 { return Err("That is too many pixels. Choose a smaller height or fewer frames a second.".into()); }
            // Drawn larger and brought down, so that small pictures keep smooth lines.
            let k = if scale > 0.75 { if scale > 1.5 { 1 } else { 2 } } else { ((0.5 / scale).ceil() as u32).clamp(2, 8) };
            let k = k.min(8192 / w.max(h)).max(1);
            place = (lo - Vec2::splat(1. / scale), scale, k, w, h);
        }
    }
    trim(&mut out);
    Ok(out)
}
/// One pixel out of `k` by `k`.
fn shrink(img: &RgbaImage, k: u32) -> RgbaImage {
    if k == 1 { return img.clone(); }
    RgbaImage::from_fn(img.width() / k, img.height() / k, |x, y| {
        let mut s = [0u32; 4];
        for j in 0..k { for i in 0..k { let c = img.get_pixel(x * k + i, y * k + j).0; for n in 0..3 { s[n] += c[n] as u32 * c[3] as u32; } s[3] += c[3] as u32; } }
        if s[3] == 0 { return Rgba([0; 4]); }
        Rgba([((s[0] + s[3] / 2) / s[3]) as u8, ((s[1] + s[3] / 2) / s[3]) as u8, ((s[2] + s[3] / 2) / s[3]) as u8, ((s[3] + k * k / 2) / (k * k)) as u8])
    })
}
/// Cuts off what is clear in every frame, and leaves one pixel around.
fn trim(strips: &mut [Strip]) {
    let Some(first) = strips.iter().flat_map(|s| &s.frames).next() else { return };
    let (w, h) = first.dimensions();
    let (mut lo, mut hi) = ((w, h), (0, 0));
    for f in strips.iter().flat_map(|s| &s.frames) { for (x, y, c) in f.enumerate_pixels() { if c.0[3] > 0 { lo = (lo.0.min(x), lo.1.min(y)); hi = (hi.0.max(x + 1), hi.1.max(y + 1)); } } }
    if lo.0 >= hi.0 { return; }
    let (lo, hi) = ((lo.0.saturating_sub(1), lo.1.saturating_sub(1)), ((hi.0 + 1).min(w), (hi.1 + 1).min(h)));
    for f in strips.iter_mut().flat_map(|s| &mut s.frames) { *f = image::imageops::crop_imm(f, lo.0, lo.1, hi.0 - lo.0, hi.1 - lo.1).to_image(); }
}

pub struct Made { pub frames: usize, pub width: u32, pub height: u32, pub bytes: u64 }

/// A GIF that plays forever. What does not loop waits a moment on its last frame.
pub fn save_gif(dest: &Path, p: &Project, shot: &Shot) -> Result<Made> {
    let mut strip = shoot(p, shot)?.swap_remove(0);
    if let Some(g) = shot.ground { for f in &mut strip.frames { for c in f.pixels_mut() { let a = c.0[3] as u32; for n in 0..3 { c.0[n] = ((c.0[n] as u32 * a + g[n] as u32 * (255 - a) + 127) / 255) as u8; } c.0[3] = 255; } } }
    let (w, h) = strip.frames[0].dimensions();
    let clear = shot.ground.is_none();
    let colours = Colours::new(&strip.frames, if clear { 255 } else { 256 });
    let mut palette: Vec<u8> = colours.list.iter().flatten().copied().collect();
    let none = (palette.len() / 3) as u8;
    if clear { palette.extend([0, 0, 0]); }
    let bad = |e: gif::EncodingError| e.to_string();
    let mut bytes = vec![];
    {
        let mut out = gif::Encoder::new(&mut bytes, w as u16, h as u16, &palette).map_err(bad)?;
        out.set_repeat(gif::Repeat::Infinite).map_err(bad)?;
        let n = strip.frames.len();
        let step = strip.seconds / (n - !strip.looping as usize).max(1) as f32;
        let mut last: Option<Vec<u8>> = None;
        for (i, f) in strip.frames.iter().enumerate() {
            let now: Vec<u8> = f.pixels().map(|c| if clear && c.0[3] < 128 { none } else { colours.of(c.0) }).collect();
            // Only the part that is drawn, or that is not the same as before.
            let (mut lo, mut hi) = ((w, h), (0, 0));
            for (k, v) in now.iter().enumerate() {
                if match &last { Some(l) if !clear => l[k] == *v, _ => clear && *v == none } { continue; }
                let (x, y) = (k as u32 % w, k as u32 / w);
                lo = (lo.0.min(x), lo.1.min(y)); hi = (hi.0.max(x + 1), hi.1.max(y + 1));
            }
            if lo.0 >= hi.0 { lo = (0, 0); hi = (1, 1); }
            let mut part = Vec::with_capacity(((hi.0 - lo.0) * (hi.1 - lo.1)) as usize);
            for y in lo.1..hi.1 { part.extend_from_slice(&now[(y * w + lo.0) as usize..(y * w + hi.0) as usize]); }
            let end = !strip.looping && i + 1 == n;
            let delay = if end { 60 } else { ((i + 1) as f32 * step * 100.).round() as u16 - (i as f32 * step * 100.).round() as u16 };
            out.write_frame(&gif::Frame {
                delay: delay.max(2), left: lo.0 as u16, top: lo.1 as u16, width: (hi.0 - lo.0) as u16, height: (hi.1 - lo.1) as u16,
                dispose: if clear { gif::DisposalMethod::Background } else { gif::DisposalMethod::Keep },
                transparent: clear.then_some(none), buffer: part.into(), ..Default::default()
            }).map_err(bad)?;
            last = Some(now);
        }
    }
    let tmp = dest.with_extension("gif.part");
    std::fs::write(&tmp, &bytes).and_then(|_| std::fs::rename(&tmp, dest)).map_err(|e| { let _ = std::fs::remove_file(&tmp); e.to_string() })?;
    Ok(Made { frames: strip.frames.len(), width: w, height: h, bytes: bytes.len() as u64 })
}

/// A folder with one sheet for each clip, and a SpriteFrames file that Godot plays as it is.
pub fn save_sheets(dest: &Path, p: &Project, shot: &Shot) -> Result<Made> {
    let strips = shoot(p, shot)?;
    let (w, h) = strips[0].frames[0].dimensions();
    let stage = stage_dir(dest)?;
    let mut made = Made { frames: 0, width: w, height: h, bytes: 0 };
    let (mut ext, mut sub, mut clips, mut notes) = (String::new(), String::new(), vec![], vec![]);
    let mut used: Vec<String> = vec![];
    for (i, s) in strips.iter().enumerate() {
        let n = s.frames.len() as u32;
        // About as wide as tall, and never wider than what every graphics card takes.
        let cols = (((n * h) as f32 / w as f32).sqrt().ceil() as u32).clamp(1, n).min((4096 / w).max(1));
        let rows = n.div_ceil(cols);
        if rows * h > 8192 { return Err("The sheet gets too large. Choose a smaller height or fewer frames a second.".into()); }
        let mut sheet = RgbaImage::new(cols * w, rows * h);
        for (k, f) in s.frames.iter().enumerate() { let k = k as u32; image::imageops::replace(&mut sheet, f, ((k % cols) * w) as i64, ((k / cols) * h) as i64); }
        let mut file = plain(&s.name);
        if used.contains(&file) { file = (2..).map(|n| format!("{file}-{n}")).find(|f| !used.contains(f)).unwrap(); }
        used.push(file.clone());
        let png = encode_png(sheet)?;
        made.bytes += png.len() as u64;
        made.frames += n as usize;
        write_file(&stage.0.join(format!("{file}.png")), &png)?;
        let _ = writeln!(ext, "[ext_resource type=\"Texture2D\" path=\"{file}.png\" id=\"{}\"]", i + 1);
        let mut list = vec![];
        for k in 0..n {
            let _ = writeln!(sub, "[sub_resource type=\"AtlasTexture\" id=\"f{i}_{k}\"]\natlas = ExtResource(\"{}\")\nregion = Rect2({}, {}, {w}, {h})\n", i + 1, (k % cols) * w, (k / cols) * h);
            list.push(format!("{{\n\"duration\": 1.0,\n\"texture\": SubResource(\"f{i}_{k}\")\n}}"));
        }
        let speed = (n - !s.looping as u32).max(1) as f32 / s.seconds;
        clips.push(format!("{{\n\"frames\": [{}],\n\"loop\": {},\n\"name\": &{},\n\"speed\": {speed:.4}\n}}", list.join(", "), s.looping, serde_json::to_string(&s.name).map_err(|e| e.to_string())?));
        notes.push(serde_json::json!({"name": s.name, "image": format!("{file}.png"), "columns": cols, "rows": rows, "frames": n, "fps": speed, "loop": s.looping}));
    }
    let steps = strips.len() + made.frames + 1;
    write_file(&stage.0.join("frames.tres"), format!("[gd_resource type=\"SpriteFrames\" load_steps={steps} format=3]\n\n{ext}\n{sub}[resource]\nanimations = [{}]\n", clips.join(", ")).as_bytes())?;
    write_file(&stage.0.join("sheets.json"), &serde_json::to_vec_pretty(&serde_json::json!({"schema": "ply.sheets", "version": 1, "frame": [w, h], "animations": notes})).map_err(|e| e.to_string())?)?;
    write_notices(&stage.0, p)?;
    publish_dir(&stage, dest)?;
    Ok(made)
}
/// A file name that every system takes.
fn plain(name: &str) -> String {
    let n: String = name.trim().chars().map(|c| if c.is_alphanumeric() || c == '-' || c == '_' { c } else { '-' }).take(48).collect();
    let n = n.trim_matches('-').to_lowercase();
    let taken = ["con", "prn", "aux", "nul"].contains(&n.as_str()) || n.len() == 4 && (n.starts_with("com") || n.starts_with("lpt"));
    if n.is_empty() || taken { format!("clip{}{n}", if n.is_empty() { "" } else { "-" }) } else { n }
}

/// The colours of all frames in one table.
struct Colours { list: Vec<[u8; 3]>, near: Vec<u8> }
fn cell(c: [u8; 4]) -> usize { (c[0] as usize >> 3) << 10 | (c[1] as usize >> 3) << 5 | c[2] as usize >> 3 }
impl Colours {
    fn new(frames: &[RgbaImage], most: usize) -> Self {
        // How often each of 32768 shades is there, and what it is on average.
        let mut all = vec![[0u64; 4]; 32768];
        for c in frames.iter().flat_map(|f| f.pixels()) { if c.0[3] < 128 { continue; } let k = &mut all[cell(c.0)]; for n in 0..3 { k[n] += c.0[n] as u64; } k[3] += 1; }
        let shades: Vec<([f32; 3], f32)> = all.iter().filter(|k| k[3] > 0).map(|k| ([0, 1, 2].map(|n| k[n] as f32 / k[3] as f32), k[3] as f32)).collect();
        if shades.is_empty() { return Self { list: vec![[0; 3]], near: vec![0; 32768] }; }
        // Boxes are halved where the most colour would be lost.
        let mut boxes: Vec<Vec<([f32; 3], f32)>> = vec![shades.clone()];
        let spread = |b: &[([f32; 3], f32)]| {
            let sum: f32 = b.iter().map(|s| s.1).sum();
            (0..3).map(|n| { let m = b.iter().map(|s| s.0[n] * s.1).sum::<f32>() / sum; (b.iter().map(|s| (s.0[n] - m).powi(2) * s.1).sum::<f32>(), n, m) }).max_by(|a, b| a.0.total_cmp(&b.0)).unwrap()
        };
        let mut cost: Vec<(f32, usize, f32)> = vec![spread(&boxes[0])];
        while boxes.len() < most {
            // The root, so that small things of their own colour keep it beside large ones.
            let Some(i) = (0..boxes.len()).filter(|&i| boxes[i].len() > 1 && cost[i].0 > 0.5).max_by(|a, b| cost[*a].0.sqrt().total_cmp(&cost[*b].0.sqrt())) else { break };
            let (_, n, m) = cost[i];
            let (a, b): (Vec<_>, Vec<_>) = boxes[i].iter().partition(|s| s.0[n] <= m);
            if a.is_empty() || b.is_empty() { cost[i].0 = 0.; continue; }
            cost[i] = spread(&a); cost.push(spread(&b)); boxes[i] = a; boxes.push(b);
        }
        let mean = |b: &[([f32; 3], f32)]| { let sum: f32 = b.iter().map(|s| s.1).sum(); [0, 1, 2].map(|n| b.iter().map(|s| s.0[n] * s.1).sum::<f32>() / sum) };
        let mut list: Vec<[f32; 3]> = boxes.iter().map(|b| mean(b)).collect();
        let far = |a: [f32; 3], b: [f32; 3]| (a[0] - b[0]).powi(2) * 0.3 + (a[1] - b[1]).powi(2) * 0.59 + (a[2] - b[2]).powi(2) * 0.11;
        let best = |list: &[[f32; 3]], c: [f32; 3]| (0..list.len()).min_by(|a, b| far(list[*a], c).total_cmp(&far(list[*b], c))).unwrap();
        for _ in 0..4 {
            let mut groups = vec![vec![]; list.len()];
            for s in &shades { groups[best(&list, s.0)].push(*s); }
            for (c, g) in list.iter_mut().zip(&groups) { if !g.is_empty() { *c = mean(g); } }
        }
        let near = all.iter().map(|k| if k[3] == 0 { 0 } else { best(&list, [0, 1, 2].map(|n| k[n] as f32 / k[3] as f32)) as u8 }).collect();
        Self { list: list.iter().map(|c| c.map(|v| v.round().clamp(0., 255.) as u8)).collect(), near }
    }
    fn of(&self, c: [u8; 4]) -> u8 { self.near[cell(c)] }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::document::Texture;
    /// A red square that slides to the right, with a small blue dot on it.
    fn slide(looping: bool) -> Project {
        let mut p = Project::empty("Slide", Canvas { width: 200, height: 100, ..Default::default() });
        let root = p.scene.bones[0].id.clone();
        let mut img = RgbaImage::from_pixel(40, 40, Rgba([220, 40, 30, 255]));
        for y in 4..8 { for x in 4..8 { img.put_pixel(x, y, Rgba([20, 60, 230, 255])); } }
        p.add_image("Box".into(), &root, Texture::from_rgba(img).unwrap(), Transform::at(20., 30., 0.), true).unwrap();
        let id = p.add_animation("Slide", 0.5).unwrap();
        let a = p.scene.animation_mut(&id).unwrap();
        a.looping = looping;
        a.set_key(&root, Property::X, 0., 0.).unwrap();
        a.set_key(&root, Property::X, 0.5, 100.).unwrap();
        p
    }
    fn dir(n: &str) -> std::path::PathBuf { let d = std::env::temp_dir().join(format!("ply-film-{n}-{}", std::process::id())); let _ = std::fs::remove_dir_all(&d); std::fs::create_dir_all(&d).unwrap(); d }
    fn shot(p: &Project, fps: u32, ground: Option<[u8; 3]>) -> Shot<'_> { Shot { clips: p.scene.animations.iter().map(|a| a.id.as_str()).collect(), fps, height: 42, skin: None, ground } }
    #[test] fn frames_share_one_place_and_a_loop_leaves_out_its_end() {
        let p = slide(true);
        let s = &shoot(&p, &shot(&p, 10, None)).unwrap()[0];
        assert_eq!(s.frames.len(), 5);
        // 40 wide, moved by 0, 20, 40, 60, 80, and a pixel around.
        assert_eq!(s.frames[0].dimensions(), (122, 42));
        let left = |f: &RgbaImage| f.enumerate_pixels().filter(|p| p.2.0[3] > 128).map(|p| p.0).min().unwrap();
        for (i, f) in s.frames.iter().enumerate() { assert!((left(f) as i32 - 1 - 20 * i as i32).abs() <= 1, "{i} {}", left(f)); }
        assert_eq!(shoot(&slide(false), &shot(&slide(false), 10, None)).unwrap()[0].frames.len(), 6);
    }
    #[test] fn a_gif_reads_back_as_it_was_drawn() {
        for (looping, ground) in [(true, None), (false, Some([250, 250, 250]))] {
            let p = slide(looping);
            let d = dir(&format!("gif{looping}"));
            let made = save_gif(&d.join("a.gif"), &p, &shot(&p, 30, ground)).unwrap();
            assert_eq!(made.frames, if looping { 15 } else { 16 });
            let mut o = gif::DecodeOptions::new();
            o.set_color_output(gif::ColorOutput::RGBA);
            let mut g = o.read_info(std::fs::File::open(d.join("a.gif")).unwrap()).unwrap();
            assert_eq!((g.width() as u32, g.height() as u32), (made.width, made.height));
            let (mut n, mut time) = (0, 0);
            while let Some(f) = g.read_next_frame().unwrap() {
                time += f.delay as u32; n += 1;
                let has = |c: [i32; 3]| f.buffer.chunks_exact(4).any(|p| p[3] == 255 && (0..3).all(|i| (p[i] as i32 - c[i]).abs() < 12));
                assert!(has([220, 40, 30]) && (has([20, 60, 230]) || ground.is_some()), "frame {n}");
            }
            assert_eq!(n, made.frames);
            assert_eq!(time, if looping { 50 } else { 110 });
            assert!(!d.join("a.gif.part").exists());
            drop(g); // Windows keeps the folder of an open file.
            std::fs::remove_dir_all(d).unwrap();
        }
    }
    #[test] fn sheets_hold_every_frame_in_a_grid() {
        let mut p = slide(true);
        // A second clip of the same name does not take the first one's file.
        let mut b = p.scene.animations[0].clone(); b.id = "other".into(); b.duration = 1.; p.scene.animations.push(b);
        let d = dir("sheet");
        let made = save_sheets(&d.join("out"), &p, &shot(&p, 12, None)).unwrap();
        assert_eq!(made.frames, 18);
        let note: serde_json::Value = serde_json::from_slice(&std::fs::read(d.join("out/sheets.json")).unwrap()).unwrap();
        for (i, (file, n)) in [("slide.png", 6), ("slide-2.png", 12)].into_iter().enumerate() {
            let a = &note["animations"][i];
            assert_eq!((a["image"].as_str().unwrap(), a["frames"].as_u64().unwrap()), (file, n));
            let img = image::open(d.join("out").join(file)).unwrap();
            assert_eq!((img.width(), img.height()), (made.width * a["columns"].as_u64().unwrap() as u32, made.height * a["rows"].as_u64().unwrap() as u32));
        }
        let tres = std::fs::read_to_string(d.join("out/frames.tres")).unwrap();
        assert!(tres.matches("AtlasTexture").count() == 18 && tres.contains("\"speed\": 12.0000"));
        assert!(save_sheets(&d.join("out"), &p, &shot(&p, 12, None)).is_err());
        std::fs::remove_dir_all(d).unwrap();
    }
}
