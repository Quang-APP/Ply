use ply::{document,model::*};use std::path::PathBuf;
fn main()->Result<()>{
 let project=PathBuf::from(std::env::args().nth(1).ok_or("Pass project path")?);
 let dest=PathBuf::from(std::env::args().nth(2).ok_or("Pass new output directory")?);
 let (p,_)=document::load(&project)?;let rig=p.validate()?;
 if p.scene.version!=CONSTRAINT_VERSION{return Err("Expected a v3 constraint project.".into())}
 document::export_runtime(&dest,&p)?;
 let mut frames=vec![];let mut draw=DrawList::new(&p.scene,&rig,None);
 for a in &p.scene.animations{
  for i in 0..=12{
   let time=a.duration*i as f32/12.;let pose=rig.evaluate(&p.scene,Some(a),time,false);
   if pose.skipped_constraints!=0||pose.skipped_ik!=0{return Err(format!("Skipped constraints at {}",time))}
   draw.deform(&p.scene,&pose);
   let bones:std::collections::BTreeMap<_,_>=p.scene.bones.iter().zip(&pose.world).map(|(b,m)|(&b.id,m.to_cols_array())).collect();
   let attachments:std::collections::BTreeMap<_,_>=draw.items.iter().map(|d|(&p.scene.attachments[d.attachment].id,d.positions.iter().map(|v|v.to_array()).collect::<Vec<_>>())).collect();
   frames.push(serde_json::json!({"animation":a.id,"time":time,"bones":bones,"attachments":attachments}));
  }
 }
 std::fs::write(dest.join("expected-poses.json"),serde_json::to_vec_pretty(&frames).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;
 if let Some(a)=p.scene.animations.first(){let pose=rig.evaluate(&p.scene,Some(a),a.duration/4.,false);let cache=document::RasterCache::new(&p)?;document::render(&p,&rig,&pose,None,&cache)?.save(dest.join("preview.png")).map_err(|e|e.to_string())?;}
 Ok(())
}
