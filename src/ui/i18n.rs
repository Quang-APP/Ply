use std::collections::HashMap;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool,Ordering};
static VI:AtomicBool=AtomicBool::new(false);
pub fn set_vi(v:bool){VI.store(v,Ordering::Relaxed)}
pub fn vi()->bool{VI.load(Ordering::Relaxed)}
pub fn vi_text(s:&'static str)->&'static str{static MAP:OnceLock<HashMap<&'static str,&'static str>>=OnceLock::new();MAP.get_or_init(||include_str!("vi.txt").lines().filter_map(|l|l.split_once('|')).collect()).get(s).copied().unwrap_or(s)}
pub fn tr(s:&'static str)->&'static str{if vi(){vi_text(s)}else{s}}
