//! An opt-in local library of portable artist projects. The app never downloads
//! copyrighted artwork at launch or overwrites a learner's existing sample.
use crate::{document,model::Result};
use std::{fs,path::{Path,PathBuf}};
const MAX_PROJECTS:usize=64;
const MAX_PROJECT_BYTES:u64=128*1024*1024;
const MAX_PACK_BYTES:u64=384*1024*1024;

fn absolute(v:Option<std::ffi::OsString>)->Option<PathBuf>{v.map(PathBuf::from).filter(|p|p.is_absolute())}
pub fn directory()->Option<PathBuf>{
 let root=if cfg!(windows){
  absolute(std::env::var_os("LOCALAPPDATA")).or_else(||absolute(std::env::var_os("USERPROFILE")).map(|p|p.join("AppData/Local")))
 }else{absolute(std::env::var_os("XDG_DATA_HOME")).or_else(||absolute(std::env::var_os("HOME")).map(|p|p.join(".local/share")))};
 root.map(|p|p.join("ply/artist-samples"))
}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct Sample{pub title:String,pub path:PathBuf}
#[derive(Clone,Debug,Default,PartialEq,Eq)]
pub struct InstallReport{pub installed:usize,pub skipped:usize,pub failures:Vec<String>}
fn safe_name(path:&Path)->bool{
 let Some(name)=path.file_name().and_then(|n|n.to_str())else{return false};
 let base=name.split('.').next().unwrap_or("").to_ascii_lowercase();
 let reserved=matches!(base.as_str(),"con"|"prn"|"aux"|"nul")||(base.len()==4&&(base.starts_with("com")||base.starts_with("lpt"))&&base.as_bytes()[3].is_ascii_digit());
 name.len()<=120&&!name.starts_with('.')&&name.ends_with(".ply")&&!reserved&&name.bytes().all(|b|b.is_ascii_alphanumeric()||matches!(b,b' '|b'_'|b'-'|b'.'))
}
pub fn list(root:&Path)->Result<Vec<Sample>>{
 let dir=match fs::read_dir(root){Ok(dir)=>dir,Err(e)if e.kind()==std::io::ErrorKind::NotFound=>return Ok(vec![]),Err(e)=>return Err(e.to_string())};
 let mut items=Vec::new();
 for e in dir.take(MAX_PROJECTS*4){
  let e=e.map_err(|e|e.to_string())?;let p=e.path();
  if safe_name(&p)&&e.file_type().map_err(|e|e.to_string())?.is_file(){
   if e.metadata().map_err(|e|e.to_string())?.len()>MAX_PROJECT_BYTES{continue}
   let title=p.file_stem().and_then(|x|x.to_str()).unwrap_or("Artist sample").replace('_'," ");
   items.push(Sample{title,path:p});
  }
 }
 items.sort_by(|a,b|a.title.to_lowercase().cmp(&b.title.to_lowercase()).then(a.title.cmp(&b.title)));items.truncate(MAX_PROJECTS);Ok(items)
}
pub fn install_pack(src:&Path,dst:&Path)->Result<InstallReport>{
 if !src.is_dir(){return Err("Choose the extracted artist sample folder.".into())}
 let files=list(src)?;if files.is_empty(){return Err("No portable Ply artist projects found in this folder.".into())}
 let mut size=0u64;
 for f in &files{size=size.checked_add(fs::metadata(&f.path).map_err(|e|e.to_string())?.len()).ok_or("Artist pack too large.")?}
 if size>MAX_PACK_BYTES{return Err("Artist pack exceeds 384 MiB.".into())}
 fs::create_dir_all(dst).map_err(|e|e.to_string())?;
 let mut report=InstallReport::default();
 let mut existing=list(dst)?.iter().filter_map(|s|s.path.file_name()?.to_str().map(str::to_lowercase)).collect::<std::collections::HashSet<_>>();
 for f in files{
  let name=f.path.file_name().expect("safe file name");let dest=dst.join(name);
  let key=name.to_string_lossy().to_lowercase();
  if existing.contains(&key)||dest.exists(){report.skipped+=1;continue}
  if existing.len()>=MAX_PROJECTS{report.failures.push("Artist sample library reached its 64-project limit.".into());break}
  match document::load(&f.path).and_then(|(project,_)|{
   if project.notices.is_empty(){return Err("An artist project must include its source and licence notice.".into())}
   document::save(&dest,&project,None).map(|_|())
  }){
   Ok(())=>{existing.insert(key);report.installed+=1},Err(e)=>report.failures.push(format!("{}: {e}",f.title)),
  }
 }
 Ok(report)
}
#[cfg(test)]
mod tests{
 use super::*;
 use crate::{document::Project,model::Canvas};
 #[test]fn install_is_opt_in_validated_non_overwriting(){
  let base=std::env::temp_dir().join(format!("ply-artists-{}-{}",std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
  let src=base.join("pack");let dst=base.join("library");fs::create_dir_all(&src).unwrap();
  let mut p=Project::empty("Study",Canvas::default());p.notices.insert("LICENSE.txt".into(),"Example public domain test fixture.".into());
  document::save(&src.join("Study.ply"),&p,None).unwrap();
  fs::write(src.join("Bad.ply"),b"bad").unwrap();
  assert_eq!(list(&dst).unwrap().len(),0);
  let r=install_pack(&src,&dst).unwrap();assert_eq!((r.installed,r.failures.len()),(1,1));
  let bytes=fs::read(dst.join("Study.ply")).unwrap();
  let r=install_pack(&src,&dst).unwrap();assert_eq!((r.installed,r.skipped,r.failures.len()),(0,1,1));
  assert_eq!(bytes,fs::read(dst.join("Study.ply")).unwrap());assert_eq!(list(&dst).unwrap()[0].title,"Study");
  assert!(!dst.join("Bad.ply").exists());let _=fs::remove_dir_all(base);
 }
}
