//! Original editable practice projects. No file I/O or generation before launch.
use ply::{document::{Project,Texture},model::*,sample};
use glam::{Affine2,Vec2};
use image::{Rgba,RgbaImage};

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Exercise { Arm,ArmParent,ArmBind,ArmDone,Ribbon,RibbonDone,RibbonDeform,Courier,ArmIdle,ArmAction,CourierLab,Lumen,Kelp,Klea,Alien,AlienKeys,AlienTiming,Owl,OwlIdle,OwlSwap,OwlMix,OwlDeform,AlienIk,AlienMix,/// The file a lesson with Pip starts from.
 Pip(usize),Speedy,Goblin,Goblingirl,Outfit,Windmill,WindmillLink,OwlClip,Vine,Coin,BuildKlea,BuildOwl,RaptorTail,RaptorContact,SpineboyCurve,AlienJump,GoblinBlink,SpinosaurusStagger }
impl Exercise {
 pub fn project(self)->Result<Project>{match self {
    Self::Arm=>arm(0),Self::ArmParent=>arm(1),Self::ArmBind=>arm(2),Self::ArmDone=>arm(3),Self::Ribbon=>ribbon(false),Self::RibbonDone=>ribbon(true),Self::RibbonDeform=>deform_practice(ribbon(true)?,"Ribbon art"),
    Self::Courier=>sample::courier(),
    Self::ArmIdle=>arm_idle(),Self::ArmAction=>arm_action(),
    Self::CourierLab=>courier_lab(),
    Self::Lumen=>embedded(include_bytes!("../../../assets/course/Lumen-MotionLab.ply")),
    Self::Kelp=>embedded(include_bytes!("../../../assets/course/Kelp-PathStudy.ply")),
    Self::Klea=>sample::klea(),
    Self::RaptorTail|Self::RaptorContact|Self::SpineboyCurve|Self::AlienJump|Self::GoblinBlink|Self::SpinosaurusStagger=>super::packed::project(self),
    Self::Pip(n)=>super::pip::start(n),
    Self::BuildKlea=>Ok(super::build::Kit::Humanoid.blank()),Self::BuildOwl=>Ok(super::build::Kit::Owl.blank()),
    Self::Alien|Self::AlienKeys|Self::AlienTiming|Self::Owl|Self::OwlIdle|Self::OwlSwap|Self::OwlMix|Self::OwlDeform|Self::AlienIk|Self::AlienMix|Self::Speedy|Self::Goblin|Self::Goblingirl|Self::Outfit|Self::Windmill|Self::WindmillLink|Self::OwlClip|Self::Vine|Self::Coin=>artist(self),
 }}
}
// Noncommercial artist examples are optional, embedded once as immutable
// compressed PNG project bytes; parse/decode only on explicit practice launch.
// Public builds can omit the feature and remove assets/course/private-art.
pub const PRIVATE_ART:bool=cfg!(feature="private-course-art");
impl Exercise{
 pub fn artist_name(self)->Option<&'static str>{match self{
  Self::Alien|Self::AlienKeys|Self::AlienTiming|Self::AlienIk|Self::AlienMix=>Some("Alien"),
  Self::Owl|Self::OwlIdle|Self::OwlSwap|Self::OwlMix|Self::OwlDeform|Self::OwlClip=>Some("Owl"),Self::Speedy=>Some("Speedy"),Self::Goblin|Self::Goblingirl=>Some("Goblins"),Self::Outfit=>Some("Mix-and-match"),Self::Windmill|Self::WindmillLink=>Some("Windmill"),Self::Vine=>Some("Vine"),Self::Coin=>Some("Coin"),Self::RaptorTail|Self::RaptorContact=>Some("Raptor"),Self::SpineboyCurve=>Some("Spineboy"),Self::AlienJump=>Some("Alien"),Self::GoblinBlink=>Some("Goblin Girl"),Self::SpinosaurusStagger=>Some("Spinosaurus"),_=>None
 }}
}
#[cfg(not(feature="private-course-art"))]
fn artist(_e:Exercise)->Result<Project>{Err("Private noncommercial course art is not included in this build.".into())}
#[cfg(feature="private-course-art")]
fn artist(e:Exercise)->Result<Project>{
 use ply::mixing::{MixMode,MixSource};
 let n=e.artist_name().ok_or("Not an artist exercise")?;
 let mut p=embedded(match e {
  Exercise::Speedy=>include_bytes!("../../../assets/course/private-art/Speedy.ply"),
  Exercise::Goblin=>include_bytes!("../../../assets/course/private-art/Goblin.ply"),
  Exercise::Goblingirl=>include_bytes!("../../../assets/course/private-art/Goblingirl.ply"),
  Exercise::Outfit=>include_bytes!("../../../assets/course/private-art/Mix-and-match.ply"),
  Exercise::Windmill|Exercise::WindmillLink=>include_bytes!("../../../assets/course/private-art/Windmill.ply"),
  Exercise::Vine=>include_bytes!("../../../assets/course/private-art/Vine.ply"),
  Exercise::Coin=>include_bytes!("../../../assets/course/private-art/Coin.ply"),
  _ if n=="Alien"=>include_bytes!("../../../assets/course/private-art/Alien.ply"),
  _=>include_bytes!("../../../assets/course/private-art/Owl.ply")
 })?;
 // Native editor's XY pad is mathematical (positive Y points up). Map
 // source pose names to visual screen directions; names are from the owl's
 // own orientation. Only the course mix control mapping changes.
 if n=="Owl"{for m in &mut p.scene.mixes{for l in &mut m.layers{if let MixSource::Directional{points,..}=&mut l.source{for point in points{
  match point.animation.as_str(){"anim-left"=>{point.x=1.;point.y=0.;},"anim-right"=>{point.x=-1.;point.y=0.;},"anim-up"=>{point.x=0.;point.y=1.;},"anim-down"=>{point.x=0.;point.y=-1.;},_=>{}}
 }}}}}
 // All variants start from the exact source art and rig. Deliberate lesson
 // edits are made in-memory in a fresh copy, never modifying source assets.
 match e{
  Exercise::AlienKeys|Exercise::AlienTiming=>{
   p.name="Alien · key practice · Esoteric Software (noncommercial)".into();
   p.scene.animations.clear();p.scene.mixes.clear();
   if e==Exercise::AlienTiming{
    let aid=p.add_animation("Arm timing practice",2.)?;
    let bone=p.scene.bones.iter().find(|b|b.name=="upper-back-arm").ok_or("Missing practice bone")?.clone();
    let a=p.scene.animation_mut(&aid).ok_or("Missing clip")?;
    for (t,v) in [(0.,bone.rest.rotation),(0.8,bone.rest.rotation+0.26),(2.,bone.rest.rotation)]{a.set_key(&bone.id,Property::Rotation,t,v)?;}
   }
  }
  Exercise::AlienIk=>{
   // New native teaching constraint on the original rigid artwork. The
   // original source near-collinear arm has a 0.11 px child offset. Normalize
   // it to the supported analytic chain and preserve the world bind geometry.
   p.name="Alien · live IK practice · Esoteric Software (noncommercial)".into();
   p.scene.animations.clear();p.scene.mixes.clear();
   let old=p.validate()?.bind_world;
   let lower=p.scene.bones.iter().position(|b|b.name=="lower-back-arm").ok_or("Missing forearm")?;
   let upper=p.scene.bones.iter().position(|b|b.name=="upper-back-arm").ok_or("Missing upper arm")?;
   p.scene.bones[lower].rest.x=p.scene.bones[upper].length;p.scene.bones[lower].rest.y=0.;
   let rig=p.validate()?;let new=&rig.bind_world;let root=p.scene.bones[0].id.clone();
   for a in &mut p.scene.attachments{
    let slot=p.scene.slots.iter().find(|s|s.id==a.slot).ok_or("Missing slot")?;
    let i=rig.by_id[&slot.bone];
    if i==lower{a.transform=Transform::from_affine(new[i].inverse()*old[i]*a.transform.affine())?;}
    if let Some(mesh)=&mut a.mesh{for v in &mut mesh.vertices{for w in &mut v.weights{
     let i=rig.by_id[&w.bone];if i==lower{let q=new[i].inverse().transform_point2(old[i].transform_point2(Vec2::new(w.x,w.y)));w.x=q.x;w.y=q.y;}
    }}}
   }
   let u=p.scene.bones[upper].id.clone();let l=p.scene.bones[lower].id.clone();
   let end=new[lower].transform_point2(Vec2::new(p.scene.bones[lower].length,0.));
   let target=p.add_bone("Hand target".into(),Some(root),end,end+Vec2::X*10.)?;
   p.scene.constraints.push(Ik{id:"practice-arm-ik".into(),name:"Hand target IK".into(),upper:u,lower:l,target,mix:1.,bend:-1});
   p.add_animation("Reach practice",2.)?;
  }
  Exercise::AlienMix=>{
   use ply::mixing::{MixLayer,MixPreset};
   p.name="Alien · live composition practice · Esoteric Software (noncommercial)".into();
   let run="anim-run".to_owned();let jump="anim-jump".to_owned();
   let mut enter=MixLayer::clip(jump);enter.start=1.;enter.end=Some(2.5);enter.fade_out=0.3;
   let gesture=p.add_animation("Arm gesture practice",2.)?;
   let bone=p.scene.bones.iter().find(|b|b.name=="upper-back-arm").ok_or("Missing arm")?.clone();
   for (t,v) in [(0.,bone.rest.rotation),(1.,bone.rest.rotation+0.26),(2.,bone.rest.rotation)]{p.scene.animation_mut(&gesture).unwrap().set_key(&bone.id,Property::Rotation,t,v)?;}
   p.scene.mixes=vec![
    MixPreset{id:"practice-transition".into(),name:"Transition practice".into(),duration:3.,looping:true,layers:vec![MixLayer::clip(run.clone()),enter]},
    MixPreset{id:"practice-layer".into(),name:"Layer practice".into(),duration:2.,looping:true,layers:vec![MixLayer::clip(run),MixLayer::clip(gesture)]}
   ];
  }
  Exercise::WindmillLink=>{
   // Derive the reviewed starter from the same sparse art payload; no
   // duplicated texture bytes or dense reference clip.
   p.name="Windmill · rotation-link exercise · Esoteric Software".into();
   p.scene.animations.truncate(1);let a=&mut p.scene.animations[0];
   a.id="practice-live-link".into();a.name="Blade rotation · live link".into();a.tracks.retain(|t|t.bone=="b91");
   p.scene.transform_constraints.push(ply::constraints::TransformConstraint{
    id:"link-rotation".into(),name:"Synchronize blades".into(),bone:"b92".into(),target:"b91".into(),
    translate_mix:0.,rotate_mix:0.,scale_mix:0.,offset:Transform::default()
   });
  }
  Exercise::OwlClip=>{
   // Small verified scene-only derivative. The 27 original textures remain
   // embedded exactly once in Owl.ply. No raster mask or baked clip.
   #[derive(serde::Deserialize)]
   struct Retarget{id:Id,bone:Id}
   #[derive(serde::Deserialize)]
   struct Recipe{name:String,new_bone:Bone,new_slot:Slot,new_slot_index:usize,retarget_slots:Vec<Retarget>,clear_weights_of_attachments:Vec<Id>,animations:Vec<Animation>,clipping:Vec<ply::clipping::ClipWindow>}
   let r:Recipe=serde_json::from_str(include_str!("../../../assets/course/private-art/Owl-clipping-delta.json")).map_err(|e|e.to_string())?;
   p.name=r.name;p.scene.bones.push(r.new_bone);p.scene.slots.insert(r.new_slot_index,r.new_slot);
   for target in r.retarget_slots{p.scene.slots.iter_mut().find(|s|s.id==target.id).ok_or("Missing aperture slot")?.bone=target.bone;}
   for a in &mut p.scene.attachments{if r.clear_weights_of_attachments.contains(&a.id){if let Some(m)=&mut a.mesh{for v in &mut m.vertices{v.weights.clear();}}}}
   p.scene.animations=r.animations;p.scene.clipping=r.clipping;p.scene.mixes.clear();
  }
  Exercise::OwlDeform=>{p=deform_practice(p,"body")?;},
   Exercise::OwlIdle=>{
   p.name="Owl · tail idle practice · Esoteric Software (noncommercial)".into();
   p.scene.animations.clear();p.scene.mixes.clear();
  }
  Exercise::OwlSwap=>{
   p.name="Owl · wink practice · Esoteric Software (noncommercial)".into();
   p.scene.mixes.clear();p.scene.animations.clear();
   let aid=p.add_animation("Wink practice",1.)?;
   let slot=p.scene.slots.iter().find(|s|s.name=="L_eye-closed").ok_or("Missing eye slot")?.id.clone();
   // Seed the explicit empty attachment at start. User creates the close and
   // reopen keys; no other slots are touched.
   p.scene.animation_mut(&aid).unwrap().set_attachment(&slot,0.,None)?;
  }
  Exercise::OwlMix=>{
   p.name="Owl · directional practice · Esoteric Software (noncommercial)".into();
   let mix=p.scene.mixes.iter_mut().find(|m|m.id=="mix-xy").ok_or("Missing direction mix")?;
   mix.name="Direction practice".into();mix.layers[1].mode=MixMode::Override;mix.layers[1].weight=1.;
  }
  _=>{}
 }
 let notice=match n{
  "Alien"=>include_str!("../../../assets/course/private-art/Alien-LICENSE.txt"),
  "Owl"=>include_str!("../../../assets/course/private-art/Owl-LICENSE.txt"),
  "Speedy"=>include_str!("../../../assets/course/private-art/Speedy-LICENSE.txt"),
  "Goblins"=>include_str!("../../../assets/course/private-art/Goblins-LICENSE.txt"),
  "Mix-and-match"=>include_str!("../../../assets/course/private-art/Mix-and-match-LICENSE.txt"),
  "Windmill"=>include_str!("../../../assets/course/private-art/Windmill-LICENSE.txt"),
  "Vine"=>include_str!("../../../assets/course/private-art/Vine-LICENSE.txt"),
  "Coin"=>include_str!("../../../assets/course/private-art/Coin-LICENSE.txt"),
  _=>return Err("Missing artist notice".into())
 };
 p.notices.insert(format!("{n}-LICENSE.txt"),notice.into());
 p.notices.insert("ATTRIBUTION.txt".into(),include_str!("../../../assets/course/private-art/ATTRIBUTION.txt").into());
 p.synchronize_version();p.validate()?;Ok(p)
}
// The mechanical action and starter derive from the same course rig; no
// repeated raster payload. This replaces previously rejected character art.
fn arm_idle()->Result<Project>{let mut p=arm(3)?;p.name="Mechanical arm · idle practice".into();p.scene.animations.clear();p.synchronize_version();p.validate()?;Ok(p)}
fn arm_action()->Result<Project>{let mut p=arm(3)?;p.name="Mechanical arm · reach action".into();let a=&mut p.scene.animations[0];a.name="Reach action".into();a.looping=false;a.events=vec![Event{time:1.,name:"contact".into(),value:"reach".into()},Event{time:1.7,name:"recover".into(),value:String::new()}];p.synchronize_version();p.validate()?;Ok(p)}
// Original Clockwork Courier sample art and clips; variants are derived lazily
// from the same supplied PNG rather than bundling a second full character.
fn courier_lab()->Result<Project>{
 use ply::mixing::{MixLayer,MixPreset,MixSource,DirectionPoint,SkinSet};
 let mut p=sample::courier()?;p.name="Clockwork Courier · composition lab".into();
 let slot_id=|p:&Project,name:&str|p.scene.slots.iter().find(|s|s.name==name).map(|s|s.id.clone()).ok_or_else(||format!("Missing {name}"));
 let helmet=slot_id(&p,"Helmet")?;let chestplate=slot_id(&p,"Torso")?;
 let base_texture=|p:&Project,slot:&str|p.scene.slot(slot).and_then(|s|s.attachment.as_ref()).and_then(|a|p.scene.attachment(a)).and_then(|a|p.textures.get(&a.texture)).ok_or_else(||"Missing texture".to_owned())?.decode();
 let mut blink=base_texture(&p,&helmet)?;
 // The original visor is 156 x 144; replace just the two iris discs with
 // round horizontal eyelid strokes, preserving the supplied outline.
 for cx in [57i32,99] {for y in 54..=74 {for x in (cx-10)..=(cx+10) {
  let dx=(x-cx) as f32;let dy=(y-64) as f32;
  if dx*dx+dy*dy<=9.3*9.3{let edge=(1.8-(dy.abs()-0.35).max(0.)).clamp(0.,1.)*(((6.8-dx.abs())+0.5).clamp(0.,1.));let dark=[48.,77.,87.];let light=[175.,217.,201.];blink.put_pixel(x as u32,y as u32,Rgba([(dark[0]+(light[0]-dark[0])*edge).round()as u8,(dark[1]+(light[1]-dark[1])*edge).round()as u8,(dark[2]+(light[2]-dark[2])*edge).round()as u8,255]));}
 }}}
 p.add_alternate(&helmet,"Helmet blink".into(),Texture::from_rgba(blink)?)?;
 let recolor=|mut img:RgbaImage,helmet:bool|{for px in img.pixels_mut(){let [r,g,b,a]=px.0;if a==0{continue}if helmet&&r>145&&r>g&&g>b&&r-b>25{px.0=[(r as f32*0.56)as u8,(g as f32*0.86)as u8,(b as f32*1.0).min(255.)as u8,a]}else if !helmet&&g.saturating_sub(r)>15&&b.saturating_sub(r)>12&&g>=b{px.0=[(r as f32*1.5+12.).min(255.)as u8,(g as f32*0.94).min(255.)as u8,(b as f32*0.58)as u8,a]}else if !helmet&&r>g&&g>b&&r-b>25{px.0=[(r as f32*0.82)as u8,(g as f32*0.95).min(255.)as u8,(b as f32*0.72)as u8,a]}}img};
 let ocean=Texture::from_rgba(recolor(base_texture(&p,&helmet)?,true))?;
 let moss=Texture::from_rgba(recolor(base_texture(&p,&chestplate)?,false))?;
 let ocean=p.add_alternate(&helmet,"Ocean helmet".into(),ocean)?;let moss=p.add_alternate(&chestplate,"Moss chestplate".into(),moss)?;
 let hskin=p.add_skin("Ocean helmet");p.scene.skins.iter_mut().find(|s|s.id==hskin).unwrap().slots.insert(helmet.clone(),ocean);
 let bskin=p.add_skin("Moss chestplate");p.scene.skins.iter_mut().find(|s|s.id==bskin).unwrap().slots.insert(chestplate,moss);
 let setid=p.id("skin-set");p.scene.skin_sets.push(SkinSet{id:setid,name:"Travel gear".into(),skins:vec![]});
 let idle=p.scene.animations.iter().find(|a|a.name=="Idle").unwrap().id.clone();
 let wave=p.scene.animations.iter().find(|a|a.name=="Wave").unwrap().id.clone();
 let walk=p.scene.animations.iter().find(|a|a.name=="Walk").unwrap().id.clone();
 let head=p.scene.bones.iter().find(|b|b.name=="Head").unwrap().id.clone();let rest=p.scene.bone(&head).unwrap().rest.rotation;
 // A real continuous base for frame swaps, without pre-existing attachment keys.
 let mut blink_clip=p.scene.animation(&idle).unwrap().clone();blink_clip.id=p.id("animation");blink_clip.name="Blink practice".into();p.scene.animations.push(blink_clip);
 let mut directional=Vec::new();for (name,x,y,delta) in [("Look left",-1.,0.,-0.28),("Look right",1.,0.,0.28),("Look centered",0.,1.,0.0)]{let id=p.add_animation(name,1.)?;for t in [0.,1.]{p.scene.animation_mut(&id).unwrap().set_key(&head,Property::Rotation,t,rest+delta)?;}directional.push(DirectionPoint{animation:id,x,y});}
 let mut fade=MixLayer::clip(wave.clone());fade.start=1.;fade.end=Some(3.4);
 let mut gesture=MixLayer::clip(wave);gesture.weight=1.;
 let mut look=MixLayer::clip(idle.clone());look.source=MixSource::Directional{points:directional,x:0.,y:0.};look.weight=0.85;look.mask=Some(vec![head]);
 for (name,duration,lower,upper) in [("Transition practice",3.4,walk.clone(),fade),("Layer practice",2.4,walk,gesture),("Direction practice",2.,idle,look)]{
  let id=p.id("mix");p.scene.mixes.push(MixPreset{id,name:name.into(),duration,looping:true,layers:vec![MixLayer::clip(lower),upper]});
 }
 p.synchronize_version();p.validate()?;Ok(p)
}
fn embedded(b:&[u8])->Result<Project>{let p:Project=serde_json::from_slice(b).map_err(|e|e.to_string())?;p.validate()?;for t in p.textures.values(){t.decode()?;}Ok(p)}
fn set_rgba(img:&mut RgbaImage,x:u32,y:u32,c:[u8;3],a:f32){img.put_pixel(x,y,Rgba([c[0],c[1],c[2],(a.clamp(0.,1.)*255.).round()as u8]))}
// The tutorial's mechanical plates are vector-like artwork, not pixel art.
// Sample them at 3x resolution and place at reciprocal scale; this improves
// enlarged previews without changing any world-space joint or default filter.
const PLATE_RES:u32=3;
fn capsule(len:u32,h:u32,body:[u8;3])->Result<Texture>{
 let w=len+h;let r=h as f32/2.;let res=PLATE_RES as f32;let mut im=RgbaImage::new(w*PLATE_RES,h*PLATE_RES);
 for y in 0..h*PLATE_RES{for x in 0..w*PLATE_RES{let p=Vec2::new(x as f32+0.5,y as f32+0.5)/res;let d=p.distance(Vec2::new(p.x.clamp(r,w as f32-r),r));let a=((r-d)*res+0.5).clamp(0.,1.);
  if a<=0.{continue}let joint=p.distance(Vec2::new(r,r)).min(p.distance(Vec2::new(w as f32-r,r)));
  let col=if d>r-3.0||joint<r*0.32{[35,47,49]}else if joint<r*0.45{[230,197,133]}else if p.y<r*0.45{[239,218,170]}else if p.y>r*1.48{[body[0]/2,body[1]/2,body[2]/2]}else{body};
  set_rgba(&mut im,x,y,col,a);
 }}Texture::from_rgba(im)
}
fn plate(p:&mut Project,name:&str,bone:&str,a:Vec2,b:Vec2,h:u32,color:[u8;3])->Result<(Id,Id)>{
 let d=b-a;let angle=d.y.atan2(d.x);let r=h as f32/2.;let world=Affine2::from_angle_translation(angle,a+Affine2::from_angle(angle).transform_vector2(Vec2::new(-r,-r)));
 let rig=p.validate()?;let pose=rig.evaluate(&p.scene,None,0.,false);
 let local=Transform::from_affine(pose.world[rig.by_id[bone]].inverse()*world*Affine2::from_scale(Vec2::splat(1./PLATE_RES as f32)))?;
 p.add_image(name.into(),bone,capsule(d.length().round()as u32,h,color)?,local,true)
}
fn make_bone(p:&mut Project,name:&str,parent:&str,a:Vec2,b:Vec2)->Result<Id>{p.add_bone(name.into(),Some(parent.into()),a,b)}
fn arm(stage:u8)->Result<Project>{
 let done=stage==3;
 let mut p=Project::empty(if done{"Mechanical arm · finished"}else{"Mechanical arm · practice"},Canvas{width:768,height:560});
 let root=p.scene.bones[0].id.clone();let a=Vec2::new(210.,330.);let b=Vec2::new(390.,240.);let c=Vec2::new(580.,290.);
 let base=make_bone(&mut p,"Base",&root,Vec2::new(210.,400.),a)?;
 let upper=if stage>=1{make_bone(&mut p,"Upper arm",&base,a,b)?}else{root.clone()};let lower=if stage>=2{make_bone(&mut p,"Forearm",&upper,b,c)?}else{root.clone()};
 plate(&mut p,"Base plate",&base,Vec2::new(145.,400.),Vec2::new(275.,400.),66,[75,111,115])?;
 plate(&mut p,"Base column",&base,Vec2::new(210.,400.),a,74,[96,139,137])?;
 plate(&mut p,"Upper arm plate",if done{&upper}else{&root},a,b,62,[184,122,65])?;
 plate(&mut p,"Forearm plate",if done{&lower}else{&root},b,c,52,[113,164,157])?;
 if done{let aid=p.add_animation("Reach",2.)?;for (id,mid) in [(&upper,0.25),(&lower,0.15)]{let rest=p.scene.bone(id).unwrap().rest.rotation;let q=p.scene.animation_mut(&aid).unwrap();for (t,d) in [(0.,0.),(1.,mid),(2.,0.)]{q.set_key(id,Property::Rotation,t,rest+d)?;}for k in &mut q.tracks.last_mut().unwrap().keys{k.interpolation=Interpolation::Bezier;k.curve=[0.4,0.,0.6,1.];}}}
 p.validate()?;Ok(p)
}
fn ribbon_texture()->Result<Texture>{
 let (w,h)=(420,120);let mut im=RgbaImage::new(w,h);
 for y in 0..h{for x in 0..w{let t=x as f32/w as f32;let center=60.+(t*6.283).sin()*8.;let half=52.-t*24.;
  let edge=half-(y as f32+0.5-center).abs();let a=(edge+0.5).clamp(0.,1.);
  if a<=0.{continue}
  let c=if edge<3.{[50,54,51]}else if edge<9.{[229,200,145]}else if (x+2*y)%53<7{[126,161,150]}else{[53,122,118]};
  set_rgba(&mut im,x,y,c,a);
 }}Texture::from_rgba(im)
}
fn ribbon(done:bool)->Result<Project>{
 let mut p=Project::empty(if done{"Ribbon · finished"}else{"Ribbon · practice"},Canvas{width:768,height:560});
 let root=p.scene.bones[0].id.clone();let a=Vec2::new(175.,280.);let b=Vec2::new(315.,280.);let c=Vec2::new(455.,280.);let z=Vec2::new(595.,280.);
 let first=make_bone(&mut p,"Ribbon base",&root,a,b)?;let second=make_bone(&mut p,"Ribbon middle",&first,b,c)?;let third=make_bone(&mut p,"Ribbon tip",&second,c,z)?;
 let rig=p.validate()?;let pose=rig.evaluate(&p.scene,None,0.,false);let world=Affine2::from_translation(Vec2::new(175.,220.));let local=Transform::from_affine(pose.world[rig.by_id[&first]].inverse()*world)?;
 let (slot,att)=p.add_image("Ribbon art".into(),&first,ribbon_texture()?,local,true)?;
 if done{
  let mut mesh=grid_mesh(420,120,9,3)?;
  for v in &mut mesh.vertices{let x=v.u*3.;let mut a=(x.floor()as usize).min(2);let mut b=(a+1).min(2);let frac=(x-a as f32).clamp(0.,1.);let ids=[first.clone(),second.clone(),third.clone()];if a==b{a=2;b=2;bind_vertex(v,world,&rig,&pose,&[(ids[a].clone(),1.)])?}else{bind_vertex(v,world,&rig,&pose,&[(ids[a].clone(),1.-frac),(ids[b].clone(),frac)])?}}
  p.scene.attachments.iter_mut().find(|a|a.id==att).unwrap().mesh=Some(mesh);
  let id=p.add_animation("Wind",2.)?;
  for (b,amp,delay) in [(&first,0.16,0.),(&second,0.27,0.5),(&third,0.30,0.9)]{
    let rest=p.scene.bone(b).unwrap().rest.rotation;let q=p.scene.animation_mut(&id).unwrap();
    for t in [0.,0.5,1.,1.5,2.]{let v=rest+amp*(std::f32::consts::PI*(t-delay)).sin();q.set_key(b,Property::Rotation,t,v)?;}
    for k in &mut q.tracks.last_mut().unwrap().keys{k.interpolation=Interpolation::Bezier;k.curve=[0.35,0.,0.65,1.];}
  }
 }
 let _=slot;p.validate()?;Ok(p)
}
fn deform_practice(mut p:Project,name:&str)->Result<Project>{
 let a=p.scene.attachments.iter().find(|a|a.name==name&&a.mesh.is_some()).ok_or("Missing practice mesh")?;
 let id=a.id.clone();let n=a.mesh.as_ref().unwrap().vertices.len();
 let aid=p.add_animation("Deform practice",2.)?;
 let anim=p.scene.animation_mut(&aid).unwrap();
 anim.set_deform(&id,0.,vec![[0.,0.];n])?;anim.set_deform(&id,2.,vec![[0.,0.];n])?;
 p.synchronize_version();p.validate()?;Ok(p)
}
#[cfg(test)]mod tests{
 use super::*;
 #[test]fn every_exercise_is_portable_and_valid(){for e in [Exercise::Arm,Exercise::ArmParent,Exercise::ArmBind,Exercise::ArmDone,Exercise::Ribbon,Exercise::RibbonDone,Exercise::Courier,Exercise::ArmIdle,Exercise::ArmAction,Exercise::CourierLab,Exercise::Lumen,Exercise::Kelp,Exercise::Klea]{let p=e.project().unwrap();p.validate().unwrap();assert!(!p.scene.slots.is_empty());for t in p.textures.values(){t.decode().unwrap();}let text=serde_json::to_vec(&p).unwrap();let copy:Project=serde_json::from_slice(&text).unwrap();assert_eq!(p,copy);}}
 #[cfg(feature="private-course-art")]
 #[test]fn private_artist_fixtures_are_valid_and_only_one_texture_payload_each(){
  let alien=Exercise::Alien.project().unwrap();let owl=Exercise::Owl.project().unwrap();
  assert_eq!(alien.scene.animations.iter().map(|a|a.name.as_str()).collect::<Vec<_>>(),vec!["run","jump","hit"]);
  assert_eq!(owl.scene.animations.len(),7);assert_eq!(owl.scene.mixes[0].layers.len(),3);
  for e in [Exercise::Alien,Exercise::AlienKeys,Exercise::AlienTiming,Exercise::Owl,Exercise::OwlIdle,Exercise::OwlSwap,Exercise::OwlMix]{
   let p=e.project().unwrap();p.validate().unwrap();assert_eq!(p.textures,if e.artist_name()==Some("Alien"){alien.textures.clone()}else{owl.textures.clone()});
   let encoded=serde_json::to_vec(&p).unwrap();let copy:Project=serde_json::from_slice(&encoded).unwrap();assert_eq!(p,copy);
  }
  for e in [Exercise::Speedy,Exercise::Goblin,Exercise::Goblingirl,Exercise::Outfit,Exercise::Windmill,Exercise::WindmillLink,Exercise::AlienIk,Exercise::AlienMix,Exercise::OwlClip,Exercise::Vine,Exercise::Coin]{let p=e.project().unwrap();p.validate().unwrap();for t in p.textures.values(){t.decode().unwrap();}}
  let p=Exercise::Speedy.project().unwrap();assert_eq!(p.scene.animations.iter().map(|a|a.tracks.iter().map(|t|t.keys.len()).sum::<usize>()).collect::<Vec<_>>(),vec![311,172,108]);
  let p=Exercise::WindmillLink.project().unwrap();assert_eq!(p.scene.animations[0].tracks.len(),1);assert_eq!(p.scene.animations[0].tracks[0].keys.len(),4);assert_eq!(p.scene.transform_constraints[0].rotate_mix,0.);
  let p=Exercise::Goblingirl.project().unwrap();assert_eq!(p.scene.animations[0].tracks.iter().map(|t|t.keys.len()).sum::<usize>(),162);
  let p=Exercise::AlienIk.project().unwrap();let rig=p.validate().unwrap();let pose=rig.evaluate(&p.scene,None,0.,false);assert_eq!(pose.skipped_ik,0);let c=&p.scene.constraints[0];let end=pose.world[rig.by_id[&c.lower]].transform_point2(Vec2::new(p.scene.bone(&c.lower).unwrap().length,0.));assert!(end.distance(pose.world[rig.by_id[&c.target]].translation)<0.1);
  let p=Exercise::OwlClip.project().unwrap();assert_eq!(p.textures,owl.textures);assert_eq!(p.scene.clipping.len(),2);assert_eq!(p.scene.clipping[1].end_slot,"slot:901");assert_eq!(p.scene.animations[0].tracks[0].keys.len(),3);
  let p=Exercise::Vine.project().unwrap();assert_eq!(p.scene.path_constraints[0].points.len(),16);assert_eq!(p.scene.path_constraints[0].followers.len(),13);assert_eq!(p.scene.animations[0].tracks.iter().map(|t|t.keys.len()).sum::<usize>(),20);
  let p=Exercise::Coin.project().unwrap();assert_eq!(p.textures.len(),1);assert_eq!(p.scene.path_constraints[0].followers.len(),5);assert!(p.scene.path_constraints[0].closed);assert_eq!(p.scene.animations[0].tracks[0].keys.len(),2);
  assert!(Exercise::AlienKeys.project().unwrap().scene.animations.is_empty());
  assert!(Exercise::OwlIdle.project().unwrap().scene.animations.is_empty());
 }
 #[cfg(feature="private-course-art")]
 #[test]fn artist_rasters_and_portable_notices(){
  let output=std::env::var_os("PLY_QA_FRAMES").map(std::path::PathBuf::from);
  if let Some(d)=&output{std::fs::create_dir_all(d).unwrap();}
  let capture=|p:&Project,skin:Option<&str>,clip:Option<&str>,time:f32,label:&str|{
   let rig=p.validate().unwrap();let pose=rig.evaluate(&p.scene,clip.and_then(|id|p.scene.animation(id)),time,false);
   let cache=ply::document::RasterCache::new(p).unwrap();let img=ply::document::render(p,&rig,&pose,skin,&cache).unwrap();
   let count=img.pixels().filter(|p|p.0[3]>0).count();assert!(count>120,"{label}");assert_eq!(pose.skipped_ik,0,"{label}");assert_eq!(pose.skipped_constraints,0,"{label}");
   if let Some(d)=&output{image::imageops::thumbnail(&img,480,480).save(d.join(format!("{label}.png"))).unwrap();}
   img
  };
  for (e,clip,t,label) in [
   (Exercise::Klea,"animation:73",0.23,"01-klea"),(Exercise::Goblin,"anim-walk",0.33,"02-goblin"),(Exercise::Goblingirl,"anim-walk",0.67,"03-goblingirl"),
   (Exercise::Speedy,"anim-run-rough",0.27,"04-speedy-rough"),(Exercise::Speedy,"anim-run-linear",0.36,"05-speedy-linear"),(Exercise::Speedy,"anim-run",0.5,"06-speedy-polished"),
   (Exercise::Coin,"orbit",0.75,"07-coin"),(Exercise::Vine,"sway",1.,"08-vine-a"),(Exercise::Vine,"sway",2.,"09-vine-b"),
   (Exercise::Alien,"anim-run",0.1,"10-alien"),(Exercise::Owl,"anim-left",0.,"11-owl-left"),(Exercise::Windmill,"practice-blades",2.5,"12-windmill")
  ]{
    let p=e.project().unwrap();assert!(!p.notices.is_empty());let data=serde_json::to_vec(&p).unwrap();let q:Project=serde_json::from_slice(&data).unwrap();assert_eq!(q.notices,p.notices);capture(&p,None,Some(clip),t,label);
  }
  let p=Exercise::Outfit.project().unwrap();
  for (i,skin) in ["set-Cobalt traveler","set-Amber traveler","set-Spring dress","set-Blue cape","full-skins/girl-spring-dress"].iter().enumerate(){capture(&p,Some(skin),None,0.,&format!("13-outfit-{i}"));}
  let mut p=Exercise::OwlClip.project().unwrap();let a=capture(&p,None,Some("animation:904"),1.,"14-owl-clip-before");p.scene.clipping[1].end_slot="s15".into();let b=capture(&p,None,Some("animation:904"),1.,"15-owl-clip-after");assert_ne!(a,b);
  let mut p=Exercise::WindmillLink.project().unwrap();let a=capture(&p,None,Some("practice-live-link"),1.767,"16-windmill-link-before");p.scene.transform_constraints[0].rotate_mix=1.;let b=capture(&p,None,Some("practice-live-link"),1.767,"17-windmill-link-after");assert_ne!(a,b);
  let mut p=Exercise::AlienIk.project().unwrap();let rig=p.validate().unwrap();let before=rig.evaluate(&p.scene,None,0.,false);let c=p.scene.constraints[0].clone();let target=p.scene.bone(&c.target).unwrap().clone();let id=p.scene.animations[0].id.clone();
  p.scene.animations[0].set_key(&target.id,Property::X,1.,target.rest.x-10.).unwrap();let after=rig.evaluate(&p.scene,Some(&p.scene.animations[0]),1.,false);let lower=rig.by_id[&c.lower];let end=after.world[lower].transform_point2(Vec2::new(p.scene.bone(&c.lower).unwrap().length,0.));assert!(end.distance(after.world[rig.by_id[&c.target]].translation)<0.15);assert!(before.world[lower].translation.distance(after.world[lower].translation)>1.);
  capture(&p,None,Some(&id),1.,"18-alien-ik");
 }
 #[test]fn high_resolution_plate_preserves_world_joint_centers(){
  for stage in [0,3]{
   let p=arm(stage).unwrap();let rig=p.validate().unwrap();let pose=rig.evaluate(&p.scene,None,0.,false);
   let a=p.scene.attachments.iter().find(|a|a.name=="Upper arm plate").unwrap();
   let slot=p.scene.slot(&a.slot).unwrap();let world=pose.world[rig.by_id[&slot.bone]]*a.transform.affine();
   let r=a.height as f32/2.;
   assert_eq!(a.height,62*PLATE_RES);
   assert!(world.transform_point2(Vec2::new(r,r)).distance(Vec2::new(210.,330.))<0.01);
   assert!(world.transform_point2(Vec2::new(a.width as f32-r,r)).distance(Vec2::new(390.,240.))<0.6);
   let tex=p.textures[&a.texture].decode().unwrap();assert_eq!(tex.dimensions(),(a.width,a.height));
  }
 }
 #[test]fn advanced_course_fixtures_are_real_and_unbaked(){
  let p=Exercise::Lumen.project().unwrap();assert_eq!(p.scene.path_constraints[0].followers.len(),12);assert_eq!(p.scene.transform_constraints.len(),1);assert_eq!(p.scene.clipping.len(),1);assert_eq!(p.scene.animations[0].tracks.len(),3);
  let k=Exercise::Kelp.project().unwrap();assert_eq!(k.scene.path_constraints.len(),3);assert_eq!(k.scene.attachments.iter().filter(|a|a.mesh.is_some()).count(),3);
  let c=Exercise::CourierLab.project().unwrap();assert_eq!(c.scene.mixes.len(),3);assert_eq!(c.scene.skin_sets.len(),1);assert!(c.scene.attachments.iter().any(|a|a.name=="Helmet blink"));
  let a=Exercise::ArmAction.project().unwrap();assert_eq!(a.scene.animations[0].name,"Reach action");assert!(!a.scene.animations[0].looping);assert!(a.scene.animations[0].events.iter().any(|e|e.name=="contact"&&e.time==1.));
  let i=Exercise::ArmIdle.project().unwrap();assert!(i.scene.animations.is_empty());assert_eq!(i.textures,a.textures);
  let k=Exercise::Klea.project().unwrap();assert_eq!(k.name,"Klea · Skadii CC BY 4.0");assert!(k.scene.animations.iter().any(|a|a.name=="walk"&&a.looping&&(a.duration-0.8).abs()<0.001));
 }
 #[test]fn starter_and_finished_are_distinct(){let a=arm(0).unwrap();let b=arm(3).unwrap();assert!(a.scene.animations.is_empty());assert!(b.scene.bones.len()>a.scene.bones.len());let a=ribbon(false).unwrap();let b=ribbon(true).unwrap();assert!(a.scene.attachments.iter().all(|a|a.mesh.is_none()));assert!(b.scene.attachments.iter().any(|a|a.mesh.is_some()));assert!(b.scene.animations.iter().any(|a|a.name=="Wind"));}
}
