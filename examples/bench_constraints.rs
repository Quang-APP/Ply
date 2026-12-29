// Measure CPU authoring/runtime pose and draw preparation only, not GPU FPS.
use ply::{document,model::*};
use std::{alloc::{GlobalAlloc,Layout,System},sync::atomic::{AtomicUsize,Ordering},time::Instant,path::PathBuf};
struct Count;
static ALLOCS:AtomicUsize=AtomicUsize::new(0);
unsafe impl GlobalAlloc for Count{
 unsafe fn alloc(&self,l:Layout)->*mut u8{ALLOCS.fetch_add(1,Ordering::Relaxed);unsafe{System.alloc(l)}}
 unsafe fn realloc(&self,p:*mut u8,l:Layout,n:usize)->*mut u8{ALLOCS.fetch_add(1,Ordering::Relaxed);unsafe{System.realloc(p,l,n)}}
 unsafe fn dealloc(&self,p:*mut u8,l:Layout){unsafe{System.dealloc(p,l)}}
}
#[global_allocator]static A:Count=Count;
fn main()->Result<()>{
 for file in std::env::args().skip(1){let (p,_)=document::load(&PathBuf::from(file))?;let rig=p.validate()?;let a=p.scene.animations.first().ok_or("No animation")?;
 let mut pose=Pose::default();let mut draw=DrawList::new(&p.scene,&rig,None);let frames=2400;
 let sample=|i:usize,pose:&mut Pose,draw:&mut DrawList|{rig.evaluate_into(&p.scene,Some(a),(i%240)as f32/239.*a.duration,false,pose);draw.deform(&p.scene,pose);std::hint::black_box(&*draw);};
 for i in 0..frames{sample(i,&mut pose,&mut draw)}
 let mut times=[0.;5];let mut counts=[0;5];
 for j in 0..5{ALLOCS.store(0,Ordering::Relaxed);let start=Instant::now();for i in 0..frames{sample(i,&mut pose,&mut draw)}times[j]=start.elapsed().as_secs_f64()*1e6/frames as f64;counts[j]=ALLOCS.load(Ordering::Relaxed);}
 times.sort_by(f64::total_cmp);
 println!("{}: {} bones, {} path followers, {} attached vertices; median {:.3} us/frame ({:.3}–{:.3}); alloc/realloc counts {:?} per {} frames; skipped {}.",p.name,p.scene.bones.len(),p.scene.path_constraints.iter().map(|c|c.followers.len()).sum::<usize>(),p.scene.attachments.iter().map(|a|a.mesh.as_ref().map_or(4,|m|m.vertices.len())).sum::<usize>(),times[2],times[0],times[4],counts,frames,pose.skipped_constraints);
 }Ok(())
}
