//! A cat's tail that swings: the runtime rig and where its bones are after each sixtieth of a second,
//! for godot/tests/sway.gd.
use glam::Vec2;
use ply::{document::{self, Project, Texture}, model::*, sway::{gust, Sway, Swing, STEP}};
fn main() -> Result<()> {
    let out = std::path::PathBuf::from(std::env::args().nth(1).ok_or("Usage: export_sway <new folder>")?);
    let mut p = Project::empty("Cat", Canvas { width: 200, height: 200 });
    let root = p.scene.bones[0].id.clone();
    let body = p.add_bone("Body".into(), Some(root), Vec2::new(100., 120.), Vec2::new(100., 60.))?;
    let mut up = body.clone();
    for i in 0..3 {
        let x = 100. + 22. * i as f32;
        up = p.add_bone(format!("Tail {}", i + 1), Some(up), Vec2::new(x, 120.), Vec2::new(x + 22., 120. - 4. * i as f32))?;
        p.add_image(format!("Tail {}", i + 1), &up, Texture::from_rgba(image::RgbaImage::from_pixel(24, 10, image::Rgba([240, 150, 60, 255])))?, Transform::at(-1., -5., 0.), true)?;
        if i == 0 { p.scene.sway.push(Sway { wind: 0.3, weight: 0.2, ..Sway::tail(&up) }); }
    }
    // The end is stiffer than the rest.
    p.scene.sway.push(Sway { soft: 0.2, ..Sway::cloth(&up) });
    let clip = p.add_animation("Turn", 1.)?;
    let rest = p.scene.bone(&body).ok_or("No body")?.rest.rotation;
    let a = p.scene.animation_mut(&clip).ok_or("No clip")?;
    for (t, v) in [(0., 0.), (0.4, 0.7), (1., 0.)] { a.set_key(&body, Property::Rotation, t, rest + v)?; }
    document::export_runtime(&out, &p)?;
    let rig = p.validate()?;
    let (mut swing, mut pose, mut frames) = (Swing::new(&p.scene, &rig), Pose::default(), vec![]);
    for k in 0..=150 {
        rig.evaluate_into(&p.scene, p.scene.animation(&clip), k as f32 * STEP, true, &mut pose);
        swing.go(&p.scene, &rig, &mut pose, if k == 0 { 0. } else { STEP }, gust(k as f32 * STEP, 0.45));
        frames.push(pose.world.iter().map(|m| [m.translation.x, m.translation.y, m.matrix2.x_axis.x, m.matrix2.x_axis.y]).collect::<Vec<_>>());
    }
    std::fs::write(out.join("expected.json"), serde_json::to_vec(&frames).map_err(|e| e.to_string())?).map_err(|e| e.to_string())
}
