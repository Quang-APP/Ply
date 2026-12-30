//! Default licensed artist sample and legacy technical regression rig.
use crate::{document::{Project,Texture},model::*};
use glam::{Affine2,Vec2};

/// Original CC BY authored walk, used by the editor and CLI. Validate the
/// portable document now; the editor lazily decodes visible textures.
pub fn klea()->Result<Project>{
    let mut p:Project=serde_json::from_slice(include_bytes!("../assets/course/Klea.ply")).map_err(|e|e.to_string())?;
    p.notices.insert("Klea-LICENSE.md".into(),include_str!("../assets/course/Klea-LICENSE.md").into());
    p.notices.insert("Klea-ATTRIBUTION.txt".into(),include_str!("../assets/course/Klea-ATTRIBUTION.txt").into());
    p.validate()?;Ok(p)
}
fn bone(p:&mut Project,name:&str,parent:&str,a:[f32;2],b:[f32;2])->Result<Id>{
    p.add_bone(name.into(),Some(parent.into()),Vec2::from_array(a),Vec2::from_array(b))
}
fn art(p:&mut Project,name:&str,bone:&str,at:[f32;2],bytes:&[u8])->Result<(Id,Id)>{
    let rig=p.scene.validate()?;let pose=rig.evaluate(&p.scene,None,0.,false);
    let i=rig.by_id[bone];let local=Transform::from_affine(pose.world[i].inverse()*Affine2::from_translation(Vec2::from_array(at)))?;
    p.add_image(name.into(),bone,Texture::from_png(bytes.to_vec())?,local,true)
}
macro_rules! png{($n:literal)=>{include_bytes!(concat!("../assets/sample/",$n,".png")).as_slice()};}
pub fn courier()->Result<Project>{
    let mut p=Project::empty("Clockwork Courier",Canvas{width:768,height:768});
    let root=p.scene.bones[0].id.clone();p.scene.bones[0].rest=Transform::at(384.,560.,0.);
    let hips=bone(&mut p,"Hips",&root,[384.,425.],[384.,400.])?;
    let torso=bone(&mut p,"Torso",&hips,[384.,425.],[384.,315.])?;
    let head=bone(&mut p,"Head",&torso,[384.,315.],[384.,225.])?;
    let lt=bone(&mut p,"Thigh.L",&hips,[365.,425.],[345.,490.])?;
    let ls=bone(&mut p,"Shin.L",&lt,[345.,490.],[344.,550.])?;
    let lf=bone(&mut p,"Boot.L",&ls,[344.,550.],[310.,558.])?;
    let rt=bone(&mut p,"Thigh.R",&hips,[403.,425.],[423.,490.])?;
    let rs=bone(&mut p,"Shin.R",&rt,[423.,490.],[424.,550.])?;
    let rf=bone(&mut p,"Boot.R",&rs,[424.,550.],[458.,558.])?;
    let lu=bone(&mut p,"Arm.L",&torso,[335.,330.],[287.,396.])?;
    let ll=bone(&mut p,"Forearm.L",&lu,[287.,396.],[268.,462.])?;
    let lh=bone(&mut p,"Hand.L",&ll,[268.,462.],[268.,487.])?;
    let ru=bone(&mut p,"Arm.R",&torso,[453.,330.],[501.,396.])?;
    let rl=bone(&mut p,"Forearm.R",&ru,[501.,396.],[520.,462.])?;
    let rh=bone(&mut p,"Hand.R",&rl,[520.,462.],[520.,487.])?;
    let target=bone(&mut p,"Hand IK.L",&root,[268.,462.],[281.,462.])?;
    // Back-to-front art. All local transforms derived from their designed world pivots.
    art(&mut p,"Satchel",&torso,[315.,302.],png!("pack"))?;
    art(&mut p,"Thigh.L",&lt,[318.,405.],png!("left_thigh"))?;
    art(&mut p,"Thigh.R",&rt,[382.,405.],png!("right_thigh"))?;
    art(&mut p,"Shin.L",&ls,[321.,474.],png!("left_shin"))?;
    art(&mut p,"Shin.R",&rs,[399.,474.],png!("right_shin"))?;
    art(&mut p,"Boot.L",&lf,[287.,530.],png!("left_boot"))?;
    art(&mut p,"Boot.R",&rf,[399.,530.],png!("right_boot"))?;
    art(&mut p,"Arm.L",&lu,[266.,307.],png!("left_upper"))?;
    art(&mut p,"Arm.R",&ru,[429.,307.],png!("right_upper"))?;
    art(&mut p,"Torso",&torso,[315.,298.],png!("torso"))?;
    art(&mut p,"Forearm.L",&ll,[244.,376.],png!("left_lower"))?;
    art(&mut p,"Forearm.R",&rl,[481.,376.],png!("right_lower"))?;
    art(&mut p,"Hand.L",&lh,[243.,449.],png!("left_hand"))?;
    art(&mut p,"Hand.R",&rh,[499.,449.],png!("right_hand"))?;
    let (scarf_slot,scarf)=art(&mut p,"Scarf (weighted)",&torso,[320.,284.],png!("scarf"))?;
    art(&mut p,"Helmet",&head,[306.,172.],png!("head"))?;
    // The scarf is a real bind-pose weighted mesh, not a fake grid overlay.
    {
        let rig=p.scene.validate()?;let pose=rig.evaluate(&p.scene,None,0.,false);
        let ai=p.scene.attachments.iter().position(|a|a.id==scarf).unwrap();
        let a=&p.scene.attachments[ai];let s=p.scene.slot(&scarf_slot).unwrap();let world=pose.slot_transform(&rig,s,a).unwrap();
        let mut mesh=grid_mesh(a.width,a.height,6,3)?;
        for v in &mut mesh.vertices {let w=(1.-v.v)*0.75+0.1;bind_vertex(v,world,&rig,&pose,&[(head.clone(),w),(torso.clone(),1.-w)])?;}
        p.scene.attachments[ai].mesh=Some(mesh);
    }
    let ik=p.add_ik(&lu,&ll,&target)?;let c=p.scene.constraints.iter_mut().find(|c|c.id==ik).unwrap();c.name="Hand reach.L".into();c.bend=-1;
    let skin=p.add_skin("Courier");p.scene.default_skin=Some(skin.clone());
    // Actual scalar keys, editable curves, events and independent IK-target movement.
    let aid=p.add_animation("Idle",2.0)?;
    for (b,prop,offset) in [(&torso,Property::Rotation,0.035),(&head,Property::Rotation,-0.045),(&hips,Property::Y,-5.)]{
        let rest=p.scene.bone(b).unwrap().rest.get(prop);let a=p.scene.animation_mut(&aid).unwrap();
        for (t,v) in [(0.,rest),(1.,rest+offset),(2.,rest)]{a.set_key(b,prop,t,v)?}
        for k in &mut a.tracks.last_mut().unwrap().keys{k.interpolation=Interpolation::Bezier;k.curve=[0.4,0.,0.6,1.];}
    }
    let wave=p.add_animation("Wave",2.4)?;
    let keys=[(&ru,Property::Rotation,vec![(0.,0.),(0.45,-1.45),(1.85,-1.45),(2.4,0.)]),
              (&rl,Property::Rotation,vec![(0.,0.),(0.45,-0.75),(0.8,-1.5),(1.15,-0.65),(1.5,-1.5),(1.85,-0.75),(2.4,0.)]),
              (&head,Property::Rotation,vec![(0.,0.),(0.7,0.12),(1.7,0.12),(2.4,0.)]),
              (&target,Property::Y,vec![(0.,0.),(1.2,-16.),(2.4,0.)])];
    for (b,prop,ks) in keys{
        let rest=p.scene.bone(b).unwrap().rest.get(prop);let a=p.scene.animation_mut(&wave).unwrap();
        for (t,v) in ks{a.set_key(b,prop,t,rest+v)?}
        for k in &mut a.tracks.last_mut().unwrap().keys{k.interpolation=Interpolation::Bezier;k.curve=[0.35,0.,0.65,1.]}
    }
    p.scene.animation_mut(&wave).unwrap().events.push(Event{time:0.45,name:"wave_start".into(),value:"hello".into()});
    let walk=p.add_animation("Walk",1.0)?;
    for (b,prop,amps) in [(&lt,Property::Rotation,[0.25,-0.24,0.25]),(&rt,Property::Rotation,[-0.24,0.25,-0.24]),(&ls,Property::Rotation,[0.18,-0.2,0.18]),(&rs,Property::Rotation,[-0.2,0.18,-0.2]),(&hips,Property::Y,[-4.,3.,-4.]),(&ru,Property::Rotation,[-0.16,0.18,-0.16])]{let rest=p.scene.bone(b).unwrap().rest.get(prop);let a=p.scene.animation_mut(&walk).unwrap();for (t,v)in [0.,0.5,1.].into_iter().zip(amps){a.set_key(b,prop,t,rest+v)?}}
    p.scene.animation_mut(&walk).unwrap().events.extend([Event{time:0.25,name:"footstep".into(),value:"L".into()},Event{time:0.75,name:"footstep".into(),value:"R".into()}]);
    p.validate()?;Ok(p)
}
