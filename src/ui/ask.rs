//! Asks for files with the window of the system. For trying the app out without a person, `PLY_CHOOSE` names a text
//! file whose lines are the answer to every question.
use std::path::PathBuf;

fn script() -> Option<Vec<PathBuf>> {
    let f = std::env::var_os("PLY_CHOOSE")?;
    Some(std::fs::read_to_string(f).unwrap_or_default().lines().filter(|l| !l.is_empty()).map(PathBuf::from).collect())
}
pub fn file(kind: &str, ends: &[&str]) -> Option<PathBuf> {
    if let Some(s) = script() { return s.into_iter().next(); }
    rfd::FileDialog::new().add_filter(kind, ends).pick_file()
}
pub fn files(kind: &str, ends: &[&str]) -> Option<Vec<PathBuf>> {
    if let Some(s) = script() { return Some(s).filter(|s| !s.is_empty()); }
    rfd::FileDialog::new().add_filter(kind, ends).pick_files()
}
pub fn folder(title: &str) -> Option<PathBuf> {
    if let Some(s) = script() { return s.into_iter().next(); }
    let d = rfd::FileDialog::new();
    if title.is_empty() { d } else { d.set_title(title) }.pick_folder()
}
pub fn save(name: &str, kind: &str, ends: &[&str]) -> Option<PathBuf> {
    if let Some(s) = script() { return s.into_iter().next(); }
    rfd::FileDialog::new().set_file_name(name).add_filter(kind, ends).save_file()
}
