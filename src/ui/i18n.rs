use std::collections::HashMap;
use std::sync::OnceLock;
use std::cell::Cell;
// Language belongs to the editor's UI thread (like theme), not concurrent
// render/QA contexts or file-worker threads.
thread_local!{static VI:Cell<bool>=const{Cell::new(false)};}
pub fn set_vi(v:bool){VI.set(v)}
pub fn vi()->bool{VI.get()}
pub fn vi_text(s:&'static str)->&'static str{static MAP:OnceLock<HashMap<&'static str,&'static str>>=OnceLock::new();MAP.get_or_init(||include_str!("vi.txt").lines().filter_map(|l|l.split_once('|')).collect()).get(s).copied().unwrap_or(s)}
pub fn tr(s:&'static str)->&'static str{if vi(){vi_text(s)}else{s}}

#[cfg(test)]mod tests{use super::*;
 #[test]fn editor_languages_are_isolated_between_threads(){set_vi(true);let other=std::thread::spawn(||{set_vi(false);assert!(!vi());});other.join().unwrap();assert!(vi());set_vi(false);}
}
