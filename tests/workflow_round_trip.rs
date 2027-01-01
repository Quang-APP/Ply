// Independent black-box workflow gates: asset placement, animation, portable
// project persistence, non-destructive linked refresh and runtime export.
use glam::Vec2;
use image::{Rgba,RgbaImage};
use ply::{document::{self,Project,RasterCache},model::*};
use serde_json::{json,Value};
use std::{fs,path::{Path,PathBuf},sync::atomic::{AtomicU64,Ordering}};
static SEQ:AtomicU64=AtomicU64::new(0);
struct Scratch(PathBuf);
impl Scratch {
    fn new()->Self {
        let p=std::env::temp_dir().join(format!("ply-workflow-{}-{}",std::process::id(),SEQ.fetch_add(1,Ordering::Relaxed)));
        fs::create_dir(&p).unwrap(); Self(p)
    }
}
impl Drop for Scratch{fn drop(&mut self){let _=fs::remove_dir_all(&self.0);}}
fn png(p:&Path,w:u32,h:u32,pixel:[u8;4]){
    RgbaImage::from_pixel(w,h,Rgba(pixel)).save(p).unwrap();
}
fn write_manifest(p:&Path,assets:Value){
    fs::write(p,serde_json::to_vec(&json!({"schema":"ply.smock.assets","version":1,"canvas":{"width":16,"height":16},"source_project":null,"assets":assets})).unwrap()).unwrap();
}
fn assets(w:u32,h:u32,path:&str)->Value {
    json!([
        {"id":"100","name":"Base","image":path,"x":3,"y":4,"width":w,"height":h,"visible":true},
        {"id":"200","name":"Accent","image":"accent.png","x":5,"y":5,"width":2,"height":2,"visible":true}
    ])
}
fn fixture(dir:&Path)->PathBuf{
    png(&dir.join("base.png"),4,4,[200,40,10,255]);
    png(&dir.join("accent.png"),2,2,[10,50,220,255]);
    let m=dir.join("manifest.json");write_manifest(&m,assets(4,4,"base.png"));m
}
#[test]
fn smock_import_raster_order_and_animated_round_trip() {
    let t=Scratch::new();let m=fixture(&t.0);
    let mut p=document::from_smock(&m).unwrap();
    let rig=p.validate().unwrap();let pose=rig.evaluate(&p.scene,None,0.,false);
    let image=document::render(&p,&rig,&pose,None,&RasterCache::new(&p).unwrap()).unwrap();
    assert_eq!(image.get_pixel(3,4).0,[200,40,10,255],"cropped image anchored at canvas position");
    assert_eq!(image.get_pixel(5,5).0,[10,50,220,255],"front slot covers back slot");
    assert_eq!(image.get_pixel(2,4).0,[0,0,0,0],"outside asset stays transparent");
    let root=p.scene.bones[0].id.clone();
    let bone=p.add_bone("Arm".into(),Some(root),Vec2::new(3.,4.),Vec2::new(7.,4.)).unwrap();
    let slot=p.scene.slots[0].id.clone();p.rebind_slot(&slot,&bone).unwrap();
    let rig=p.validate().unwrap();let pose=rig.evaluate(&p.scene,None,0.,false);
    let rebound=document::render(&p,&rig,&pose,None,&RasterCache::new(&p).unwrap()).unwrap();
    assert_eq!(image,rebound,"rebind slot preserves artwork in rest pose");
    let a=p.add_animation("Move",1.).unwrap();
    let anim=p.scene.animation_mut(&a).unwrap();
    anim.set_key(&bone,Property::X,0.,3.).unwrap();anim.set_key(&bone,Property::X,1.,7.).unwrap();
    let scene=p.scene.clone();
    // Link refresh changes the texture, not the user's animation and rig.
    png(&t.0.join("base.png"),4,4,[10,200,30,255]);
    let report=document::refresh_smock(&mut p,0).unwrap();
    assert!(report.resized.is_empty());assert_eq!(p.scene,scene);
    let rig=p.validate().unwrap();let half=rig.evaluate(&p.scene,p.scene.animation(&a),0.5,false);
    let at=half.world[rig.by_id[&bone]].translation;
    assert!((at.x-5.).abs()<0.001,"halfway position = 5; actual {at:?}");
    let saved=t.0.join("puppet.ply");let stamp=document::save(&saved,&p,None).unwrap();
    let (opened,stamp2)=document::load(&saved).unwrap();assert_eq!(stamp,stamp2);assert_eq!(p,opened);
    let exported=document::export_runtime(&t.0.join("runtime"),&opened).unwrap();
    let parsed:Runtime=serde_json::from_slice(&fs::read(exported).unwrap()).unwrap();
    assert_eq!(parsed,opened.scene);parsed.validate().unwrap();
    for a in &parsed.attachments{assert!(t.0.join("runtime").join(&a.texture).is_file());}
}
#[test]
fn invalid_refresh_is_transactional_and_a_new_frame_keeps_its_place() {
    let t=Scratch::new();let m=fixture(&t.0);let mut p=document::from_smock(&m).unwrap();let old=p.clone();
    png(&t.0.join("base.png"),8,2,[30,40,50,255]);write_manifest(&m,assets(8,2,"base.png"));
    let r=document::refresh_smock(&mut p,0).unwrap();assert_eq!(r.resized.len(),1);
    let a=p.scene.attachment(&p.links[0].assets[0].attachment).unwrap();
    assert_eq!(p.textures[&a.texture].width,8);assert_eq!((a.width,a.height),(8,2),"no stretching");
    assert_eq!(a.transform,old.scene.attachment(&a.id).unwrap().transform,"same corner, same place");
    let previous=p.clone();
    write_manifest(&m,assets(8,2,"../base.png"));
    assert!(document::refresh_smock(&mut p,0).is_err());assert_eq!(p,previous);
}
#[test]
fn project_save_conflict_preserves_external_bytes() {
    let t=Scratch::new();let p=Project::empty("Rig",Canvas{width:64,height:64});
    let dst=t.0.join("project.ply");let stamp=document::save(&dst,&p,None).unwrap();
    fs::write(&dst,b"external edit").unwrap();
    assert!(document::save(&dst,&p,Some(stamp)).is_err());
    assert_eq!(fs::read(&dst).unwrap(),b"external edit");
    assert!(document::load(&dst).is_err());
}
#[test]
fn actual_sample_poses_and_exports_are_nonempty() {
    let t=Scratch::new();let p=ply::sample::courier().unwrap();let rig=p.validate().unwrap();
    let a=p.scene.animations.iter().find(|a|a.name=="Wave").unwrap();
    let cache=RasterCache::new(&p).unwrap();
    let first=document::render(&p,&rig,&rig.evaluate(&p.scene,Some(a),0.,false),None,&cache).unwrap();
    let later=document::render(&p,&rig,&rig.evaluate(&p.scene,Some(a),0.8,false),None,&cache).unwrap();
    assert!(first.pixels().filter(|p|p.0[3]>0).count()>5000,"sample not a blank canvas");
    assert_ne!(first,later,"animated sample changes actual rendered output");
    let n=document::export_sequence(&t.0.join("sequence"),&p,&a.id,2,None).unwrap();
    assert_eq!(n,5);assert!(t.0.join("sequence/frame-0004.png").exists());
    document::export_atlas(&t.0.join("atlas"),&p).unwrap();
    assert!(t.0.join("atlas/atlas.png").exists());
}

#[test]
fn actual_smock_bridge_fixture_and_refresh() {
    let t=Scratch::new();
    let manifest=t.0.join("manifest.json");
    let fixture=Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/smock_bridge");
    fs::create_dir(t.0.join("assets")).unwrap();
    for entry in fs::read_dir(fixture.join("assets")).unwrap() {
        let entry=entry.unwrap(); fs::copy(entry.path(),t.0.join("assets").join(entry.file_name())).unwrap();
    }
    fs::copy(fixture.join("manifest-v1.json"),&manifest).unwrap();
    let mut p=document::from_smock(&manifest).unwrap();
    assert_eq!(p.scene.canvas,Canvas{width:260,height:133});
    assert_eq!(p.scene.slots.len(),4);
    assert!(!p.scene.slots[2].visible);
    let head=p.links[0].assets.iter().find(|a|a.asset_id=="layer:2").unwrap().clone();
    assert_eq!((head.source_x,head.source_y,head.width,head.height),(100,20,40,41));
    let att=p.scene.attachment(&head.attachment).unwrap();let key=att.texture.clone();
    assert!(p.textures[&key].decode().unwrap().pixels().any(|pixel|pixel[3]==128));
    assert_eq!(p.scene.attachments[3].width,1);
    let root=p.scene.bones[0].id.clone();
    let bone=p.add_bone("Head".into(),Some(root),Vec2::new(120.,45.),Vec2::new(120.,60.)).unwrap();
    let slot=p.scene.attachment(&head.attachment).unwrap().slot.clone();p.rebind_slot(&slot,&bone).unwrap();
    let anim=p.add_animation("Nod",1.).unwrap();
    p.scene.animation_mut(&anim).unwrap().set_key(&bone,Property::Rotation,0.5,0.2).unwrap();
    let scene=p.scene.clone();
    fs::copy(fixture.join("manifest-v2.json"),&manifest).unwrap();
    let r=document::refresh_smock(&mut p,0).unwrap();
    assert_eq!(r.resized.len(),1);assert_eq!(r.moved.len(),1);
    assert_eq!(p.scene.bones,scene.bones);assert_eq!(p.scene.animations,scene.animations);assert_eq!(p.scene.slots,scene.slots);
    let rig=p.validate().unwrap();let pose=rig.evaluate(&p.scene,None,0.,false);let a=p.scene.attachment(&head.attachment).unwrap();
    let q=pose.vertices(&rig,p.scene.slot(&a.slot).unwrap(),a).unwrap().0;
    assert!(q[0].distance(Vec2::new(101.,21.))<0.01&&q[2].distance(Vec2::new(145.,64.))<0.01,"the new frame lies where Smock has it: {q:?}");
    assert_eq!(p.textures[&key].width,44);
    assert!(p.textures[&key].decode().unwrap().pixels().any(|pixel|pixel[3]==200));
}

#[test]
fn portable_notices_survive_rename_save_and_every_export() {
    let t=Scratch::new();let m=fixture(&t.0);let mut p=document::from_smock(&m).unwrap();
    let old=serde_json::to_vec(&p).unwrap();assert!(!String::from_utf8_lossy(&old).contains("notices"));
    let old_roundtrip:Project=serde_json::from_slice(&old).unwrap();assert_eq!(old_roundtrip,p);
    let notice="Copyright example\r\nKeep this notice.\r\n";
    p.notices.insert("ART-LICENSE.txt".into(),notice.into());p.name="Renamed rig".into();
    let anim=p.add_animation("Hold",1.).unwrap();
    let save=t.0.join("renamed.ply");document::save(&save,&p,None).unwrap();let(q,_)=document::load(&save).unwrap();assert_eq!(q,p);
    document::export_runtime(&t.0.join("runtime"),&q).unwrap();
    document::export_atlas(&t.0.join("atlas"),&q).unwrap();
    document::export_sequence(&t.0.join("sequence"),&q,&anim,1,None).unwrap();
    for dir in ["runtime","atlas","sequence"]{assert_eq!(fs::read(t.0.join(dir).join("licenses/ART-LICENSE.txt")).unwrap(),notice.as_bytes());}
    for bad in ["../escape.txt","/tmp/escape.txt","folder\\bad.txt","CON.txt","NUL.md","license.exe","bad.txt."]{let mut bad_q=q.clone();bad_q.notices.insert(bad.into(),"bad".into());assert!(bad_q.validate().is_err(),"{bad}");}
    let mut bad_q=q.clone();bad_q.notices.insert("art-license.txt".into(),"duplicate".into());assert!(bad_q.validate().is_err());
    let mut bad_q=q.clone();bad_q.notices.insert("large.txt".into(),"x".repeat(65537));assert!(bad_q.validate().is_err());
    assert_eq!(ply::sample::klea().unwrap().notices["Klea-LICENSE.md"].as_bytes(),include_bytes!("../assets/course/Klea-LICENSE.md"));
}

#[test]
fn relink_moved_smock_manifest_is_transactional_and_preserves_rig() {
 let t=Scratch::new();let original=t.0.join("original");fs::create_dir(&original).unwrap();
 let m=fixture(&original);let mut p=document::from_smock(&m).unwrap();
 let old=p.scene.clone();let moved=t.0.join("moved");fs::rename(&original,&moved).unwrap();
 assert!(document::refresh_smock(&mut p,0).is_err());
 let report=document::relink_smock(&mut p,0,&moved.join("manifest.json")).unwrap();
 assert_eq!(report.updated,0,"the pictures are the same");assert_eq!(p.scene,old);assert_eq!(p.links[0].manifest,fs::canonicalize(moved.join("manifest.json")).unwrap());
 let incompatible=t.0.join("incompatible");fs::create_dir(&incompatible).unwrap();let bad=fixture(&incompatible);
 write_manifest(&bad,json!([{"id":"not-the-source","name":"Other","image":"base.png","x":0,"y":0,"width":4,"height":4,"visible":true}]));
 let old=p.clone();assert!(document::relink_smock(&mut p,0,&bad).is_err());assert_eq!(p,old);
}

#[test]
fn runtime_export_rejects_over_budget_and_windows_path_collisions_before_publish(){
 let t=Scratch::new();let mut p=Project::empty("Budget",Canvas{width:64,height:64});let root=p.scene.bones[0].id.clone();
 // Header-only stand-ins make this a preflight test without allocating huge images.
 let mut header=vec![0u8;33];header[..8].copy_from_slice(&[137,80,78,71,13,10,26,10]);header[12..16].copy_from_slice(b"IHDR");header[16..20].copy_from_slice(&4096u32.to_be_bytes());header[20..24].copy_from_slice(&4096u32.to_be_bytes());
 for i in 0..5{p.add_image(format!("Texture {i}"),&root,document::Texture{width:4096,height:4096,png:std::sync::Arc::new(header.clone())},Transform::default(),true).unwrap();}
 p.validate().unwrap();
 let dst=t.0.join("budget");assert!(document::export_runtime(&dst,&p).unwrap_err().contains("64-Mpixel"));assert!(!dst.exists());
 let mut q=document::from_smock(&fixture(&t.0)).unwrap();
 let old=q.scene.attachments[0].texture.clone();let tex=q.textures.remove(&old).unwrap();
 q.scene.attachments[0].texture="textures/CON.png".into();q.textures.insert("textures/CON.png".into(),tex);
 assert!(document::runtime_export_json(&q).unwrap_err().contains("portable"));
}
