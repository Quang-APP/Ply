#![cfg_attr(all(windows,not(debug_assertions)),windows_subsystem="windows")]
mod ui;
fn main(){
 let mut args=std::env::args_os().skip(1);let mut open=None;let mut dark=None;let mut vi=None;
 while let Some(a)=args.next(){
  if a=="--version"{println!("Ply {}",ply::VERSION);return}
  if a=="--help"{println!("Ply {}\nUsage: ply [--light | --dark] [--en | --vi] [project.ply | Smock manifest.json | manifest directory]\n       ply --version\n       ply --demo-export NEW_FOLDER (licensed Klea sample)\n       ply --legacy-test-export NEW_FOLDER (technical regression fixture)",ply::VERSION);return}
  if a=="--light"{dark=Some(false);continue}if a=="--dark"{dark=Some(true);continue}if a=="--vi"{vi=Some(true);continue}if a=="--en"{vi=Some(false);continue}
  if a=="--demo-export"||a=="--legacy-test-export"{let result=args.next().ok_or("Missing export folder".to_owned()).and_then(|p|{let sample=if a=="--demo-export"{ply::sample::klea()}else{ply::sample::courier()};sample.and_then(|s|ply::document::export_runtime(std::path::Path::new(&p),&s))});match result{Ok(p)=>println!("{}",p.display()),Err(e)=>{eprintln!("Ply: {e}");std::process::exit(1)}}return}
  if open.is_none(){open=Some(std::path::PathBuf::from(a));}else{eprintln!("Ply: unexpected argument");std::process::exit(2)}
 }
 if let Err(e)=ui::run(open,dark,vi){eprintln!("Ply: {e}");std::process::exit(1)}
}
