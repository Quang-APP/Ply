//! Straight into the game: the figure, the player that shows it and a scene to drag into a level. Sending it
//! again puts the new one in the place of the old one; what Godot knows about the files stays valid.
use crate::{document::{self, Project}, model::Result};
use serde::{Deserialize, Serialize};
use std::{fs, io::Write, path::{Path, PathBuf}};

/// Where a figure lives: the folder of the game, and its own folder inside.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Home { pub game: PathBuf, pub folder: String }
#[derive(Clone, Debug, PartialEq)]
pub struct Sent { pub scene: String, pub folder: PathBuf, pub first: bool, pub plugin: bool }

macro_rules! addon { ($($f:literal),*) => { &[$(($f, include_str!(concat!("../godot/addons/ply/", $f)))),*] } }
const ADDON: &[(&str, &str)] = addon!("plugin.cfg", "editor/plugin.gd", "editor/plugin.gd.uid", "editor/ply_importer.gd", "editor/ply_importer.gd.uid",
    "runtime/ply_asset.gd", "runtime/ply_asset.gd.uid", "runtime/ply_compiler.gd", "runtime/ply_compiler.gd.uid", "runtime/ply_mixing.gd", "runtime/ply_mixing.gd.uid",
    "runtime/ply_player.gd", "runtime/ply_player.gd.uid", "runtime/ply_sway.gd", "runtime/ply_sway.gd.uid");
const PLUGIN: &str = "res://addons/ply/plugin.cfg";

/// The game a folder belongs to: itself, or the nearest one above that holds a project.godot.
pub fn game_of(dir: &Path) -> Option<PathBuf> { dir.ancestors().take(8).find(|d| d.join("project.godot").is_file()).map(Path::to_path_buf) }

fn err(e: impl std::fmt::Display) -> String { e.to_string() }
/// Writes only what is different, whole or not at all.
fn put(path: &Path, bytes: &[u8]) -> Result<bool> {
    if fs::read(path).is_ok_and(|b| b == bytes) { return Ok(false); }
    let dir = path.parent().ok_or("No folder")?;
    fs::create_dir_all(dir).map_err(err)?;
    let tmp = dir.join(format!(".ply-{}-{}.tmp", std::process::id(), path.file_name().and_then(|n| n.to_str()).unwrap_or("file")));
    let done = (|| { let mut f = fs::File::create(&tmp)?; f.write_all(bytes)?; f.sync_all()?; drop(f); fs::rename(&tmp, path) })();
    if done.is_err() { let _ = fs::remove_file(&tmp); }
    done.map_err(err)?;
    Ok(true)
}
/// Turns our importer on in project.godot; everything else in there stays as it is.
fn enable(text: &str) -> Option<String> {
    if text.lines().any(|l| l.trim_start().starts_with("enabled=") && l.contains(PLUGIN)) { return None; }
    let nl = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let mut lines: Vec<String> = text.lines().map(Into::into).collect();
    let head = lines.iter().position(|l| l.trim() == "[editor_plugins]");
    match head {
        Some(h) => {
            let end = lines[h + 1..].iter().position(|l| l.starts_with('[')).map_or(lines.len(), |i| h + 1 + i);
            match lines[h + 1..end].iter().position(|l| l.trim_start().starts_with("enabled=")).map(|i| h + 1 + i) {
                Some(i) => { let at = lines[i].rfind(')')?; let some = lines[i].contains('"'); lines[i].insert_str(at, &format!("{}\"{PLUGIN}\"", if some { ", " } else { "" })); }
                None => lines.insert(h + 1, format!("{nl}enabled=PackedStringArray(\"{PLUGIN}\")")),
            }
        }
        None => lines.push(format!("{nl}[editor_plugins]{nl}{nl}enabled=PackedStringArray(\"{PLUGIN}\")")),
    }
    Some(lines.join(nl) + nl)
}
/// A name that is good for a folder in every system and easy to type in a script.
pub fn folder_name(name: &str) -> String {
    let mut s = String::new();
    for c in name.chars().flat_map(char::to_lowercase) { if c.is_ascii_alphanumeric() { s.push(c) } else if let Some(p) = plain(c) { s.push(p) } else if !s.ends_with('_') && !s.is_empty() { s.push('_') } }
    let s = s.trim_matches('_').chars().take(40).collect::<String>();
    if s.is_empty() || matches!(s.as_str(), "con" | "prn" | "aux" | "nul") { "figure".into() } else { s }
}
/// Vietnamese letters without their marks.
fn plain(c: char) -> Option<char> {
    Some(match c {
        'à'..='ã' | 'ă' | 'ạ'..='ặ' => 'a', 'è'..='ê' | 'ẹ'..='ệ' => 'e', 'ì' | 'í' | 'ĩ' | 'ỉ' | 'ị' => 'i', 'ò'..='õ' | 'ơ' | 'ọ'..='ợ' => 'o',
        'ù' | 'ú' | 'ũ' | 'ư' | 'ụ'..='ự' => 'u', 'ý' | 'ỳ'..='ỹ' => 'y', 'đ' => 'd', _ => return None,
    })
}
/// The scene to drag into a level: its origin is the root bone, so the feet stand where it is put.
fn scene(p: &Project, folder: &str) -> String {
    let root = p.scene.bones.first().map_or((0.0, 0.0), |b| (b.rest.x, b.rest.y));
    let node: String = { let n: String = p.name.chars().filter(|c| !matches!(c, '.' | ':' | '@' | '/' | '"' | '%' | '\\') && !c.is_control()).collect(); if n.trim().is_empty() { "Figure".into() } else { n.trim().into() } };
    let play = p.scene.animations.iter().find(|a| a.looping && a.name.to_lowercase().contains("idle")).or(p.scene.animations.first()).map_or(String::new(), |a| format!("autoplay = {}\n", serde_json::to_string(&a.name).unwrap_or_default()));
    format!("[gd_scene load_steps=3 format=3]\n\n[ext_resource type=\"Script\" path=\"res://addons/ply/runtime/ply_player.gd\" id=\"1\"]\n[ext_resource type=\"Resource\" path=\"res://ply/{folder}/rig.plyanim\" id=\"2\"]\n\n[node name=\"{node}\" type=\"Node2D\"]\n\n[node name=\"Ply\" type=\"Node2D\" parent=\".\"]\nposition = Vector2({:?}, {:?})\nscript = ExtResource(\"1\")\nasset = ExtResource(\"2\")\n{play}", -root.0, -root.1)
}

/// Sends the figure into the game. Only files that Ply made there before are replaced.
pub fn send(home: &Home, p: &Project) -> Result<Sent> {
    let config = home.game.join("project.godot");
    let text = fs::read_to_string(&config).map_err(|_| "This is not a Godot game: there is no project.godot in the folder.".to_string())?;
    if home.folder.is_empty() || folder_name(&home.folder) != home.folder { return Err("Invalid folder name.".into()); }
    let json = document::runtime_export_json(p)?;
    let dir = home.game.join("ply").join(&home.folder);
    let rig = dir.join("rig.plyanim");
    let first = !rig.exists();
    if first && dir.is_dir() && fs::read_dir(&dir).is_ok_and(|mut d| d.next().is_some()) { return Err(format!("There is already something else in {}.", dir.display())); }
    for (name, text) in ADDON { put(&home.game.join("addons/ply").join(name), text.as_bytes())?; }
    // Pictures first, the rig that names them last: Godot never sees a rig without its pictures.
    let mut keep = std::collections::HashSet::new();
    for a in &p.scene.attachments { if keep.insert(a.texture.clone()) { put(&dir.join(&a.texture), &p.textures[&a.texture].png)?; } }
    for (name, text) in &p.notices { put(&dir.join("licenses").join(name), text.as_bytes())?; }
    put(&rig, &json)?;
    if let Ok(list) = fs::read_dir(dir.join("textures")) { for f in list.flatten() {
        let name = f.file_name().to_string_lossy().into_owned();
        let png = name.strip_suffix(".import").unwrap_or(&name);
        if png.ends_with(".png") && !keep.contains(&format!("textures/{png}")) { let _ = fs::remove_file(f.path()); }
    } }
    let file = format!("{}.tscn", home.folder);
    // The scene is theirs once it is there: they may have put a body and a shape into it.
    if !dir.join(&file).exists() { put(&dir.join(&file), scene(p, &home.folder).as_bytes())?; }
    let plugin = match enable(&text) { Some(t) => { put(&config, t.as_bytes())?; true } None => false };
    Ok(Sent { scene: format!("res://ply/{}/{file}", home.folder), folder: dir, first, plugin })
}

#[cfg(test)]
mod tests {
    use super::*;
    struct Dir(PathBuf);
    impl Drop for Dir { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }
    #[test]
    fn a_figure_moves_in_and_is_replaced_later() {
        let t = Dir(std::env::temp_dir().join(format!("ply-godot-{}", std::process::id())));
        let _ = fs::remove_dir_all(&t.0);
        fs::create_dir_all(t.0.join("levels")).unwrap();
        let p = crate::sample::courier().unwrap();
        let home = Home { game: t.0.clone(), folder: folder_name("Chàng Đưa Thư!") };
        assert_eq!(home.folder, "chang_dua_thu");
        assert!(send(&home, &p).is_err());
        fs::write(t.0.join("project.godot"), "config_version=5\n\n[application]\n\nconfig/name=\"My game\"\n").unwrap();
        assert_eq!(game_of(&t.0.join("levels")), Some(t.0.clone()));
        let s = send(&home, &p).unwrap();
        assert!(s.first && s.plugin);
        let dir = t.0.join("ply/chang_dua_thu");
        let rig: crate::model::Runtime = serde_json::from_slice(&fs::read(dir.join("rig.plyanim")).unwrap()).unwrap();
        for a in &rig.attachments { assert!(dir.join(&a.texture).is_file()); }
        let config = fs::read_to_string(t.0.join("project.godot")).unwrap();
        assert!(config.contains("config/name=\"My game\"") && config.contains("[editor_plugins]") && config.matches(PLUGIN).count() == 1);
        // What was changed in the scene stays; a picture that went is gone.
        fs::write(dir.join("chang_dua_thu.tscn"), "mine").unwrap();
        fs::write(dir.join("textures/old.png"), "x").unwrap();
        fs::write(dir.join("textures/old.png.import"), "x").unwrap();
        let s = send(&home, &p).unwrap();
        assert!(!s.first && !s.plugin);
        assert_eq!(fs::read_to_string(dir.join("chang_dua_thu.tscn")).unwrap(), "mine");
        assert!(!dir.join("textures/old.png").exists() && !dir.join("textures/old.png.import").exists());
        // A folder of theirs is not touched.
        fs::create_dir_all(t.0.join("ply/mine")).unwrap();
        fs::write(t.0.join("ply/mine/note.txt"), "x").unwrap();
        assert!(send(&Home { game: t.0.clone(), folder: "mine".into() }, &p).is_err());
    }
    #[test]
    fn the_importer_is_turned_on_beside_others() {
        assert!(enable("[editor_plugins]\n\nenabled=PackedStringArray(\"res://addons/ply/plugin.cfg\")\n").is_none());
        let t = enable("a=1\n\n[editor_plugins]\n\nenabled=PackedStringArray(\"res://addons/dialogue/plugin.cfg\")\n\n[input]\n\nx=1\n").unwrap();
        assert!(t.contains("enabled=PackedStringArray(\"res://addons/dialogue/plugin.cfg\", \"res://addons/ply/plugin.cfg\")") && t.ends_with("x=1\n"));
        assert!(enable("[editor_plugins]\n\nenabled=PackedStringArray()\n").unwrap().contains("PackedStringArray(\"res://addons/ply/plugin.cfg\")"));
    }
}
