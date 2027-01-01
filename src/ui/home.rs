//! The first page: what was worked on lately, and the ways to begin.
use super::*;
use egui::{Align2, Sense};

fn card(ui: &mut Ui, size: Vec2, i: usize) -> (Rect, egui::Response, f32) {
    let t = theme();
    let (r, resp) = ui.allocate_exact_size(size, Sense::click());
    let m = super::super::motion::hover(&resp, ui.style().animation_time == 0.);
    let _ = i;
    let r = r.translate(vec2(0., -2. * m.hover));
    let base = t.panel.lerp_to_gamma(t.raised, 0.7);
    ui.painter().rect_filled(r, 14., base.lerp_to_gamma(t.hover, m.hover * 0.8));
    (r, resp, m.hover)
}
fn way(ui: &mut Ui, size: Vec2, i: usize, icon: super::super::motion::Icon, name: &str, what: &str) -> bool {
    let t = theme();
    let (r, resp, _) = card(ui, size, i);
    let q = Rect::from_center_size(pos2(r.left() + 35., r.top() + 34.), vec2(42., 42.));
    ui.painter().rect_filled(q, 12., t.tile(icon.family()));
    icon.live(ui.painter(), &resp, q.center(), 26., false, t.text);
    ui.painter().text(pos2(r.left() + 15., r.top() + 74.), Align2::LEFT_CENTER, name, bold(14.5), t.text);
    let g = ui.painter().layout(what.into(), font(12.), t.dim, r.width() - 28.);
    ui.painter().with_clip_rect(r).galley(pos2(r.left() + 15., r.top() + 87.), g, t.dim);
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, name));
    resp.clicked()
}

impl Editor {
    pub(super) fn show_home(&mut self, ui: &mut Ui, area: Rect, ctx: &Context) {
        let t = theme();
        ui.painter().rect_filled(area, 0., t.panel);
        let wide = (area.width() - 64.).min(960.);
        let r = Rect::from_min_max(pos2(area.center().x - wide * 0.5, area.top() + 14.), pos2(area.center().x + wide * 0.5, area.bottom() - 10.));
        let mut c = child(ui, "home", r);
        egui::ScrollArea::vertical().id_salt("home").auto_shrink([false, false]).show(&mut c, |ui| {
            ui.spacing_mut().item_spacing = vec2(12., 12.);
            ui.add_space((area.height() * 0.03).min(26.));
            ui.label(egui::RichText::new(tr("What do you want to bring to life?")).font(bold(22.)).color(t.text));
            self.found(ui);
            let n = if wide > 760. { 4. } else { 2. };
            let size = vec2(((wide - 14. - 12. * (n - 1.)) / n).floor(), 128.);
            egui::Grid::new("ways").spacing(vec2(12., 12.)).show(ui, |ui| {
                let smock = find_smock().is_some();
                let ways = [
                    (icons::BRUSH, tr("From Smock"), if smock { tr("Draw and cut the parts there, then press Send to Ply.") } else { tr("Install Smock to draw, cut and send a figure with its bones.") }),
                    (icons::IMAGES, tr("From pictures"), tr("One PNG for each part, or drop them here.")),
                    (icons::FOLDER, tr("Open a project"), tr("A .ply file you saved.")),
                    (icons::BOOK, tr("Learn step by step"), tr("Ten lessons: a little wizard learns to walk, run, jump and fight.")),
                ];
                for (i, (icon, name, what)) in ways.into_iter().enumerate() {
                    if way(ui, size, i, icon, name, what) { match i {
                        0 => self.start_smock(),
                        1 => { if self.dirty() { self.perform_pending(ctx, Pending::New); } else { self.do_pending(ctx, Pending::New); } if self.dialog.is_none() { self.home = true; self.import_images(ctx); } }
                        2 => self.perform_pending(ctx, Pending::Open),
                        _ => { self.home = false; if !self.learn_open { self.toggle_learn(); } }
                    } }
                    if (i + 1) as f32 % n == 0. { ui.end_row(); }
                }
            });
            if self.files.recent.is_empty() { self.road(ui, wide - 14.); } else {
                ui.add_space(6.);
                ui.label(egui::RichText::new(tr("Recent")).font(bold(14.)).color(t.dim));
                let n = (((wide - 14.) + 12.) / 190.).floor().max(2.);
                let size = vec2((((wide - 14.) - 12. * (n - 1.)) / n).floor(), 148.);
                egui::Grid::new("recent").spacing(vec2(12., 12.)).show(ui, |ui| for (i, f) in self.files.recent.clone().into_iter().enumerate() {
                    let (r, resp, hot) = card(ui, size, i);
                    let p = ui.painter().with_clip_rect(r);
                    let q = Rect::from_min_max(r.min + vec2(10., 10.), pos2(r.right() - 10., r.bottom() - 44.));
                    match self.files.picture(ctx, &f.path) {
                        Some(tex) => { let d = tex.resolution_vec2(); let k = (q.width() / d.x).min(q.height() / d.y).min(1.); p.image(tex.id(), Rect::from_center_size(q.center(), d * k), Rect::from_min_max(pos2(0., 0.), pos2(1., 1.)), Color32::WHITE); }
                        None => icons::FIGURE.paint(&p, q.center(), 40., false, t.dim.gamma_multiply(0.6)),
                    }
                    p.text(pos2(r.left() + 13., r.bottom() - 29.), Align2::LEFT_CENTER, &f.name, bold(13.), t.text);
                    p.text(pos2(r.left() + 13., r.bottom() - 13.), Align2::LEFT_CENTER, f.path.file_name().and_then(|n| n.to_str()).unwrap_or(""), font(11.), t.dim);
                    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &f.name));
                    let away = Rect::from_center_size(pos2(r.right() - 16., r.top() + 16.), vec2(22., 22.));
                    let x = ui.interact(away, resp.id.with("forget"), Sense::click()).on_hover_text(tr("Take off this list; the file stays"));
                    if hot > 0. || x.hovered() { if x.hovered() { ui.painter().rect_filled(away, 6., t.hover); } icons::X.paint(ui.painter(), away.center(), 13., false, t.dim); }
                    if x.clicked() { self.files.forget(&f.path); }
                    else if resp.on_hover_text(f.path.display().to_string()).clicked() { self.perform_pending(ctx, Pending::OpenAt(f.path.clone())); }
                    if (i + 1) as f32 % n == 0. { ui.end_row(); }
                });
            }
            ui.add_space(4.);
            ui.horizontal(|ui| {
                if button(ui, tr("Look at the sample figure"), false).clicked() { self.perform_pending(ctx, Pending::Demo); }
                if button(ui, tr("Empty project"), false).clicked() { self.perform_pending(ctx, Pending::New); }
                if self.course_doc_epoch > 0 && !self.project.scene.attachments.is_empty() && button(ui, tr("Back to the open project"), false).clicked() { self.home = false; }
            });
            if !self.status.is_empty() { ui.label(egui::RichText::new(&self.status).font(font(12.5)).color(if self.bad { t.bad } else { t.dim })); }
        });
    }
    /// The way from a drawing into a game, for someone who is here for the first time.
    fn road(&self, ui: &mut Ui, wide: f32) {
        let t = theme();
        ui.add_space(10.);
        ui.label(egui::RichText::new(tr("From a drawing to your game")).font(bold(14.)).color(t.dim));
        let (r, _) = ui.allocate_exact_size(vec2(wide, 176.), Sense::hover());
        ui.painter().rect_filled(r, 14., t.panel.lerp_to_gamma(t.raised, 0.45));
        let steps = [(icons::BRUSH, tr("Draw"), tr("one figure, in Smock")), (icons::SCISSORS, tr("Cut"), tr("into parts that will move")), (icons::BONE, tr("Bones"), tr("come by themselves from the joints")), (icons::KEYFRAME, tr("Move"), tr("drag the parts from pose to pose")), (icons::GAME, tr("Play"), tr("one press puts it into Godot"))];
        let w = r.width() / steps.len() as f32;
        for (i, (icon, name, what)) in steps.into_iter().enumerate() {
            let c = pos2(r.left() + w * (i as f32 + 0.5), r.top() + 58.);
            if i > 0 { icons::RIGHT.paint(ui.painter(), pos2(c.x - w * 0.5, c.y), 18., false, t.dim.gamma_multiply(0.7)); }
            ui.painter().rect_filled(Rect::from_center_size(c, vec2(66., 66.)), 18., t.tile(icon.family()));
            icon.paint(ui.painter(), c, 40., false, t.text);
            ui.painter().text(pos2(c.x, r.top() + 110.), Align2::CENTER_CENTER, name, bold(13.5), t.text);
            let g = ui.painter().layout(what.into(), font(11.5), t.dim, w - 22.);
            let g = { let mut job = (*g.job).clone(); job.halign = Align::Center; ui.painter().layout_job(job) };
            ui.painter().galley(pos2(c.x, r.top() + 122.), g, t.dim);
        }
    }
    /// Work that was left behind unsaved.
    fn found(&mut self, ui: &mut Ui) {
        let t = theme();
        let all = self.files.found.len();
        let few = if self.files.show_found { all } else { 2 };
        for f in self.files.found.iter().take(few).cloned().collect::<Vec<_>>() {
            egui::Frame::new().fill(t.tile(super::super::sheets::Family::Time)).corner_radius(12).inner_margin(egui::Margin::symmetric(14, 10)).show(ui, |ui| {
                ui.set_width(ui.available_width() - 14.);
                ui.horizontal(|ui| {
                    let (q, _) = ui.allocate_exact_size(vec2(24., 32.), Sense::hover());
                    icons::SAVE.paint(ui.painter(), q.center(), 22., false, t.text);
                    let m = (f.ago.as_secs() / 60).max(1);
                    let when = if m < 90 { format!("{m} {}", tr("min ago")) } else if m < 2880 { format!("{} {}", m / 60, tr("h ago")) } else { format!("{} {}", m / 1440, tr("d ago")) };
                    ui.vertical(|ui| { ui.spacing_mut().item_spacing.y = 1.; ui.label(egui::RichText::new(format!("{} {}", f.name, tr("was not saved when Ply closed."))).font(bold(13.5)).color(t.text)); ui.label(egui::RichText::new(when).font(font(12.)).color(t.dim)); });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if button(ui, tr("Throw away"), false).clicked() { self.files.throw_away(&f.dir); }
                        if button(ui, tr("Bring it back"), true).clicked() { self.bring_back(&f); }
                    });
                });
            });
        }
        if all > few { ui.horizontal(|ui| { if button(ui, tr("Show the older ones too"), false).clicked() { self.files.show_found = true; } }); }
    }
    fn start_smock(&mut self) {
        match find_smock() {
            Some(exe) => match std::process::Command::new(exe).spawn() {
                Ok(mut c) => { let _ = std::thread::spawn(move || { let _ = c.wait(); }); self.say(tr("Smock is opening. Cut the drawing with the scissors, then press Send to Ply."), false); }
                Err(e) => self.say(e.to_string(), true),
            },
            None => self.say(tr("Smock was not found on this computer. Install it first, then press this again."), true),
        }
    }
    /// What to do next, for a figure that is not finished yet.
    pub(in super::super) fn next_step(&self) -> &'static str {
        let s = &self.project.scene;
        if s.attachments.is_empty() { return tr("Drop pictures here, or press Send to Ply in Smock."); }
        if s.bones.len() < 2 { return tr("Next: press B and drag from one joint to the next to draw a bone."); }
        let root = &s.bones[0].id;
        if self.mode == Mode::Setup {
            if s.slots.iter().all(|x| x.bone == *root) { return tr("Next: choose a picture and tie it to its bone on the right."); }
            if s.animations.is_empty() { return tr("Ready. Press Animate at the top to make it move."); }
            return tr("Drag a joint to move it; the picture stays.");
        }
        if self.anim.is_none() { return tr("Make an animation first, then drag the parts."); }
        if self.current_animation().is_some_and(|a| a.tracks.is_empty()) { return tr("Drag an arm or a leg: a key is set where the playhead is."); }
        ""
    }
}
pub(super) fn find_smock() -> Option<PathBuf> {
    let exe = if cfg!(windows) { "smock.exe" } else { "smock" };
    let mut list: Vec<PathBuf> = std::env::var_os("SMOCK_APP").map(PathBuf::from).into_iter().collect();
    if let Some(p) = std::env::var_os("PATH") { list.extend(std::env::split_paths(&p).filter(|p| p.is_absolute()).map(|p| p.join(exe))); }
    if let Some(h) = std::env::var_os("HOME") { list.push(PathBuf::from(h).join(".local/bin").join(exe)); }
    if let Some(h) = std::env::var_os("LOCALAPPDATA") { list.push(PathBuf::from(h).join("Programs/Smock").join(exe)); }
    if let Some(d) = std::env::current_exe().ok().and_then(|p| p.parent().map(Path::to_path_buf)) { list.push(d.join(exe)); }
    list.into_iter().find(|p| p.is_file())
}
