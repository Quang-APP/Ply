use std::collections::HashMap;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool,Ordering};
static VI:AtomicBool=AtomicBool::new(false);
pub fn set_vi(v:bool){VI.store(v,Ordering::Relaxed)}
pub fn vi()->bool{VI.load(Ordering::Relaxed)}
pub fn tr(s:&'static str)->&'static str{if !vi(){return s}static MAP:OnceLock<HashMap<&'static str,&'static str>>=OnceLock::new();MAP.get_or_init(||include_str!("vi.txt").lines().filter_map(|l|l.split_once('|')).collect()).get(s).copied().unwrap_or(s)}

// English is the stable default, regardless of operating-system language.
// Read once at GUI launch; only an explicit user toggle writes this tiny file.
use std::{fs,io::{Read,Write},path::{Path,PathBuf}};
fn preference_path()->Option<PathBuf>{
 let root=if cfg!(windows){std::env::var_os("APPDATA").filter(|v|!v.is_empty()).map(PathBuf::from)}
 else{std::env::var_os("XDG_CONFIG_HOME").filter(|v|!v.is_empty()).map(PathBuf::from).or_else(||std::env::var_os("HOME").filter(|v|!v.is_empty()).map(|v|PathBuf::from(v).join(".config")))};
 root.map(|p|p.join("ply").join("language.txt"))
}
fn read_preference(path:&Path)->bool{
 let mut bytes=Vec::with_capacity(5);fs::File::open(path).and_then(|f|f.take(5).read_to_end(&mut bytes)).is_ok()&&matches!(bytes.as_slice(),b"vi"|b"vi\n"|b"vi\r\n")
}
pub fn preferred_language()->bool{preference_path().as_deref().is_some_and(read_preference)}
fn write_preference(path:&Path,vi:bool)->std::io::Result<()>{
 let dir=path.parent().ok_or_else(||std::io::Error::other("Missing preference directory"))?;fs::create_dir_all(dir)?;
 let tmp=dir.join(format!(".language-{}-{}.tmp",std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_nanos()));
 let result=(||{let mut f=fs::OpenOptions::new().create_new(true).write(true).open(&tmp)?;f.write_all(if vi{b"vi\n"}else{b"en\n"})?;f.sync_all()?;drop(f);fs::rename(&tmp,path)})();
 if result.is_err(){let _=fs::remove_file(&tmp);}result
}
pub fn persist_language(vi:bool)->std::io::Result<()>{let path=preference_path().ok_or_else(||std::io::Error::other("Missing preference directory"))?;write_preference(&path,vi)}
#[cfg(test)]mod tests{
 use super::*;
 #[test]fn locale_default_and_explicit_choice_persist(){
  let dir=std::env::temp_dir().join(format!("ply-language-test-{}-{}",std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));let p=dir.join("language.txt");
  assert!(!read_preference(&p));write_preference(&p,true).unwrap();assert!(read_preference(&p));write_preference(&p,false).unwrap();assert!(!read_preference(&p));fs::write(&p,"unknown").unwrap();assert!(!read_preference(&p));fs::write(&p,"vi        junk").unwrap();assert!(!read_preference(&p));assert_eq!(fs::read_dir(&dir).unwrap().count(),1);fs::remove_dir_all(dir).unwrap();
 }
}
