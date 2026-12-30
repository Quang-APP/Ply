//! Progress is separate from saved projects, loaded only on opening Learn.
use serde::{Deserialize,Serialize};
use std::{collections::{BTreeMap,BTreeSet},path::PathBuf,io::Write};
#[derive(Clone,Debug,Default,Serialize,Deserialize,PartialEq,Eq)]
#[serde(default)]pub struct Progress{pub version:u32,pub legacy_done:BTreeSet<String>,pub done:BTreeSet<String>,pub step:BTreeMap<String,usize>,pub last:Option<String>}
pub struct Store{pub progress:Progress,path:Option<PathBuf>,pub warning:bool}
fn path()->Option<PathBuf>{super::super::preferences::config_dir().map(|p|p.join("learn-progress.json"))}
impl Store{
 pub fn open()->Self{Self::at(path())}
 pub(super) fn at(path:Option<PathBuf>)->Self{let mut progress:Progress=path.as_ref().and_then(|p|std::fs::read(p).ok()).and_then(|v|serde_json::from_slice(&v).ok()).unwrap_or_default();if progress.version!=2{progress.legacy_done.append(&mut progress.done);progress.step.clear();progress.last=None;progress.version=2;}Self{progress,path,warning:false}}
 pub fn save(&mut self){self.warning=self.write().is_err()}
 fn write(&self)->std::io::Result<()>{let Some(p)=&self.path else{return Ok(())};let Some(dir)=p.parent()else{return Ok(())};std::fs::create_dir_all(dir)?;
  let tmp=dir.join(format!(".learn-{}-{}.tmp",std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_nanos()));
  let result=(||{let mut f=std::fs::OpenOptions::new().create_new(true).write(true).open(&tmp)?;serde_json::to_writer(&mut f,&self.progress).map_err(std::io::Error::other)?;f.flush()?;f.sync_all()?;std::fs::rename(&tmp,p)?;#[cfg(unix)]{let _=std::fs::File::open(dir).and_then(|d|d.sync_all());}Ok(())})();if result.is_err(){let _=std::fs::remove_file(tmp);}result
 }
 pub fn visit(&mut self,id:&str,step:usize){if self.progress.last.as_deref()!=Some(id)||self.progress.step.get(id).copied()!=Some(step){self.progress.last=Some(id.into());self.progress.step.insert(id.into(),step.min(255));self.save()}}
 pub fn complete(&mut self,id:&str){if self.progress.done.contains(id)&&self.progress.step.get(id)==Some(&2)&&self.progress.last.as_deref()==Some(id){return}self.progress.done.insert(id.into());self.progress.step.insert(id.into(),2);self.progress.last=Some(id.into());self.save()}
}
#[cfg(test)]mod tests{use super::*;#[test]fn persists_progress_without_touching_projects(){let p=std::env::temp_dir().join(format!("ply-learn-test-{}-{}.json",std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));let mut s=Store::at(Some(p.clone()));s.visit("pivot",1);s.complete("pivot");let r=Store::at(Some(p.clone()));assert_eq!(s.progress,r.progress);assert!(!s.warning);std::fs::remove_file(p).unwrap();}}

#[cfg(test)]#[test]fn legacy_completions_are_retained_as_history_not_new_competencies(){
 let p=std::env::temp_dir().join(format!("ply-learn-migrate-{}-{}.json",std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_nanos()));
 std::fs::write(&p,br#"{"done":["pivot","finish"],"step":{"pivot":2},"last":"finish"}"#).unwrap();
 let mut s=Store::at(Some(p.clone()));assert!(s.progress.done.is_empty());assert!(s.progress.legacy_done.contains("pivot")&&s.progress.legacy_done.contains("finish"));
 s.complete("build-klea");let r=Store::at(Some(p.clone()));assert!(r.progress.done.contains("build-klea"));assert!(r.progress.legacy_done.contains("pivot"));assert!(!r.progress.done.contains("finish"));std::fs::remove_file(p).unwrap();
}

#[cfg(test)]#[test]fn completed_step_does_not_write_repeatedly(){
 let dir=std::env::temp_dir().join(format!("ply-learn-idempotent-{}-{}",std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_nanos()));
 let p=dir.join("learn.json");let mut s=Store::at(Some(p.clone()));s.complete("build-owl");
 assert!(p.is_file());std::fs::remove_file(&p).unwrap();
 // No disk write on every frame of an already completed lesson.
 s.complete("build-owl");assert!(!p.exists());
 s.complete("build-klea");assert!(p.is_file());std::fs::remove_dir_all(dir).unwrap();
}
