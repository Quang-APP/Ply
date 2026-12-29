//! Progress is separate from saved projects, loaded only on opening Learn.
use serde::{Deserialize,Serialize};
use std::{collections::{BTreeMap,BTreeSet},path::PathBuf,io::Write};
#[derive(Clone,Debug,Default,Serialize,Deserialize,PartialEq,Eq)]
#[serde(default)]pub struct Progress{pub done:BTreeSet<String>,pub step:BTreeMap<String,usize>,pub last:Option<String>}
pub struct Store{pub progress:Progress,path:Option<PathBuf>,pub warning:bool}
fn path()->Option<PathBuf>{
 let root=if cfg!(windows){std::env::var_os("APPDATA").map(PathBuf::from)}
 else{std::env::var_os("XDG_CONFIG_HOME").filter(|v|!v.is_empty()).map(PathBuf::from).or_else(||std::env::var_os("HOME").map(|v|PathBuf::from(v).join(".config")))};
 root.map(|p|p.join("ply").join("learn-progress.json"))
}
impl Store{
 pub fn open()->Self{Self::at(path())}
 pub(super) fn at(path:Option<PathBuf>)->Self{let progress=path.as_ref().and_then(|p|std::fs::read(p).ok()).and_then(|v|serde_json::from_slice(&v).ok()).unwrap_or_default();Self{progress,path,warning:false}}
 pub fn save(&mut self){self.warning=self.write().is_err()}
 fn write(&self)->std::io::Result<()>{let Some(p)=&self.path else{return Ok(())};let Some(dir)=p.parent()else{return Ok(())};std::fs::create_dir_all(dir)?;
  let tmp=dir.join(format!(".learn-{}-{}.tmp",std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_nanos()));
  let result=(||{let mut f=std::fs::OpenOptions::new().create_new(true).write(true).open(&tmp)?;serde_json::to_writer(&mut f,&self.progress).map_err(std::io::Error::other)?;f.flush()?;f.sync_all()?;std::fs::rename(&tmp,p)})();if result.is_err(){let _=std::fs::remove_file(tmp);}result
 }
 pub fn visit(&mut self,id:&str,step:usize){if self.progress.last.as_deref()!=Some(id)||self.progress.step.get(id).copied()!=Some(step){self.progress.last=Some(id.into());self.progress.step.insert(id.into(),step.min(2));self.save()}}
 pub fn complete(&mut self,id:&str){self.progress.done.insert(id.into());self.progress.step.insert(id.into(),2);self.progress.last=Some(id.into());self.save()}
}
#[cfg(test)]mod tests{use super::*;#[test]fn persists_progress_without_touching_projects(){let p=std::env::temp_dir().join(format!("ply-learn-test-{}-{}.json",std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));let mut s=Store::at(Some(p.clone()));s.visit("pivot",1);s.complete("pivot");let r=Store::at(Some(p.clone()));assert_eq!(s.progress,r.progress);assert!(!s.warning);std::fs::remove_file(p).unwrap();}}
