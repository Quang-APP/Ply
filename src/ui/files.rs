//! What happens to files around the editor: the ones worked on lately, unsaved work kept safe, pictures dropped in,
//! the line to Smock that stays open, and the way into the game.
use super::*;
use ply::document::Incoming;
use serde::{Deserialize, Serialize};
use std::fs;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Recent { pub path: PathBuf, pub name: String }
/// Work that was not saved when the app went away.
#[derive(Clone, Debug)]
pub struct Found { pub dir: PathBuf, pub path: Option<PathBuf>, pub name: String, pub ago: Duration }
#[derive(Serialize, Deserialize)]
struct Note { path: Option<PathBuf>, name: String }

type News = (PathBuf, std::result::Result<Incoming, String>);
/// Looks at the drawings a project came from, beside the editor, and brings them in when Smock sent them again.
struct Watch { paths: Vec<PathBuf>, news: mpsc::Receiver<News>, _alive: Arc<()>, _locks: Vec<fs::File> }

#[derive(Default)]
pub struct Files {
    config: Option<PathBuf>,
    pub recent: Vec<Recent>,
    pub pictures: HashMap<PathBuf, Option<egui::TextureHandle>>,
    pub found: Vec<Found>, pub show_found: bool,
    /// The folder that keeps this window's unsaved work, and the lock that says we are alive.
    keep: Option<(PathBuf, fs::File)>,
    kept: u64,
    kept_at: Option<Instant>,
    writing: Option<mpsc::Receiver<()>>,
    watch: Option<Watch>,
    waiting: Option<News>,
}

fn data_dir() -> Option<PathBuf> {
    let absolute = |v: &str| std::env::var_os(v).map(PathBuf::from).filter(|p| p.is_absolute());
    let root = if cfg!(windows) { absolute("LOCALAPPDATA").or_else(|| absolute("APPDATA")) } else { absolute("XDG_DATA_HOME").or_else(|| absolute("HOME").map(|p| p.join(".local/share"))) };
    root.map(|p| p.join("ply"))
}
fn put(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let tmp = path.with_extension(format!("tmp{}", std::process::id()));
    fs::write(&tmp, bytes)?;
    fs::rename(&tmp, path)
}
fn picture_of(path: &Path) -> Option<PathBuf> {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    path.hash(&mut h);
    data_dir().map(|d| d.join("recent").join(format!("{:016x}.png", h.finish())))
}
/// A small picture of the whole figure for the start page.
fn portrait(p: &Project) -> Result<image::RgbaImage> {
    let rig = p.validate()?;
    let pose = rig.evaluate(&p.scene, None, 0., false);
    let img = document::render(p, &rig, &pose, mixing::active_skin(&p.scene), &document::RasterCache::new(p)?)?;
    let (mut lo, mut hi) = ((u32::MAX, u32::MAX), (0, 0));
    for (x, y, c) in img.enumerate_pixels() { if c[3] > 8 { lo = (lo.0.min(x), lo.1.min(y)); hi = (hi.0.max(x + 1), hi.1.max(y + 1)); } }
    if hi.0 == 0 { return Err("Empty".into()); }
    let part = image::imageops::crop_imm(&img, lo.0, lo.1, hi.0 - lo.0, hi.1 - lo.1).to_image();
    Ok(image::DynamicImage::ImageRgba8(part).resize(300, 220, image::imageops::FilterType::Triangle).into_rgba8())
}

impl Files {
    /// For the real app; tests use the default, which touches nothing.
    pub fn open() -> Self {
        let mut f = Self { config: super::super::preferences::config_dir(), ..Default::default() };
        if let Some(b) = f.config.as_ref().and_then(|d| fs::read(d.join("recent.json")).ok()) { f.recent = serde_json::from_slice(&b).unwrap_or_default(); }
        f.recent.retain(|r| r.path.is_file());
        f.recent.truncate(12);
        if let Some(root) = data_dir().map(|d| d.join("unsaved")) {
            for d in fs::read_dir(&root).into_iter().flatten().flatten() {
                let dir = d.path();
                let Ok(lock) = fs::OpenOptions::new().write(true).open(dir.join("lock")) else { continue };
                // Held: another window is working in there.
                if lock.try_lock().is_err() { continue; }
                let note = fs::read(dir.join("note.json")).ok().and_then(|b| serde_json::from_slice::<Note>(&b).ok());
                let when = fs::metadata(dir.join("work.ply")).and_then(|m| m.modified());
                match (note, when) { (Some(n), Ok(t)) => f.found.push(Found { dir, path: n.path, name: n.name, ago: t.elapsed().unwrap_or_default() }), _ => { let _ = fs::remove_dir_all(&dir); } }
            }
            f.found.sort_by_key(|x| x.ago);
            let dir = root.join(format!("{}-{}", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_nanos()));
            if fs::create_dir_all(&dir).is_ok() && let Ok(lock) = fs::File::create(dir.join("lock")) && lock.try_lock().is_ok() { f.keep = Some((dir, lock)); }
        }
        f
    }
    fn remember(&mut self, path: &Path, name: &str) {
        let path = fs::canonicalize(path).unwrap_or(path.to_path_buf());
        self.pictures.remove(&path);
        self.recent.retain(|r| r.path != path);
        self.recent.insert(0, Recent { path, name: name.into() });
        self.recent.truncate(12);
        self.write_recent();
    }
    pub fn forget(&mut self, path: &Path) { self.recent.retain(|r| r.path != path); if let Some(p) = picture_of(path) { let _ = fs::remove_file(p); } self.write_recent(); }
    fn write_recent(&self) { if let Some(d) = &self.config { let _ = fs::create_dir_all(d); if let Ok(b) = serde_json::to_vec_pretty(&self.recent) { let _ = put(&d.join("recent.json"), &b); } } }
    /// The picture of a recent file; read once.
    pub fn picture(&mut self, ctx: &Context, path: &Path) -> Option<egui::TextureHandle> {
        self.pictures.entry(path.to_path_buf()).or_insert_with(|| {
            let img = image::open(picture_of(path)?).ok()?.into_rgba8();
            Some(ctx.load_texture(path.to_string_lossy(), egui::ColorImage::from_rgba_unmultiplied([img.width() as usize, img.height() as usize], img.as_raw()), egui::TextureOptions::LINEAR))
        }).clone()
    }
    fn drop_kept(&mut self) { if let Some((d, _)) = &self.keep { let _ = fs::remove_file(d.join("work.ply")); let _ = fs::remove_file(d.join("note.json")); } self.kept = 0; }
    /// The app goes away as it should: nothing is left behind.
    pub fn leave(&mut self) { self.writing = None; if let Some((d, lock)) = self.keep.take() { drop(lock); let _ = fs::remove_dir_all(d); } }
    pub fn throw_away(&mut self, dir: &Path) { self.found.retain(|f| f.dir != dir); let _ = fs::remove_dir_all(dir); }
}

/// The project that belongs to a drawing from Smock, if one was saved.
fn project_beside(manifest: &Path) -> Option<PathBuf> {
    let dir = if manifest.is_dir() { manifest } else { manifest.parent()? };
    let p = PathBuf::from(fs::read_to_string(dir.join(".ply-project")).ok()?.trim());
    p.is_file().then_some(p)
}
pub(super) fn open_source(path: &Path) -> Result<(Project, Option<PathBuf>, Option<FileStamp>)> {
    if path.is_dir() || path.extension().is_some_and(|s| s == "json") {
        // The same drawing again: go on with what was made from it.
        if let Some(file) = project_beside(path) && let Ok((p, s)) = document::load(&file) {
            let same = |l: &document::SmockLink| { let a = fs::canonicalize(&l.manifest).ok(); let b = fs::canonicalize(if path.is_dir() { path.join("manifest.json") } else { path.to_path_buf() }).ok(); a.is_some() && a == b };
            if p.links.iter().any(same) { return Ok((p, Some(file), Some(s))); }
        }
        Ok((document::from_smock(path)?, None, None))
    } else { let (p, s) = document::load(path)?; Ok((p, Some(path.to_owned()), Some(s))) }
}
fn watch(ctx: &Context, paths: Vec<PathBuf>) -> Option<Watch> {
    let (tx, news) = mpsc::channel();
    let alive = Arc::new(());
    let (live, c, list) = (Arc::downgrade(&alive), ctx.clone(), paths.clone());
    // Smock asks this lock whether the drawing is open here.
    let locks = paths.iter().filter_map(|p| { let f = fs::OpenOptions::new().create(true).truncate(false).write(true).open(p.parent()?.join(".ply-open")).ok()?; f.try_lock().ok()?; Some(f) }).collect();
    std::thread::Builder::new().name("ply-smock".into()).spawn(move || {
        let mut seen: Vec<Option<(std::time::SystemTime, u64)>> = vec![None; list.len()];
        let mut tries = vec![0u8; list.len()];
        while live.strong_count() > 0 {
            for (i, p) in list.iter().enumerate() {
                let Some(now) = fs::metadata(p).ok().and_then(|m| Some((m.modified().ok()?, m.len()))) else { continue };
                if seen[i] == Some(now) { continue; }
                match document::read_smock(p) {
                    Ok(new) => { seen[i] = Some(now); tries[i] = 0; if tx.send((p.clone(), Ok(new))).is_err() { return; } c.request_repaint(); }
                    // Smock may be writing just now.
                    Err(_) if tries[i] < 6 => tries[i] += 1,
                    Err(e) => { seen[i] = Some(now); tries[i] = 0; let _ = tx.send((p.clone(), Err(e))); c.request_repaint(); }
                }
            }
            std::thread::sleep(Duration::from_millis(450));
        }
    }).ok()?;
    Some(Watch { paths, news, _alive: alive, _locks: locks })
}

impl Editor {
    /// Every frame: unsaved work, and what came from Smock.
    pub(super) fn keep_files(&mut self, ctx: &Context) {
        if self.files.keep.is_none() { return; }
        // ---- the line to Smock
        let paths: Vec<PathBuf> = self.project.links.iter().map(|l| l.manifest.clone()).collect();
        if self.files.watch.as_ref().map_or(!paths.is_empty(), |w| w.paths != paths) { self.files.waiting = None; self.files.watch = if paths.is_empty() { None } else { watch(ctx, paths) }; }
        if let Some(n) = self.files.watch.as_ref().and_then(|w| w.news.try_iter().last()) { self.files.waiting = Some(n); }
        let still = self.gesture.is_none() && self.canvas_drag.is_none() && self.timeline_drag.is_none() && self.worker.is_none() && self.dialog.is_none() && !ctx.input(|i| i.pointer.any_down());
        if still && let Some((path, news)) = self.files.waiting.take() { self.take_drawing(&path, news); }
        // ---- unsaved work
        if self.files.writing.as_ref().is_some_and(|w| !matches!(w.try_recv(), Err(mpsc::TryRecvError::Empty))) { self.files.writing = None; }
        let practice = self.learn_open && self.path.is_none();
        if !self.dirty() || practice { if self.files.kept != 0 && self.files.writing.is_none() { self.files.drop_kept(); } return; }
        if !still || self.files.writing.is_some() || self.files.kept == self.revision { return; }
        const EVERY: Duration = Duration::from_secs(6);
        let since = self.files.kept_at.map_or(EVERY, |t| t.elapsed());
        if since < EVERY { ctx.request_repaint_after(EVERY - since); return; }
        let Some((dir, _)) = &self.files.keep else { return };
        let (dir, p, note) = (dir.clone(), self.project.clone(), Note { path: self.path.clone(), name: self.project.name.clone() });
        let (tx, rx) = mpsc::channel();
        (self.files.kept, self.files.kept_at, self.files.writing) = (self.revision, Some(Instant::now()), Some(rx));
        let _ = std::thread::Builder::new().name("ply-keep".into()).spawn(move || {
            if let (Ok(a), Ok(b)) = (serde_json::to_vec(&p), serde_json::to_vec(&note)) { let _ = put(&dir.join("note.json"), &b).and_then(|_| put(&dir.join("work.ply"), &a)); }
            let _ = tx.send(());
        });
    }
    fn take_drawing(&mut self, path: &Path, news: std::result::Result<Incoming, String>) {
        let Some(i) = self.project.links.iter().position(|l| l.manifest == path) else { return };
        let new = match news { Ok(n) => n, Err(e) => { self.say(format!("{}: {e}", tr("The drawing from Smock could not be read")), true); return; } };
        let mut p = self.project.clone();
        match document::apply_smock(&mut p, i, new) {
            // Only what Smock says about where its file lies may be new: nothing to undo.
            Ok(r) if r.quiet() && r.missing.is_empty() => { let same = p.scene == self.project.scene; if same { self.project.links = p.links; } }
            Ok(r) => { if p.scene == self.project.scene && p.textures == self.project.textures { return; } self.edit(true, |old| { *old = p; Ok(()) }); self.drawing_came(&r); }
            Err(e) => self.say(e, true),
        }
    }
    /// Says in words what a new drawing changed.
    pub(super) fn drawing_came(&mut self, r: &RefreshReport) {
        self.course_refresh_epoch = self.course_refresh_epoch.wrapping_add(1);
        let mut s = tr("Updated from Smock").to_string();
        for (n, one) in [(r.updated, "pictures changed"), (r.added, "parts added"), (r.joints, "joints moved or made"), (r.remeshed, "meshes laid anew")] { if n > 0 { s.push_str(&format!(" · {n} {}", tr(one))); } }
        if !r.missing.is_empty() { s.push_str(&format!(" · {}: {}", tr("no longer in the drawing, kept here"), r.missing.join(", "))); }
        self.say(s, false);
    }
    /// After a project was saved: it is a recent one now, and its drawing knows where to find it.
    pub(super) fn saved_as(&mut self, path: &Path) {
        if self.files.config.is_none() { return; }
        self.files.remember(path, &self.project.name);
        for l in &self.project.links { if let Some(d) = l.manifest.parent() { let _ = fs::write(d.join(".ply-project"), fs::canonicalize(path).unwrap_or(path.to_path_buf()).to_string_lossy().as_bytes()); } }
        let (p, to) = (self.project.clone(), picture_of(&fs::canonicalize(path).unwrap_or(path.to_path_buf())));
        let _ = std::thread::Builder::new().name("ply-portrait".into()).spawn(move || if let (Some(to), Ok(img)) = (to, portrait(&p)) { if let Some(d) = to.parent() { let _ = fs::create_dir_all(d); } let _ = img.save(to); });
    }
    pub(super) fn opened(&mut self, path: Option<&Path>) { if let Some(p) = path && self.files.config.is_some() { self.files.remember(p, &self.project.name.clone()); if picture_of(&fs::canonicalize(p).unwrap_or(p.to_path_buf())).is_some_and(|q| !q.is_file()) { self.saved_as(p); } } }

    /// Brings back what was not saved last time. It counts as changed until it is saved.
    pub(super) fn bring_back(&mut self, f: &Found) {
        match document::load(&f.dir.join("work.ply")) {
            Ok((p, _)) => {
                let stamp = f.path.as_ref().and_then(|p| document::stamp(p).ok());
                let path = if stamp.is_some() { f.path.clone() } else { None };
                self.replace(p, path, stamp);
                self.revision = 1; self.next_revision = 2;
                self.files.throw_away(&f.dir);
                self.say(tr("Here is the work that was not saved. Save it to keep it."), false);
            }
            Err(e) => self.say(e, true),
        }
    }

    // ---- pictures
    pub(crate) fn import_images(&mut self, ctx: &Context) {
        self.worker(ctx, "Import image", || {
            let Some(list) = super::super::ask::files("Images",&["png", "jpg", "jpeg"]) else { return Reply::Cancelled };
            read_images(list)
        });
    }
    pub(super) fn drop_files(&mut self, ctx: &Context, list: Vec<PathBuf>) {
        let kind = |p: &PathBuf| p.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
        if let Some(p) = list.iter().find(|p| p.is_dir() || matches!(kind(p).as_str(), "ply" | "json")) { let p = p.clone(); self.perform_pending(ctx, Pending::OpenAt(p)); return; }
        let images: Vec<_> = list.iter().filter(|p| matches!(kind(p).as_str(), "png" | "jpg" | "jpeg")).cloned().collect();
        if !images.is_empty() { self.worker(ctx, "Import image", move || read_images(images)); }
        else if list.iter().any(|p| kind(p) == "smock") { self.say(tr("Open this drawing in Smock and press Send to Ply there."), true); }
        else { self.say(tr("Ply opens its own projects and PNG or JPEG pictures."), true); }
    }
    pub(super) fn place_images(&mut self, list: Vec<(String, Texture)>) {
        if list.is_empty() { return; }
        let empty = self.project.scene.attachments.is_empty() && self.project.scene.bones.len() <= 1;
        let size = list.iter().fold((1, 1), |s, (_, t)| (s.0.max(t.width), s.1.max(t.height)));
        // Layers that were saved as whole pages of one size lie on one another as they were drawn.
        let pages = list.len() > 1 && list.iter().all(|(_, t)| (t.width, t.height) == size);
        let bone = self.selected_bone().filter(|_| !empty).or_else(|| self.project.scene.bones.first().map(|b| b.id.clone()));
        let Some(bone) = bone else { return };
        let m = self.rig.by_id.get(&bone).map(|i| self.pose.world[*i]).unwrap_or(glam::Affine2::IDENTITY);
        let (n, name) = (list.len(), list[0].0.clone());
        let mut last = None;
        let done = self.edit(true, |p| {
            if empty { p.scene.canvas = Canvas { width: size.0, height: size.1 }; if p.name == "Untitled" && n == 1 { p.name = name; } }
            let c = p.scene.canvas;
            let gap = if pages || n == 1 { 0.0 } else { 24.0 };
            let wide: f32 = list.iter().map(|(_, t)| t.width as f32 + gap).sum();
            let mut x = c.width as f32 * 0.5 - wide * 0.5;
            for (name, t) in list {
                let (w, h) = (t.width as f32, t.height as f32);
                let at = if pages || n == 1 { GVec::new(c.width as f32 - w, c.height as f32 - h) * 0.5 } else { GVec::new(x, (c.height as f32 - h) * 0.5) };
                x += w + gap;
                let t_ = Transform::from_affine(m.inverse() * glam::Affine2::from_translation(at))?;
                last = Some(p.add_image(name, &bone, t, t_, true)?.0);
            }
            Ok(())
        });
        if done { if let Some(s) = last { self.set_selection(Selection::Slot(s)); self.tree = Tree::Slots; } self.camera.fit = true; self.home = false; }
    }

    // ---- the game
    pub(super) fn to_godot(&mut self, ctx: &Context, other: bool) {
        if self.project.scene.attachments.is_empty() { self.say(tr("There is nothing to show in the game yet. Bring pictures in first."), true); return; }
        let p = self.project.clone();
        let home = p.godot.clone().filter(|h| !other && h.game.join("project.godot").is_file());
        let (title, wrong) = (tr("Choose the folder of your Godot game"), tr("This folder is not a Godot game: it has no project.godot. Make a project in Godot first, then choose its folder."));
        self.worker(ctx, "Export", move || {
            let home = match home { Some(h) => h, None => {
                let Some(dir) = super::super::ask::folder(title) else { return Reply::Cancelled };
                let Some(game) = ply::godot::game_of(&dir) else { return Reply::Export(0, Err(wrong.into())) };
                ply::godot::Home { game, folder: ply::godot::folder_name(&p.name) }
            } };
            Reply::Godot(ply::godot::send(&home, &p).map(|s| (home, s)))
        });
    }
    pub(super) fn in_game(&mut self, home: ply::godot::Home, sent: ply::godot::Sent) {
        self.sent_epoch += 1;
        if self.project.godot.as_ref() != Some(&home) { let h = home.clone(); self.edit(false, |p| { p.godot = Some(h); Ok(()) }); }
        self.course_export_kinds[0] = self.course_export_kinds[0].wrapping_add(1);
        self.course_export_epoch = self.course_export_epoch.wrapping_add(1);
        let game = home.game.file_name().and_then(|n| n.to_str()).unwrap_or("Godot").to_string();
        if sent.first || sent.plugin { self.dialog = Some(Dialog::InGame(sent)); } else { self.say(format!("{} {game}: {}", tr("Updated in"), sent.scene), false); }
    }
}
fn read_images(mut list: Vec<PathBuf>) -> Reply {
    list.sort();
    Reply::Images(list.iter().map(|p| Texture::from_file(p).map(|t| (p.file_stem().and_then(|s| s.to_str()).unwrap_or("Image").to_owned(), t)).map_err(|e| format!("{}: {e}", p.file_name().and_then(|n| n.to_str()).unwrap_or("?")))).collect())
}
