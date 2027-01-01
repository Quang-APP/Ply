//! Renaming, copying and retiming whole animations and chosen keys.
use ply::{document::Project, model::*};

fn project()->(Project,String,String){
 let mut p=Project::empty("Test",Canvas::default());
 let root=p.scene.bones[0].id.clone();let id=p.add_animation("Walk",2.).unwrap();
 let a=p.scene.animation_mut(&id).unwrap();
 for (t,v) in [(0.,0.),(0.5,1.),(1.5,-1.),(2.,0.)]{a.set_key(&root,Property::Rotation,t,v).unwrap();}
 a.set_key(&root,Property::Y,1.,5.).unwrap();
 a.events.push(Event{time:0.5,name:"step".into(),value:String::new()});
 a.events.push(Event{time:2.,name:"end".into(),value:String::new()});
 (p,id,root)
}
fn times(a:&Animation,i:usize)->Vec<f32>{a.tracks[i].keys.iter().map(|k|k.time).collect()}
fn near(a:&[f32],b:&[f32]){assert!(a.len()==b.len()&&a.iter().zip(b).all(|(a,b)|(a-b).abs()<1e-4),"{a:?} {b:?}");}

#[test]fn a_whole_animation_gets_slower_and_faster_with_everything_in_it(){
 let (mut p,id,root)=project();let before=p.scene.animation(&id).unwrap().clone();
 for d in [3.,0.37,2.,3600.,2.]{
  let a=p.scene.animation_mut(&id).unwrap();let by=d/a.duration;let old=a.clone();a.stretch(d).unwrap();
  assert_eq!(a.duration,d);assert_eq!(*times(a,0).last().unwrap(),d,"the last key stays the last moment");
  near(&times(a,0)[1..2],&[times(&old,0)[1]*by]);assert_eq!(a.events[1].time,d);
  for u in [0.1,0.33,0.77]{let (x,y)=(old.track(&root,Property::Rotation).unwrap().sample(old.duration*u).unwrap(),a.track(&root,Property::Rotation).unwrap().sample(d*u).unwrap());assert!((x-y).abs()<2e-3,"{u}: {x} {y}");}
  p.scene.validate().unwrap();
 }
 let a=p.scene.animation_mut(&id).unwrap();near(&times(a,0),&times(&before,0));
 // Too short for its keys, or nonsense: nothing changes.
 let mut b=Animation::new("x".into(),"x".into(),1.);b.set_key(&root,Property::X,0.5,0.).unwrap();b.set_key(&root,Property::X,0.505,0.).unwrap();let was=b.clone();
 assert!(b.stretch(0.01).is_err()&&b.stretch(f32::NAN).is_err()&&b.stretch(0.).is_err());assert_eq!(b,was);
}
#[test]fn chosen_keys_are_pulled_apart_from_one_end(){
 let (mut p,id,_)=project();let a=p.scene.animation_mut(&id).unwrap();
 let k=|track,key|TimelineKey{track:TimelineTrack::Bone(track),key};
 let next=a.stretch_keys(&[k(0,0),k(0,1),k(1,0)],0.,1.4).unwrap();
 near(&times(a,0),&[0.,0.7,1.5,2.]);near(&times(a,1),&[1.4]);assert_eq!(next.len(),3);
 a.stretch_keys(&[k(0,0),k(0,1),k(1,0)],0.,1./1.4).unwrap();near(&times(a,0),&[0.,0.5,1.5,2.]);
 // Held at the right end; never beyond the clip and never through another key.
 a.stretch_keys(&[k(0,2),k(0,3)],2.,0.5).unwrap();near(&times(a,0),&[0.,0.5,1.75,2.]);
 let was=a.clone();assert!(a.stretch_keys(&[k(0,0),k(0,1)],0.,5.).is_err());assert!(a.stretch_keys(&[k(0,0),k(0,1)],0.,3.5).is_err());assert!(a.stretch_keys(&[k(0,0)],0.,-1.).is_err());assert_eq!(*a,was);
 p.scene.validate().unwrap();
}
#[test]fn animations_are_renamed_and_copied(){
 let (mut p,id,_)=project();
 let c=p.duplicate_animation(&id).unwrap();let d=p.duplicate_animation(&c).unwrap();
 let names:Vec<_>=p.scene.animations.iter().map(|a|a.name.as_str()).collect();assert_eq!(names,["Walk","Walk 2","Walk 3"]);
 assert!(c!=id&&d!=c);
 let (a,b)=(p.scene.animation(&id).unwrap(),p.scene.animation(&c).unwrap());assert_eq!((&a.tracks,&a.events,a.duration,a.looping),(&b.tracks,&b.events,b.duration,b.looping));
 // The copy is its own: changing it leaves the first one alone.
 let was=p.scene.animation(&id).unwrap().clone();p.scene.animation_mut(&c).unwrap().stretch(1.).unwrap();assert_eq!(*p.scene.animation(&id).unwrap(),was);
 p.rename_animation(&c," Run ").unwrap();assert_eq!(p.scene.animation(&c).unwrap().name,"Run");
 assert!(p.rename_animation(&c,"Walk").is_err()&&p.rename_animation(&c,"  ").is_err()&&p.rename_animation("none","A").is_err());p.rename_animation(&c,"Run").unwrap();
 p.scene.validate().unwrap();
}
