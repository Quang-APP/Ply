//! Small durable per-user workspace preferences. Project state, open file,
//! playhead, selection and transient dialogs are deliberately not persisted.
use serde::{Deserialize,Serialize};
use std::{fs,io::{Read,Write},path::{Path,PathBuf}};

const MAX_BYTES:u64=16*1024;
const VERSION:u32=1;
#[derive(Clone,Debug,PartialEq,Serialize,Deserialize)]
#[serde(default)]
pub struct Preferences{
 pub version:u32,pub dark:bool,pub vi:bool,pub reduce_motion:bool,
 pub timeline_h:f32,pub timeline_collapsed:bool,pub inspector_split:f32,pub inspector_width:f32,pub timeline_label_width:f32,pub learn_width:f32,
 pub learn_open:bool,pub show_bones:bool,pub show_grid:bool,pub snap:bool,pub fps:u32,
}
impl Default for Preferences{
 fn default()->Self{Self{version:VERSION,dark:true,vi:false,reduce_motion:false,timeline_h:220.,timeline_collapsed:false,inspector_split:0.55,inspector_width:264.,timeline_label_width:197.,learn_width:290.,learn_open:false,show_bones:true,show_grid:true,snap:true,fps:30}}
}
impl Preferences{
 fn normalize(mut self)->Self{
  let d=Self::default();self.version=VERSION;
  self.timeline_h=if self.timeline_h.is_finite(){self.timeline_h.clamp(110.,1800.)}else{d.timeline_h};
  self.inspector_split=if self.inspector_split.is_finite(){self.inspector_split.clamp(0.25,0.75)}else{d.inspector_split};
  self.inspector_width=if self.inspector_width.is_finite(){self.inspector_width.clamp(202.,540.)}else{d.inspector_width};
  self.timeline_label_width=if self.timeline_label_width.is_finite(){self.timeline_label_width.clamp(112.,600.)}else{d.timeline_label_width};
  self.learn_width=if self.learn_width.is_finite(){self.learn_width.clamp(218.,360.)}else{d.learn_width};
  if ![12,24,30,60].contains(&self.fps){self.fps=d.fps}self
 }
}
fn absolute(value:Option<std::ffi::OsString>)->Option<PathBuf>{value.map(PathBuf::from).filter(|p|p.is_absolute())}
pub(super) fn config_dir()->Option<PathBuf>{
 let root=if cfg!(windows){
  absolute(std::env::var_os("APPDATA")).or_else(||absolute(std::env::var_os("LOCALAPPDATA"))).or_else(||absolute(std::env::var_os("USERPROFILE")).map(|p|p.join("AppData/Roaming")))
 }else{
  // XDG requires absolute paths. Ignore invalid relative overrides rather than
  // accidentally writing a different file from each launch working directory.
  absolute(std::env::var_os("XDG_CONFIG_HOME")).or_else(||absolute(std::env::var_os("HOME")).map(|p|p.join(".config")))
 };root.map(|p|p.join("ply"))
}
fn read_small(path:&Path,max:u64)->std::io::Result<Vec<u8>>{
 let mut b=Vec::new();fs::File::open(path)?.take(max+1).read_to_end(&mut b)?;
 if b.len()as u64>max{return Err(std::io::Error::other("Preference file exceeds size limit"))}Ok(b)
}
type Fields=serde_json::Map<String,serde_json::Value>;
fn fields(p:&Preferences)->Fields{serde_json::to_value(p).expect("finite normalized preferences").as_object().expect("preferences object").clone()}
// Parse the envelope separately from individual fields. Ignore a malformed
// known field without discarding valid siblings, and retain unknown fields
// verbatim as JSON values when merging an explicit edit.
fn read_fields(path:&Path)->std::io::Result<Option<Fields>>{
 let bytes=match read_small(path,MAX_BYTES){Ok(b)=>b,Err(e) if e.kind()==std::io::ErrorKind::NotFound=>return Ok(None),Err(e)=>return Err(e)};
 let v:serde_json::Value=serde_json::from_slice(&bytes).map_err(std::io::Error::other)?;
 let f=v.as_object().ok_or_else(||std::io::Error::other("Invalid preference object"))?;
 if let Some(version)=f.get("version"){if version.as_u64()!=Some(VERSION as u64){return Err(std::io::Error::other("Unsupported preference version"))}}
 Ok(Some(f.clone()))
}
fn load_preferences(path:&Path)->Preferences{
 // 0.1.2–0.1.4 wrote only language.txt. Preserve that choice on first upgrade.
 let mut p=Preferences::default();
 if let Some(dir)=path.parent(){if let Ok(b)=read_small(&dir.join("language.txt"),5){p.vi=matches!(b.as_slice(),b"vi"|b"vi\n"|b"vi\r\n");}}
 if let Ok(Some(f))=read_fields(path){
  macro_rules! field{($name:ident)=>{if let Some(v)=f.get(stringify!($name)){if let Ok(x)=serde_json::from_value(v.clone()){p.$name=x;}}};}
  field!(dark);field!(vi);field!(reduce_motion);field!(timeline_h);field!(timeline_collapsed);field!(inspector_split);field!(inspector_width);field!(timeline_label_width);field!(learn_width);field!(learn_open);field!(show_bones);field!(show_grid);field!(snap);field!(fps);
 }
 p.normalize()
}
fn merge_preferences(path:&Path,previous:&Preferences,current:&Preferences)->std::io::Result<()>{
 let dir=path.parent().ok_or_else(||std::io::Error::other("Missing preference directory"))?;
 fs::create_dir_all(dir)?;
 // A stable separate lock is necessary because preferences.json is atomically
 // replaced. Keep the lock file, so concurrent processes share one lock inode.
 let lock=fs::OpenOptions::new().create(true).truncate(false).write(true).read(true).open(dir.join("preferences.lock"))?;
 lock.lock()?;
 let previous=fields(previous);let current=fields(current);
 // Never replace a malformed, oversized, or newer-version document. The caller
 // reports the error rather than silently resetting the user's saved data.
 let mut disk=read_fields(path)?.unwrap_or_else(||previous.clone());
 for(k,v)in current{if previous.get(&k)!=Some(&v){disk.insert(k,v);}}
 disk.insert("version".into(),VERSION.into());
 write_preferences(path,&disk)
}
fn write_preferences(path:&Path,p:&Fields)->std::io::Result<()>{
 let dir=path.parent().ok_or_else(||std::io::Error::other("Missing preference directory"))?;
 fs::create_dir_all(dir)?;
 let mut bytes=serde_json::to_vec(p).map_err(std::io::Error::other)?;bytes.push(b'\n');
 if bytes.len()as u64>MAX_BYTES{return Err(std::io::Error::other("Preference file exceeds size limit"))}
 let tmp=dir.join(format!(".preferences-{}-{}.tmp",std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_nanos()));
 let result=(||{
  let mut f=fs::OpenOptions::new().create_new(true).write(true).open(&tmp)?;
  f.write_all(&bytes)?;f.sync_all()?;drop(f);fs::rename(&tmp,path)?;
  #[cfg(unix)]{let _=fs::File::open(dir).and_then(|d|d.sync_all());}Ok(())
 })();if result.is_err(){let _=fs::remove_file(tmp);}result
}
pub struct Store{pub value:Preferences,path:Option<PathBuf>,attempted:Preferences,last_saved:Preferences,memory_only:bool}
impl Store{
 pub fn open()->Self{let path=config_dir().map(|p|p.join("preferences.json"));Self::at(path,false)}
 fn at(path:Option<PathBuf>,memory_only:bool)->Self{
  let value=path.as_deref().map_or_else(Preferences::default,load_preferences);
  Self{attempted:value.clone(),last_saved:value.clone(),value,path,memory_only}
 }
 pub fn memory()->Self{Self::at(None,true)}
 // Changes save after release/click; repeated frames or failures never rewrite.
 pub fn flush(&mut self,force:bool)->std::io::Result<()>{
  self.value=self.value.clone().normalize();
  if self.value==self.last_saved||(!force&&self.value==self.attempted){return Ok(())}
  self.attempted=self.value.clone();
  if self.memory_only{self.last_saved=self.value.clone();return Ok(())}
  let path=self.path.as_deref().ok_or_else(||std::io::Error::other("Missing per-user configuration directory"))?;
  merge_preferences(path,&self.last_saved,&self.value)?;self.last_saved=self.value.clone();Ok(())
 }
}
#[cfg(test)]
mod tests{
 use super::*;
 fn scratch()->PathBuf{let p=std::env::temp_dir().join(format!("ply-preferences-{}-{}",std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));fs::create_dir_all(&p).unwrap();p}
 #[test]fn upgrades_legacy_language_and_roundtrips_all_prefs(){
  let dir=scratch();let path=dir.join("preferences.json");fs::write(dir.join("language.txt"),"vi\n").unwrap();
  let mut s=Store::at(Some(path.clone()),false);assert!(s.value.vi&&s.value.dark);s.flush(false).unwrap();assert!(!path.exists());
  s.value.dark=false;s.value.vi=false;s.value.reduce_motion=true;s.value.timeline_h=360.;s.value.inspector_split=0.67;s.value.inspector_width=360.;s.value.timeline_label_width=244.;s.value.learn_width=300.;s.value.learn_open=true;s.value.show_bones=false;s.value.show_grid=false;s.value.snap=false;s.value.fps=60;s.value.timeline_collapsed=true;
  s.flush(false).unwrap();let expected=s.value.clone();let reopened=Store::at(Some(path.clone()),false);assert_eq!(reopened.value,expected);
  let untouched=fs::read(&path).unwrap();s.flush(false).unwrap();assert_eq!(fs::read(&path).unwrap(),untouched);
  assert_eq!(fs::read_dir(&dir).unwrap().count(),3);fs::remove_dir_all(dir).unwrap();
 }
 #[test]fn invalid_and_partial_preferences_are_safe(){
  let dir=scratch();let p=dir.join("preferences.json");
  fs::write(&p,r#"{"version":1,"dark":false,"vi":true,"timeline_h":-999,"inspector_split":123,"learn_width":2,"fps":999}"#).unwrap();
  let v=load_preferences(&p);assert!(!v.dark&&v.vi);assert_eq!(v.timeline_h,110.);assert_eq!(v.inspector_split,0.75);assert_eq!(v.inspector_width,264.);assert_eq!(v.timeline_label_width,197.);assert_eq!(v.learn_width,218.);assert_eq!(v.fps,30);
  fs::write(&p,r#"{"dark":false}"#).unwrap();assert!(!load_preferences(&p).dark);assert_eq!(load_preferences(&p).timeline_h,220.);
  fs::write(&p,"broken").unwrap();assert_eq!(load_preferences(&p),Preferences::default());
  fs::write(&p,vec![b' ';MAX_BYTES as usize+1]).unwrap();assert_eq!(load_preferences(&p),Preferences::default());
  assert!(absolute(Some("relative".into())).is_none());fs::remove_dir_all(dir).unwrap();
 }
 #[test]fn malformed_fields_and_unknown_values_survive_independent_edits(){
  let dir=scratch();let path=dir.join("preferences.json");
  fs::write(&path,r#"{"version":1,"dark":false,"vi":true,"fps":"invalid","timeline_h":null,"future_panel":{"width":40}}"#).unwrap();
  let mut a=Store::at(Some(path.clone()),false);let mut b=Store::at(Some(path.clone()),false);
  assert!(!a.value.dark&&a.value.vi);assert_eq!(a.value.fps,30);assert_eq!(a.value.timeline_h,220.);
  a.value.dark=true;a.flush(false).unwrap();b.value.vi=false;b.flush(false).unwrap();
  let disk=read_fields(&path).unwrap().unwrap();assert_eq!(disk["future_panel"],serde_json::json!({"width":40}));assert_eq!(disk["fps"],"invalid");
  let re=load_preferences(&path);assert!(re.dark&&!re.vi);
  b.value.fps=60;b.flush(false).unwrap();let re=load_preferences(&path);assert!(re.dark&&!re.vi);assert_eq!(re.fps,60);
  fs::remove_dir_all(dir).unwrap();
 }
 #[test]fn concurrent_edit_and_corrupt_protection(){
  let dir=scratch();let path=dir.join("preferences.json");
  let barrier=std::sync::Arc::new(std::sync::Barrier::new(2));
  std::thread::scope(|scope|{
   for dark in [true,false]{let barrier=barrier.clone();let path=path.clone();scope.spawn(move||{let mut s=Store::at(Some(path),false);if dark{s.value.dark=false;}else{s.value.vi=true;}barrier.wait();s.flush(false).unwrap();});}
  });let loaded=load_preferences(&path);assert!(!loaded.dark&&loaded.vi);
  for damaged in ["broken",r#"{"version":2,"dark":false}"#]{
   fs::write(&path,damaged).unwrap();let mut s=Store::at(Some(path.clone()),false);s.value.dark=!s.value.dark;
   assert!(s.flush(false).is_err());assert_eq!(fs::read_to_string(&path).unwrap(),damaged);
  }
  fs::remove_dir_all(dir).unwrap();
 }
 #[test]fn failed_save_retries_only_on_new_change_or_force(){
  let dir=scratch();let blocked=dir.join("not-a-dir");fs::write(&blocked,"file").unwrap();let p=blocked.join("preferences.json");
  let mut s=Store::at(Some(p.clone()),false);s.value.dark=false;assert!(s.flush(false).is_err());assert!(s.flush(false).is_ok());
  fs::remove_file(&blocked).unwrap();s.flush(true).unwrap();assert!(!load_preferences(&p).dark);fs::remove_dir_all(dir).unwrap();
 }
}
