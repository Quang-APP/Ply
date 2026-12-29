use ply::{document,model::DrawList};
fn main()->Result<(),String>{
 let path=std::env::args_os().nth(1).ok_or("output directory")?;
 let p=ply::sample::courier()?;
 let runtime=document::export_runtime(std::path::Path::new(&path),&p)?;
 println!("{}",runtime.display());
 let rig=p.scene.validate()?;
 let mut samples=vec![];
 for a in &p.scene.animations{
  for t in [0.0,a.duration*0.25,a.duration*0.5,a.duration*0.75,a.duration]{
   let pose=rig.evaluate(&p.scene,Some(a),t,false);let mut draw=DrawList::new(&p.scene,&rig,None);draw.deform(&p.scene,&pose);
   samples.push(serde_json::json!({"animation":a.id,"time":t,"bones":p.scene.bones.iter().zip(&pose.world).map(|(b,m)|(b.id.clone(),m.to_cols_array())).collect::<std::collections::BTreeMap<_,_>>(),"attachments":draw.items.iter().map(|d|(p.scene.attachments[d.attachment].id.clone(),d.positions.iter().map(|v|v.to_array()).collect::<Vec<_>>())).collect::<std::collections::BTreeMap<_,_>>() }));
  }
 }
 let expected=std::path::Path::new(&path).join("expected-poses.json");
 std::fs::write(expected,serde_json::to_vec_pretty(&samples).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;
 Ok(())
}
