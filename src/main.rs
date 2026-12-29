#![cfg_attr(all(windows,not(debug_assertions)),windows_subsystem="windows")]
mod ui;
fn main(){
 let mut args=std::env::args_os().skip(1);let mut open=None;let mut dark=true;let mut vi=false;
 while let Some(a)=args.next(){
  if a=="--version"{println!("Ply {}",ply::VERSION);return}
  if a=="--help"{println!("Ply {}\nUsage: ply [--light] [--vi] [project.ply | Smock manifest.json | manifest directory]\n       ply --version\n       ply --demo-export NEW_FOLDER",ply::VERSION);return}
  if a=="--light"{dark=false;continue}if a=="--vi"{vi=true;continue}
  if a=="--demo-export"{let result=args.next().ok_or("Missing export folder".to_owned()).and_then(|p|ply::sample::courier().and_then(|s|ply::document::export_runtime(std::path::Path::new(&p),&s)));match result{Ok(p)=>println!("{}",p.display()),Err(e)=>{eprintln!("Ply: {e}");std::process::exit(1)}}return}
  if open.is_none(){open=Some(std::path::PathBuf::from(a));}else{eprintln!("Ply: unexpected argument");std::process::exit(2)}
 }
 if let Err(e)=ui::run(open,dark,vi){eprintln!("Ply: {e}");std::process::exit(1)}
}
