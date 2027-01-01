//! Versioned portable projects, bounded image I/O, explicit Smock links and runtime export.
use crate::model::*;
use base64::Engine;
use glam::{Affine2,Vec2};
use image::{ImageFormat,ImageReader,RgbaImage,DynamicImage};
use serde::{Deserialize,Serialize,Serializer,Deserializer};
use std::{collections::{BTreeMap,HashSet},fs::{self,File,OpenOptions},io::{Cursor,Read,Write},path::{Path,PathBuf},sync::{Arc,atomic::{AtomicU64,Ordering}},time::{SystemTime,UNIX_EPOCH}};

const PROJECT_SCHEMA:&str="ply.project";
const LINK_SCHEMA:&str="ply.smock.assets";
const MAX_PROJECT_BYTES:u64=384*1024*1024;
const MAX_IMAGE_BYTES:u64=64*1024*1024;
const MAX_IMAGE_PIXELS:u64=32*1024*1024;
const MAX_TEXTURE_BYTES:usize=256*1024*1024;
static SERIAL:AtomicU64=AtomicU64::new(1);
fn nonce()->String{format!("{}-{}-{}",std::process::id(),SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos(),SERIAL.fetch_add(1,Ordering::Relaxed))}
fn err(e:impl std::fmt::Display)->String{e.to_string()}
fn read_limited(path:&Path,max:u64)->Result<Vec<u8>>{
    let meta=fs::metadata(path).map_err(err)?;if !meta.is_file()||meta.len()>max{return Err(format!("File is not a regular file or exceeds the size limit: {}",path.display()))}
    let mut b=Vec::with_capacity(meta.len() as usize);File::open(path).map_err(err)?.take(max+1).read_to_end(&mut b).map_err(err)?;
    if b.len() as u64>max{return Err("File exceeds the size limit.".into())}Ok(b)
}
fn dimensions_ok(w:u32,h:u32)->bool{w>0&&h>0&&w<=MAX_DIM&&h<=MAX_DIM&&(w as u64)*(h as u64)<=MAX_IMAGE_PIXELS}
pub(crate) fn encode_png(img:RgbaImage)->Result<Vec<u8>>{let mut out=Cursor::new(Vec::new());DynamicImage::ImageRgba8(img).write_to(&mut out,ImageFormat::Png).map_err(err)?;Ok(out.into_inner())}

#[derive(Clone,Debug,PartialEq,Serialize,Deserialize)]
pub struct Texture {
    pub width:u32,pub height:u32,
    #[serde(serialize_with="encode_data",deserialize_with="decode_data")]pub png:Arc<Vec<u8>>,
}
fn encode_data<S:Serializer>(b:&Arc<Vec<u8>>,s:S)->std::result::Result<S::Ok,S::Error>{
    s.serialize_str(&base64::engine::general_purpose::STANDARD.encode(b.as_slice()))
}
fn decode_data<'de,D:Deserializer<'de>>(d:D)->std::result::Result<Arc<Vec<u8>>,D::Error>{
    let s=String::deserialize(d)?;if s.len()>((MAX_IMAGE_BYTES as usize)*4/3+8){return Err(serde::de::Error::custom("Embedded texture too large"))}
    base64::engine::general_purpose::STANDARD.decode(s).map(Arc::new).map_err(serde::de::Error::custom)
}
impl Texture {
    pub fn from_rgba(img:RgbaImage)->Result<Self>{
        let (w,h)=img.dimensions();if !dimensions_ok(w,h){return Err("Image dimensions out of bounds.".into())}
        let b=encode_png(img)?;if b.len() as u64>MAX_IMAGE_BYTES{return Err("Encoded image exceeds the limit.".into())}
        Ok(Self{width:w,height:h,png:Arc::new(b)})
    }
    pub fn from_png(bytes:Vec<u8>)->Result<Self>{
        if bytes.len() as u64>MAX_IMAGE_BYTES{return Err("Image too large.".into())}
        let (w,h)=png_dims(&bytes)?;
        let tex=Self{width:w,height:h,png:Arc::new(bytes)};tex.decode()?;Ok(tex)
    }
    pub fn from_file(path:&Path)->Result<Self>{
        let bytes=read_limited(path,MAX_IMAGE_BYTES)?;
        let format=image::guess_format(&bytes).map_err(err)?;
        if format==ImageFormat::Png{return Self::from_png(bytes)}
        if format!=ImageFormat::Jpeg{return Err("Use PNG or JPEG images.".into())}
        let (w,h)=ImageReader::with_format(Cursor::new(&bytes),format).into_dimensions().map_err(err)?;
        if !dimensions_ok(w,h){return Err("Image dimensions out of bounds.".into())}
        let img=ImageReader::with_format(Cursor::new(&bytes),format).decode().map_err(err)?.into_rgba8();
        Self::from_rgba(img)
    }
    pub fn decode(&self)->Result<RgbaImage>{
        let (w,h)=png_dims(self.png.as_slice())?;if w!=self.width||h!=self.height{return Err("Texture metadata differs from its PNG.".into())}
        ImageReader::with_format(Cursor::new(self.png.as_slice()),ImageFormat::Png).decode().map_err(err).map(|d|d.into_rgba8())
    }
}
fn png_dims(b:&[u8])->Result<(u32,u32)>{
    if b.len()<33||b[..8]!=[137,80,78,71,13,10,26,10]||&b[12..16]!=b"IHDR"{return Err("Invalid PNG header.".into())}
    let w=u32::from_be_bytes(b[16..20].try_into().unwrap());let h=u32::from_be_bytes(b[20..24].try_into().unwrap());
    if !dimensions_ok(w,h){return Err("Image dimensions out of bounds.".into())}Ok((w,h))
}

#[derive(Clone,Debug,PartialEq,Serialize,Deserialize)]
pub struct SmockLink {
    pub id:Id,pub manifest:PathBuf,pub source_project:Option<PathBuf>,
    pub assets:Vec<LinkedAsset>,
}
#[derive(Clone,Debug,PartialEq,Serialize,Deserialize)]
pub struct LinkedAsset {
    pub asset_id:Id,pub attachment:Id,pub width:u32,pub height:u32,pub source_x:i32,pub source_y:i32,
    /// The joint and the part it hangs on, as Smock sent them, and the bone that was made from it here.
    #[serde(default,skip_serializing_if="Option::is_none")]pub joint:Option<[f32;2]>,
    #[serde(default,skip_serializing_if="Option::is_none")]pub parent:Option<Id>,
    #[serde(default,skip_serializing_if="Option::is_none")]pub bone:Option<Id>,
}
#[derive(Clone,Debug,Deserialize)]
pub struct Manifest {pub schema:String,pub version:u32,pub canvas:Canvas,pub source_project:Option<PathBuf>,pub assets:Vec<ManifestAsset>}
#[derive(Clone,Debug,Deserialize)]
pub struct ManifestAsset {pub id:Id,pub name:String,pub image:String,pub x:i32,pub y:i32,pub width:u32,pub height:u32,pub visible:bool,#[serde(default)]pub joint:Option<[f32;2]>,#[serde(default)]pub parent:Option<Id>}
impl ManifestAsset{fn joint(&self)->Option<[f32;2]>{self.joint.filter(|j|j.iter().all(|v|v.is_finite()&&v.abs()<=1e6))}}
impl RefreshReport{/// Did anything come in at all?
    pub fn quiet(&self)->bool{self.updated+self.added+self.joints==0&&self.missing.is_empty()}}
#[derive(Clone,Debug,Default)]
pub struct RefreshReport {pub updated:usize,pub added:usize,pub joints:usize,pub remeshed:usize,pub missing:Vec<String>,pub resized:Vec<String>,pub moved:Vec<String>,pub skipped:Vec<String>}

#[derive(Clone,Debug,PartialEq,Serialize,Deserialize)]
pub struct Project {
    pub schema:String,pub version:u32,pub name:String,pub scene:Runtime,
    #[serde(default)]pub textures:BTreeMap<String,Texture>,
    #[serde(default)]pub links:Vec<SmockLink>,
    // Small plain-text notices travel with portable copies and all exports.
    // Older projects omit this optional field; no schema migration required.
    #[serde(default,skip_serializing_if="BTreeMap::is_empty")]pub notices:BTreeMap<String,String>,
    /// The Godot game this figure is sent to, and the folder it has there.
    #[serde(default,skip_serializing_if="Option::is_none")]pub godot:Option<crate::godot::Home>,
    #[serde(default="first_id")]next_id:u64,
}
fn first_id()->u64{1}
impl Project {
    pub fn empty(name:&str,canvas:Canvas)->Self{
        let mut p=Self{schema:PROJECT_SCHEMA.into(),version:VERSION,name:name.into(),scene:Runtime::empty(canvas),textures:BTreeMap::new(),links:vec![],notices:BTreeMap::new(),godot:None,next_id:1};
        let root=p.id("bone");p.scene.bones.push(Bone{id:root,name:"Root".into(),parent:None,rest:Transform::default(),length:0.});p
    }
    pub fn id(&mut self,prefix:&str)->Id{
        loop{
            let id=format!("{prefix}:{}",self.next_id);self.next_id=self.next_id.wrapping_add(1).max(1);
            let used=self.scene.bones.iter().any(|x|x.id==id)||self.scene.slots.iter().any(|x|x.id==id)||self.scene.attachments.iter().any(|x|x.id==id)||self.scene.animations.iter().any(|x|x.id==id)||self.scene.skins.iter().any(|x|x.id==id)||self.scene.constraints.iter().any(|x|x.id==id)||self.scene.live_ik.iter().any(|x|x.id==id)||self.scene.transform_constraints.iter().any(|x|x.id==id)||self.scene.path_constraints.iter().any(|x|x.id==id)||self.scene.clipping.iter().any(|x|x.id==id)||self.scene.mixes.iter().any(|x|x.id==id)||self.scene.skin_sets.iter().any(|x|x.id==id)||self.scene.imported_rig.as_ref().is_some_and(|r|r.ik.iter().any(|x|x.id==id))||self.links.iter().any(|x|x.id==id)||self.textures.contains_key(&format!("textures/{id}.png"));
            if !used{return id}
        }
    }
    pub fn synchronize_version(&mut self){self.scene.synchronize_version();self.version=self.scene.version;}
    pub fn validate(&self)->Result<RigMap>{
        let mut notice_names=HashSet::new();
        if self.notices.len()>24||self.notices.iter().any(|(n,t)|{
          let lower=n.to_ascii_lowercase();let base=lower.split('.').next().unwrap_or("");
          let reserved=matches!(base,"con"|"prn"|"aux"|"nul")||(base.len()==4&&(base.starts_with("com")||base.starts_with("lpt"))&&matches!(base.as_bytes()[3],b'1'..=b'9'));
          n.is_empty()||n.len()>96||n.starts_with('.')||!(lower.ends_with(".txt")||lower.ends_with(".md"))||!n.bytes().all(|b|b.is_ascii_alphanumeric()||matches!(b,b'.'|b'_'|b'-'))||reserved||!notice_names.insert(lower)||t.len()>64*1024||t.contains('\0')
        }){return Err("Invalid artwork notice.".into())}

        if self.schema!=PROJECT_SCHEMA||!matches!(self.version,VERSION|ADVANCED_VERSION|COMPOSITION_VERSION|IMPORTED_VERSION)||self.scene.version!=self.version{return Err("Unsupported Ply project version.".into())}
        let rig=self.scene.validate()?;if self.textures.len()>MAX_ASSETS{return Err("Too many textures.".into())}
        let mut total=0usize;
        for (path,t) in &self.textures{
            if !relative_png(path)||png_dims(t.png.as_slice())? != (t.width,t.height){return Err(format!("Invalid embedded texture: {path}"))}
            total=total.checked_add(t.png.len()).ok_or("Texture limit")?;if total>MAX_TEXTURE_BYTES{return Err("Total embedded textures exceed 256 MiB.".into())}
        }
        for a in &self.scene.attachments{if !self.textures.contains_key(&a.texture){return Err(format!("Missing texture: {}",a.texture))}}
        let mut link_ids=HashSet::new();let mut linked_attachments=HashSet::new();for l in &self.links{
            if !link_ids.insert(&l.id)||l.assets.len()>MAX_ASSETS||!whole_path(&l.manifest){return Err("Invalid Smock link.".into())}
            let mut ids=HashSet::new();
            for a in &l.assets{if !ids.insert(&a.asset_id)||!linked_attachments.insert(&a.attachment)||self.scene.attachment(&a.attachment).is_none(){return Err("Invalid Smock link asset.".into())}}
        }
        Ok(rig)
    }
    pub fn add_bone(&mut self,name:String,parent:Option<Id>,world_start:Vec2,world_end:Vec2)->Result<Id>{
        if self.scene.bones.len()>=MAX_BONES{return Err("Bone limit reached.".into())}
        let rig=self.scene.validate()?;let pose=rig.evaluate(&self.scene,None,0.,false);
        let m=if let Some(parent)=&parent{let i=*rig.by_id.get(parent).ok_or("Unknown parent")?;pose.world[i].inverse()}else{Affine2::IDENTITY};
        let a=m.transform_point2(world_start);let b=m.transform_point2(world_end);let delta=b-a;let len=delta.length();
        if !len.is_finite()||len<0.5{return Err("Draw a longer bone.".into())}
        let id=self.id("bone");self.scene.bones.push(Bone{id:id.clone(),name,parent,rest:Transform::at(a.x,a.y,delta.y.atan2(delta.x)),length:len});Ok(id)
    }
    pub fn reparent(&mut self,bone:&str,parent:Option<Id>)->Result<()>{
        let rig=self.scene.validate()?;let i=*rig.by_id.get(bone).ok_or("Unknown bone")?;
        if self.scene.bones[i].parent==parent{return Ok(())}
        let pi=parent.as_ref().map(|p|rig.by_id.get(p).copied().ok_or("Unknown parent")).transpose()?;
        if pi.is_some_and(|p|p==i||rig.is_descendant(p,i)){return Err("A bone cannot be its own ancestor.".into())}
        if self.scene.imported_rig.as_ref().is_some_and(|r|r.inherit.contains_key(bone)||r.ik.iter().any(|c|c.upper==bone||c.lower==bone))||self.scene.constraints.iter().any(|c|c.upper==bone||c.lower==bone)||self.scene.live_ik.iter().any(|c|c.upper==bone||c.lower.as_deref()==Some(bone)){return Err("Remove the IK constraint before changing its chain.".into())}
        if self.scene.animations.iter().any(|a|a.tracks.iter().any(|t|t.bone==bone&&!t.keys.is_empty())){return Err("Reparent in Setup before animating this bone. Existing animation keys would change meaning.".into())}
        let pose=rig.evaluate(&self.scene,None,0.,false);let m=pi.map(|p|pose.world[p]).unwrap_or(Affine2::IDENTITY);
        let rest=Transform::from_affine(m.inverse()*pose.world[i])?;
        let mut bones=self.scene.bones.clone();bones[i].parent=parent;bones[i].rest=rest;
        // Stable topological reorder, preserving IDs and children.
        let mut ordered=Vec::with_capacity(bones.len());let mut done=HashSet::new();
        while !bones.is_empty(){let Some(k)=bones.iter().position(|b|b.parent.as_ref().is_none_or(|p|done.contains(p)))else{return Err("Bone cycle.".into())};let b=bones.remove(k);done.insert(b.id.clone());ordered.push(b)}
        let old=std::mem::replace(&mut self.scene.bones,ordered);if let Err(e)=self.scene.validate(){self.scene.bones=old;return Err(e)}Ok(())
    }
    pub fn delete_bone(&mut self,id:&str)->Result<()>{
        if self.scene.bones.iter().any(|b|b.parent.as_deref()==Some(id))||self.scene.slots.iter().any(|s|s.bone==id)||self.scene.imported_rig.as_ref().is_some_and(|r|r.ik.iter().any(|c|c.upper==id||c.lower==id||c.target==id))||self.scene.constraints.iter().any(|c|c.upper==id||c.lower==id||c.target==id)||self.scene.live_ik.iter().any(|c|c.upper==id||c.lower.as_deref()==Some(id)||c.target==id)||self.scene.transform_constraints.iter().any(|c|c.bone==id||c.target==id)||self.scene.path_constraints.iter().any(|c|c.driver.as_deref()==Some(id)||c.points.iter().any(|p|p.bone==id||p.weights.iter().any(|w|w.bone==id))||c.followers.iter().any(|f|f.bone==id))||self.scene.clipping.iter().any(|c|c.bone==id)||self.scene.attachments.iter().any(|a|a.mesh.as_ref().is_some_and(|m|m.vertices.iter().any(|v|v.weights.iter().any(|w|w.bone==id)))){return Err("Bone still has children, slots, mesh weights or constraint references.".into())}
        if self.scene.mixes.iter().any(|m|m.layers.iter().any(|l|l.mask.as_ref().is_some_and(|ids|ids.iter().any(|s|s==id)))){return Err("Remove bone from mix masks before deleting.".into())}
        if self.scene.bones.len()<=1{return Err("Keep at least one root bone.".into())}
        self.scene.bones.retain(|b|b.id!=id);self.scene.sway.retain(|s|s.bone!=id);if let Some(r)=&mut self.scene.imported_rig{r.inherit.remove(id);}for a in &mut self.scene.animations{a.tracks.retain(|t|t.bone!=id)}Ok(())
    }
    pub fn add_image(&mut self,name:String,bone:&str,texture:Texture,transform:Transform,visible:bool)->Result<(Id,Id)>{
        if self.scene.bone(bone).is_none()||self.scene.slots.len()>=MAX_ASSETS||self.scene.attachments.len()>=MAX_ASSETS{return Err("Invalid bone or attachment limit.".into())}
        let (w,h)=(texture.width,texture.height);let sid=self.id("slot");let aid=self.id("attachment");let path=format!("textures/{}.png",aid.replace(':',"-"));
        self.textures.insert(path.clone(),texture);self.scene.attachments.push(Attachment{id:aid.clone(),name:name.clone(),slot:sid.clone(),texture:path,width:w,height:h,transform,mesh:None});
        self.scene.slots.push(Slot{id:sid.clone(),name,bone:bone.into(),attachment:Some(aid.clone()),visible,color:[1.;4]});for a in &mut self.scene.animations{for key in &mut a.draw_order_keys{key.value.push(sid.clone())}}Ok((sid,aid))
    }
    pub fn rebind_slot(&mut self,slot:&str,bone:&str)->Result<()>{
        let rig=self.scene.validate()?;let pose=rig.evaluate(&self.scene,None,0.,false);let i=self.scene.slots.iter().position(|s|s.id==slot).ok_or("Unknown slot")?;
        let old=self.scene.slots[i].bone.clone();if old==bone{return Ok(())}
        let new=*rig.by_id.get(bone).ok_or("Unknown bone")?;let prev=*rig.by_id.get(&old).ok_or("Unknown old bone")?;
        let mut updates=vec![];for (i,a) in self.scene.attachments.iter().enumerate().filter(|(_,a)|a.slot==slot){
            updates.push((i,Transform::from_affine(pose.world[new].inverse()*pose.world[prev]*a.transform.affine())?));
        }
        for (i,t) in updates{self.scene.attachments[i].transform=t}
        self.scene.slots[i].bone=bone.into();Ok(())
    }
    pub fn delete_slot(&mut self,id:&str)->Result<()>{
        if self.scene.clipping.iter().any(|c|c.start_slot==id||c.end_slot==id){return Err("Remove clipping window references before deleting this slot.".into())}
        let removed:HashSet<_>=self.scene.attachments.iter().filter(|a|a.slot==id).map(|a|a.id.clone()).collect();
        self.scene.slots.retain(|s|s.id!=id);self.scene.attachments.retain(|a|!removed.contains(&a.id));
        for s in &mut self.scene.skins{s.slots.remove(id);}
        for a in &mut self.scene.animations{a.visibility_tracks.retain(|t|t.slot!=id);a.color_tracks.retain(|t|t.slot!=id);a.attachment_tracks.retain(|t|t.slot!=id);a.deform_tracks.retain(|t|!removed.contains(&t.attachment));for k in &mut a.draw_order_keys{k.value.retain(|s|s!=id);}}
        self.synchronize_version();
        for l in &mut self.links{l.assets.retain(|a|!removed.contains(&a.attachment))}
        self.prune_textures();Ok(())
    }
    pub fn prune_textures(&mut self){let used:HashSet<_>=self.scene.attachments.iter().map(|a|a.texture.as_str()).collect();self.textures.retain(|k,_|used.contains(k.as_str()));}
    pub fn add_animation(&mut self,name:&str,duration:f32)->Result<Id>{
        if !duration.is_finite()||!(0.01..=3600.).contains(&duration){return Err("Invalid duration.".into())}
        let id=self.id("animation");self.scene.animations.push(Animation::new(id.clone(),name.into(),duration));Ok(id)
    }
    /// A name no other animation has: the game asks for animations by name.
    pub fn free_animation_name(&self,name:&str,except:Option<&str>)->String{
        let taken=|n:&str|self.scene.animations.iter().any(|a|a.name==n&&Some(a.id.as_str())!=except);
        if !taken(name){return name.into()}
        let base=name.trim_end_matches(|c:char|c.is_ascii_digit()).trim_end();let base=if base.is_empty(){name}else{base};
        (2..).map(|i|format!("{base} {i}")).find(|n|!taken(n)).unwrap()
    }
    pub fn rename_animation(&mut self,id:&str,name:&str)->Result<()>{
        let name=name.trim();if name.is_empty()||name.len()>256{return Err("An animation needs a name.".into())}
        if self.scene.animations.iter().any(|a|a.name==name&&a.id!=id){return Err("Another animation already has this name.".into())}
        self.scene.animation_mut(id).ok_or("Missing animation")?.name=name.into();Ok(())
    }
    /// The same animation once more, right behind the first one.
    pub fn duplicate_animation(&mut self,id:&str)->Result<Id>{
        let i=self.scene.animations.iter().position(|a|a.id==id).ok_or("Missing animation")?;
        let mut a=self.scene.animations[i].clone();a.name=self.free_animation_name(&a.name,None);a.id=self.id("animation");
        let id=a.id.clone();self.scene.animations.insert(i+1,a);Ok(id)
    }
    pub fn add_skin(&mut self,name:&str)->Id{let id=self.id("skin");self.scene.skins.push(Skin{id:id.clone(),name:name.into(),slots:BTreeMap::new()});if self.scene.default_skin.is_none(){self.scene.default_skin=Some(id.clone())}id}
    pub fn add_alternate(&mut self,slot:&str,name:String,texture:Texture)->Result<Id>{
        let s=self.scene.slot(slot).ok_or("Unknown slot")?;let old=s.attachment.as_ref().and_then(|a|self.scene.attachment(a)).map(|a|a.transform).unwrap_or_default();
        let id=self.id("attachment");let path=format!("textures/{}.png",id.replace(':',"-"));let (width,height)=(texture.width,texture.height);
        self.textures.insert(path.clone(),texture);self.scene.attachments.push(Attachment{id:id.clone(),name,slot:slot.into(),texture:path,width,height,transform:old,mesh:None});Ok(id)
    }
    pub fn add_ik(&mut self,upper:&str,lower:&str,target:&str)->Result<Id>{
        let rig=self.scene.validate()?;let id=self.id("ik");
        let c=Ik{id:id.clone(),name:"IK".into(),upper:upper.into(),lower:lower.into(),target:target.into(),mix:1.,bend:1};
        let Some((u,l,_))=rig.ik_indices(&c)else{return Err("IK needs a direct two-bone chain and an independent target.".into())};
        let up=self.scene.bones[u].rest;let lo=self.scene.bones[l].rest;
        if (lo.x-self.scene.bones[u].length).abs()>0.01||lo.y.abs()>0.01||(up.scale_x-up.scale_y).abs()>0.01||up.scale_x<=0.||lo.scale_x<=0.||self.scene.bones[u].length<=0.||self.scene.bones[l].length<=0.{return Err("IK chain must be connected tip-to-root, with positive uniform upper scale.".into())}
        self.scene.constraints.push(c);Ok(id)
    }
}
fn canonical_manifest(path:&Path)->Result<PathBuf>{
    let p=if path.is_dir(){path.join("manifest.json")}else{path.to_owned()};fs::canonicalize(p).map_err(err)
}
fn manifest(path:&Path)->Result<(Manifest,Vec<Texture>)>{
    let m:Manifest=serde_json::from_slice(&read_limited(path,16*1024*1024)?).map_err(err)?;
    if m.schema!=LINK_SCHEMA||m.version!=1||m.assets.len()>MAX_ASSETS||!dimensions_ok(m.canvas.width,m.canvas.height){return Err("Unsupported Smock asset manifest.".into())}
    let parent=path.parent().ok_or("Manifest has no directory")?;
    let mut seen=HashSet::new();let mut textures=Vec::with_capacity(m.assets.len());let mut total=0usize;
    for a in &m.assets{
        if a.id.is_empty()||a.id.len()>128||!seen.insert(a.id.clone())||!relative_png(&a.image)||!dimensions_ok(a.width,a.height){return Err("Invalid Smock asset entry.".into())}
        let p=fs::canonicalize(parent.join(&a.image)).map_err(err)?;
        if !p.starts_with(parent){return Err("Smock texture escapes its manifest folder.".into())}
        let t=Texture::from_png(read_limited(&p,MAX_IMAGE_BYTES)?)?;
        if t.width!=a.width||t.height!=a.height{return Err(format!("Smock asset dimensions differ from PNG: {}",a.name))}
        total=total.checked_add(t.png.len()).ok_or("Texture limit")?;if total>MAX_TEXTURE_BYTES{return Err("Manifest embeds too many textures.".into())}
        textures.push(t);
    }
    Ok((m,textures))
}
/// A full path of this system or of another: a project made on Linux also opens on Windows, and the other way round.
fn whole_path(p:&Path)->bool{
 let t=p.to_string_lossy();let b=t.as_bytes();
 p.is_absolute()||t.starts_with('/')||t.starts_with(r"\\")||b.len()>2&&b[0].is_ascii_alphabetic()&&b[1]==b':'&&matches!(b[2],b'\\'|b'/')
}
fn source_path(m:&Manifest,path:&Path)->Option<PathBuf>{m.source_project.as_ref().map(|p|if p.is_absolute(){p.clone()}else{path.parent().unwrap_or(Path::new(".")).join(p)})}
pub fn from_smock(path:&Path)->Result<Project>{
    let path=canonical_manifest(path)?;let (m,textures)=manifest(&path)?;
    let name=m.source_project.as_ref().and_then(|p|p.file_stem()).and_then(|s|s.to_str()).unwrap_or("Smock import");
    let mut p=Project::empty(name,m.canvas);let root=p.scene.bones[0].id.clone();let lid=p.id("smock");
    let mut link=SmockLink{id:lid,manifest:path.clone(),source_project:source_path(&m,&path),assets:vec![]};
    for (a,t) in m.assets.into_iter().zip(textures){let joint=a.joint();let (_,attachment)=p.add_image(a.name,&root,t,Transform::at(a.x as f32,a.y as f32,0.),a.visible)?;
        link.assets.push(LinkedAsset{asset_id:a.id,attachment,width:a.width,height:a.height,source_x:a.x,source_y:a.y,joint,parent:a.parent,bone:None});}
    p.links.push(link);p.validate()?;
    // Parts that were cut apart in Smock bring their joints: the skeleton is there from the start.
    p.skeleton_from_joints(0)?;p.validate()?;Ok(p)
}
/// Relink an moved Smock source only when all existing stable asset IDs match.
pub fn relink_smock(project:&mut Project,index:usize,path:&Path)->Result<RefreshReport>{
    let path=canonical_manifest(path)?;let (m,textures)=manifest(&path)?;
    let mut next=project.clone();let link=next.links.get_mut(index).ok_or("Unknown Smock link")?;
    let present:HashSet<_>=m.assets.iter().map(|a|a.id.as_str()).collect();
    if link.assets.is_empty()||link.assets.iter().any(|a|!present.contains(a.asset_id.as_str())){return Err("Selected manifest does not match the linked stable asset IDs.".into())}
    link.manifest=path;
    let report=refresh_smock_parsed(&mut next,index,m,textures)?;*project=next;Ok(report)
}
/// Takes the newest drawing from Smock, by stable ID, all or nothing. Paint stays where it lies on the figure
/// also when its picture got another frame; bones, weights, keys and names given here are kept.
pub fn refresh_smock(project:&mut Project,index:usize)->Result<RefreshReport>{
    let old=project.links.get(index).ok_or("Unknown Smock link")?;
    let new=read_smock(&old.manifest)?;apply_smock(project,index,new)
}
/// A drawing as Smock sent it, read and checked. Reading takes a while and can happen beside the editor;
/// taking it over is quick.
pub struct Incoming{manifest:Manifest,textures:Vec<Texture>}
pub fn read_smock(path:&Path)->Result<Incoming>{let (manifest,textures)=manifest(path)?;Ok(Incoming{manifest,textures})}
pub fn apply_smock(project:&mut Project,index:usize,new:Incoming)->Result<RefreshReport>{refresh_smock_parsed(project,index,new.manifest,new.textures)}
fn refresh_smock_parsed(project:&mut Project,index:usize,m:Manifest,textures:Vec<Texture>)->Result<RefreshReport>{
    let mut next=project.clone();let old=next.links.get(index).ok_or("Unknown Smock link")?.clone();
    let mut report=RefreshReport::default();let mut link=old.clone();link.source_project=source_path(&m,&old.manifest);
    let order:Vec<Id>=m.assets.iter().map(|a|a.id.clone()).collect();
    let present:HashSet<&Id>=order.iter().collect();
    for l in &old.assets{if !present.contains(&l.asset_id){report.missing.push(next.scene.attachment(&l.attachment).map_or(l.asset_id.clone(),|a|a.name.clone()))}}
    let root=next.scene.bones.first().ok_or("Rig has no bones")?.id.clone();
    let mut fresh=vec![];
    for (a,t) in m.assets.into_iter().zip(textures){
        let joint=a.joint();
        if let Some(l)=link.assets.iter_mut().find(|l|l.asset_id==a.id){
            let Some(att)=next.scene.attachments.iter_mut().find(|x|x.id==l.attachment)else{report.skipped.push(a.name);continue};
            let same=next.textures.get(&att.texture).is_some_and(|o|o.png==t.png);
            let by=Vec2::new((a.x-l.source_x) as f32,(a.y-l.source_y) as f32);
            let framed=(a.width,a.height)!=(l.width,l.height)||by!=Vec2::ZERO;
            if framed{
                if (a.width,a.height)!=(l.width,l.height){report.resized.push(a.name.clone())}if by!=Vec2::ZERO{report.moved.push(a.name.clone())}
                crate::rigging::reframe(att,by,(l.width,l.height),(a.width,a.height));
                l.width=a.width;l.height=a.height;l.source_x=a.x;l.source_y=a.y;
            }
            let aid=att.id.clone();
            if !same||framed{next.textures.insert(att.texture.clone(),t);report.updated+=1;if next.refit_mesh(&aid)?{report.remeshed+=1}}
            // A joint moved in Smock moves here too, as long as the bone still stands where it came from.
            if joint!=l.joint{
                if let (Some(was),Some(now),Some(b))=(l.joint,joint,l.bone.clone()){
                    let rig=next.scene.validate()?;let pose=rig.evaluate(&next.scene,None,0.,false);
                    if rig.by_id.get(&b).is_some_and(|i|pose.world[*i].translation.distance(Vec2::from_array(was))<0.75)&&next.move_joint(&b,Vec2::from_array(now)).is_ok(){report.joints+=1;}
                }
                l.joint=joint;
            }
            l.parent=a.parent;
        }else{
            let (_,attachment)=next.add_image(a.name.clone(),&root,t,Transform::at(a.x as f32,a.y as f32,0.),a.visible)?;
            fresh.push(attachment.clone());
            link.assets.push(LinkedAsset{asset_id:a.id,attachment,width:a.width,height:a.height,source_x:a.x,source_y:a.y,joint,parent:a.parent,bone:None});report.added+=1
        }
    }
    next.links[index]=link;
    next.place_new_parts(index,&order,&fresh);
    // Only for a figure that got its bones from Smock; one that was rigged by hand keeps its own skeleton.
    if !fresh.is_empty()&&next.links[index].assets.iter().any(|a|a.bone.is_some()){report.joints+=next.skeleton_from_joints(index)?;}
    next.synchronize_version();next.validate()?;*project=next;Ok(report)
}
impl Project{
    /// Parts that are new go where they lie in Smock, between the same neighbours, and not on top of everything.
    fn place_new_parts(&mut self,index:usize,order:&[Id],fresh:&[Id]){
        let slot_of=|p:&Self,asset:&Id|p.links[index].assets.iter().find(|a|a.asset_id==*asset).and_then(|a|p.scene.attachment(&a.attachment)).map(|a|a.slot.clone());
        for (i,id) in order.iter().enumerate(){
            let Some(slot)=slot_of(self,id)else{continue};
            if !self.links[index].assets.iter().any(|a|a.asset_id==*id&&fresh.contains(&a.attachment)){continue}
            // Right above the nearest part below it, or right below the nearest one above.
            let below=order[..i].iter().rev().find_map(|o|slot_of(self,o));
            let above=order[i+1..].iter().find_map(|o|slot_of(self,o).filter(|_|!self.links[index].assets.iter().any(|a|a.asset_id==*o&&fresh.contains(&a.attachment))));
            let put=|list:&mut Vec<Id>|{let Some(from)=list.iter().position(|s|*s==slot)else{return};let s=list.remove(from);
                let at=below.as_ref().and_then(|b|list.iter().position(|s|s==b)).map(|i|i+1).or_else(||above.as_ref().and_then(|a|list.iter().position(|s|s==a))).unwrap_or(list.len());list.insert(at,s);};
            let mut ids:Vec<Id>=self.scene.slots.iter().map(|s|s.id.clone()).collect();put(&mut ids);
            let mut all=std::mem::take(&mut self.scene.slots);
            for id in &ids{if let Some(k)=all.iter().position(|s|s.id==*id){let s=all.remove(k);self.scene.slots.push(s);}}
            self.scene.slots.append(&mut all);
            for k in self.scene.animations.iter_mut().flat_map(|a|&mut a.draw_order_keys){put(&mut k.value);}
        }
    }
}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct FileStamp {len:u64,modified:Option<SystemTime>,hash:u64}
fn same_file_metadata(a:&fs::Metadata,b:&fs::Metadata)->bool{
    if a.len()!=b.len()||a.modified().ok()!=b.modified().ok(){return false}
    #[cfg(unix)]{use std::os::unix::fs::MetadataExt;if a.dev()!=b.dev()||a.ino()!=b.ino(){return false}}
    true
}
fn read_stamped(path:&Path,keep:bool)->Result<(Vec<u8>,FileStamp,fs::Metadata)>{
    let mut f=File::open(path).map_err(err)?;let before=f.metadata().map_err(err)?;
    if !before.is_file()||before.len()>MAX_PROJECT_BYTES{return Err("Project file exceeds the size limit.".into())}
    let mut bytes=Vec::with_capacity(if keep{before.len() as usize}else{0});
    let mut hash=0xcbf29ce484222325u64;let mut total=0u64;let mut buf=[0u8;64*1024];
    loop{let n=f.read(&mut buf).map_err(err)?;if n==0{break}total+=n as u64;if total>MAX_PROJECT_BYTES{return Err("Project exceeds the size limit.".into())}
      for x in &buf[..n]{hash^=*x as u64;hash=hash.wrapping_mul(0x100000001b3)}
      if keep{bytes.extend_from_slice(&buf[..n]);}
    }
    let after=f.metadata().map_err(err)?;let current=fs::metadata(path).map_err(err)?;
    if total!=before.len()||!same_file_metadata(&before,&after)||!same_file_metadata(&after,&current){return Err("Project changed while reading. Please reopen.".into())}
    Ok((bytes,FileStamp{len:total,modified:after.modified().ok(),hash},after))
}
pub fn stamp(path:&Path)->Result<FileStamp>{read_stamped(path,false).map(|(_,s,_)|s)}
pub fn load(path:&Path)->Result<(Project,FileStamp)>{
    let (bytes,stamp,meta)=read_stamped(path,true)?;
    let mut p:Project=serde_json::from_slice(&bytes).map_err(err)?;drop(bytes);
    // The privately delivered experimental projects predate the v4 marker. Promote
    // only explicit imported_rig projects; original v1-v3 documents stay unchanged.
    if p.scene.imported_rig.is_some()&&p.version==p.scene.version&&matches!(p.version,VERSION|ADVANCED_VERSION|COMPOSITION_VERSION){p.synchronize_version();}
    p.validate()?;for t in p.textures.values(){t.decode()?;}
    if !same_file_metadata(&meta,&fs::metadata(path).map_err(err)?){return Err("Project changed while opening. Please reopen.".into())}Ok((p,stamp))
}
pub(crate) struct Staged(pub(crate) PathBuf);impl Drop for Staged{fn drop(&mut self){let _=if self.0.is_dir(){fs::remove_dir_all(&self.0)}else{fs::remove_file(&self.0)};}}
fn parent(path:&Path)->Result<&Path>{let p=path.parent().filter(|p|!p.as_os_str().is_empty()).unwrap_or(Path::new("."));if p.is_dir(){Ok(p)}else{Err("Destination folder does not exist.".into())}}
pub fn save(path:&Path,p:&Project,expected:Option<FileStamp>)->Result<FileStamp>{
    p.validate()?;let dir=parent(path)?;let exists=path.exists();
    if exists{if expected.is_none(){return Err("File already exists. Choose another filename.".into())}if fs::symlink_metadata(path).map_err(err)?.file_type().is_symlink(){return Err("Cannot save through a symbolic link.".into())}if stamp(path)?!=expected.unwrap(){return Err("Project changed outside Ply. Save As to keep both copies.".into())}}
    else if expected.is_some(){return Err("The opened project no longer exists. Save As instead.".into())}
    let staged=Staged(dir.join(format!(".ply-save-{}.tmp",nonce())));
    let mut f=OpenOptions::new().create_new(true).write(true).open(&staged.0).map_err(err)?;
    serde_json::to_writer(&mut f,p).map_err(err)?;f.flush().map_err(err)?;f.sync_all().map_err(err)?;drop(f);
    if fs::metadata(&staged.0).map_err(err)?.len()>MAX_PROJECT_BYTES{return Err("Project exceeds the portable file limit.".into())}
    if exists{if stamp(path)?!=expected.unwrap(){return Err("Project changed while saving. Save As instead.".into())}fs::rename(&staged.0,path).map_err(err)?}
    else{fs::hard_link(&staged.0,path).map_err(err)?;}
    #[cfg(unix)]{let _=File::open(dir).and_then(|f|f.sync_all());}
    stamp(path)
}
pub(crate) fn stage_dir(dest:&Path)->Result<Staged>{if dest.exists(){return Err("Export folder already exists. Choose a new folder.".into())}let s=Staged(parent(dest)?.join(format!(".ply-export-{}",nonce())));fs::create_dir(&s.0).map_err(err)?;Ok(s)}
pub(crate) fn publish_dir(stage:&Staged,dest:&Path)->Result<()>{if dest.exists(){return Err("Export destination appeared during export.".into())}fs::rename(&stage.0,dest).map_err(err)}
pub(crate) fn write_file(path:&Path,bytes:&[u8])->Result<()> {
    if let Some(p)=path.parent(){fs::create_dir_all(p).map_err(err)?;}let mut f=OpenOptions::new().create_new(true).write(true).open(path).map_err(err)?;
    f.write_all(bytes).and_then(|_|f.sync_all()).map_err(err)
}
pub(crate) fn write_notices(stage:&Path,p:&Project)->Result<()>{
    for (name,text) in &p.notices{write_file(&stage.join("licenses").join(name),text.as_bytes())?;}
    // 0.1.2 saved default sample projects predate the portable notice map.
    if p.notices.is_empty()&&p.name=="Klea · Skadii CC BY 4.0"{
      write_file(&stage.join("licenses/Klea-LICENSE.md"),include_bytes!("../assets/course/Klea-LICENSE.md"))?;
      write_file(&stage.join("licenses/Klea-ATTRIBUTION.txt"),include_bytes!("../assets/course/Klea-ATTRIBUTION.txt"))?;
    }
    Ok(())
}
/// Runtime compatibility preflight mirrors the Godot importer budgets without
/// rejecting large native projects that only need editor/atlas/sequence work.
pub fn runtime_export_json(p:&Project)->Result<Vec<u8>>{
    p.validate()?;
    let mut seen=HashSet::new();let mut pixels=0u64;let mut paths=HashSet::new();
    for a in &p.scene.attachments{if seen.insert(&a.texture){
        let t=&p.textures[&a.texture];pixels+=t.width as u64*t.height as u64;
        if pixels>64*1024*1024{return Err("Godot runtime export exceeds its 64-Mpixel texture budget. Reduce textures or split the rig.".into())}
        // Windows/macOS filesystems may merge case variants and reject reserved names.
        let lower=a.texture.to_lowercase();
        if !paths.insert(lower.clone())||lower.split('/').any(|part|{
            let stem=part.split('.').next().unwrap_or_default();
            part.ends_with(['.',' '])||part.contains(['<','>','"','|','?','*'])||matches!(stem,"con"|"prn"|"aux"|"nul")||
            (stem.len()==4&&(stem.starts_with("com")||stem.starts_with("lpt"))&&matches!(stem.as_bytes()[3],b'1'..=b'9'))
        }){return Err("Texture paths are not portable across supported Godot platforms.".into())}
    }}
    if p.scene.animations.iter().map(|a|a.events.len()).sum::<usize>()>100_000{return Err("Godot runtime export exceeds its combined event budget.".into())}
    if p.scene.attachments.iter().filter_map(|a|a.mesh.as_ref()).flat_map(|m|&m.vertices).map(|v|v.weights.len()).sum::<usize>()>1_000_000{return Err("Godot runtime export exceeds its mesh influence budget.".into())}
    let names=p.scene.bones.iter().map(|a|a.name.as_str()).chain(p.scene.slots.iter().map(|a|a.name.as_str())).chain(p.scene.attachments.iter().map(|a|a.name.as_str())).chain(p.scene.animations.iter().map(|a|a.name.as_str())).chain(p.scene.skins.iter().map(|a|a.name.as_str())).chain(p.scene.constraints.iter().map(|a|a.name.as_str())).chain(p.scene.live_ik.iter().map(|a|a.name.as_str())).chain(p.scene.transform_constraints.iter().map(|a|a.name.as_str())).chain(p.scene.path_constraints.iter().map(|a|a.name.as_str())).chain(p.scene.clipping.iter().map(|a|a.name.as_str())).chain(p.scene.mixes.iter().map(|a|a.name.as_str())).chain(p.scene.skin_sets.iter().map(|a|a.name.as_str()));
    if names.into_iter().any(|name|name.chars().count()>4096){return Err("Godot runtime names must contain no more than 4096 characters.".into())}
    // Compact JSON with bounded output avoids allocating an arbitrarily large
    // intermediate export only to discover that Godot cannot import it.
    struct JsonBudget(Vec<u8>);
    impl Write for JsonBudget{
      fn write(&mut self,b:&[u8])->std::io::Result<usize>{
       if self.0.len().saturating_add(b.len())>64*1024*1024{return Err(std::io::Error::other("Godot runtime JSON exceeds 64 MiB. Split the rig or reduce dense keys."))}
       self.0.extend_from_slice(b);Ok(b.len())
      }fn flush(&mut self)->std::io::Result<()>{Ok(())}
    }
    let mut out=JsonBudget(Vec::new());serde_json::to_writer(&mut out,&p.scene).map_err(err)?;
    Ok(out.0)
}
pub fn export_runtime(dest:&Path,p:&Project)->Result<PathBuf>{
    let json=runtime_export_json(p)?;let stage=stage_dir(dest)?;
    let mut used=HashSet::new();for a in &p.scene.attachments{if used.insert(&a.texture){let t=&p.textures[&a.texture];write_file(&stage.0.join(&a.texture),&t.png)?;}}
    write_file(&stage.0.join("rig.plyanim"),&json)?;
    write_notices(&stage.0,p)?;
    publish_dir(&stage,dest)?;Ok(dest.join("rig.plyanim"))
}
pub fn export_atlas(dest:&Path,p:&Project)->Result<()>{
    p.validate()?;let stage=stage_dir(dest)?;let mut items:Vec<_>=p.textures.iter().collect();items.sort_by(|a,b|b.1.height.cmp(&a.1.height).then(a.0.cmp(b.0)));
    let width=items.iter().map(|(_,t)|t.width+4).max().unwrap_or(4).next_power_of_two().max(512).min(MAX_DIM);
    let mut x=2;let mut y=2;let mut row=0;let mut placements=vec![];
    for (n,t) in items{
        if t.width+4>width{return Err("Texture exceeds atlas width.".into())}
        if x+t.width+2>width{x=2;y+=row+4;row=0;}
        if y+t.height+2>MAX_DIM{return Err("Atlas exceeds 8192 pixels. Split the rig into smaller textures.".into())}
        placements.push((n,t,x,y));x+=t.width+4;row=row.max(t.height);
    }
    let height=(y+row+2).next_power_of_two().max(4);if !dimensions_ok(width,height){return Err("Atlas pixel limit exceeded.".into())}
    let mut img=RgbaImage::new(width,height);let mut regions=BTreeMap::new();
    for (name,t,x,y) in placements{let tex=t.decode()?;image::imageops::replace(&mut img,&tex,x as i64,y as i64);regions.insert(name.clone(),serde_json::json!({"x":x,"y":y,"width":t.width,"height":t.height}));}
    write_file(&stage.0.join("atlas.png"),&encode_png(img)?)?;
    write_file(&stage.0.join("atlas.json"),&serde_json::to_vec_pretty(&serde_json::json!({"schema":"ply.atlas","version":1,"image":"atlas.png","width":width,"height":height,"regions":regions})).map_err(err)?)?;
    write_notices(&stage.0,p)?;publish_dir(&stage,dest)
}

/// CPU raster export deliberately separate from the cached GPU editor canvas.
pub struct RasterCache{pub decoded:BTreeMap<String,RgbaImage>}
impl RasterCache{pub fn new(p:&Project)->Result<Self>{let mut decoded=BTreeMap::new();let mut total=0u64;for (n,t) in &p.textures{total+=(t.width as u64)*(t.height as u64);if total>64*1024*1024{return Err("Decoded texture pixel limit exceeded.".into())}decoded.insert(n.clone(),t.decode()?);}Ok(Self{decoded})}}
pub fn render(p:&Project,rig:&RigMap,pose:&Pose,skin:Option<&str>,cache:&RasterCache)->Result<RgbaImage>{
    let mut draw=DrawList::new(&p.scene,rig,skin);draw.deform(&p.scene,pose);render_draw(p,&draw,cache)
}
pub fn render_draw(p:&Project,draw:&DrawList,cache:&RasterCache)->Result<RgbaImage>{
    render_area(p,draw,cache,Vec2::ZERO,1.,p.scene.canvas.width,p.scene.canvas.height)
}
/// A part of the world, `w` by `h` pixels, with `scale` pixels to one unit.
pub fn render_area(p:&Project,draw:&DrawList,cache:&RasterCache,origin:Vec2,scale:f32,w:u32,h:u32)->Result<RgbaImage>{
    if !dimensions_ok(w,h){return Err("Render size limit.".into())}
    let at=|v:Vec2|(v-origin)*scale;
    let mut dst=RgbaImage::new(w,h);
    for d in &draw.items{
        if !d.visible||d.color[3]<=0.{continue}
        let a=&p.scene.attachments[d.attachment];
        let Some(tex)=cache.decoded.get(&a.texture)else{continue};
        let (positions,uv,indices)=d.render_geometry();
        for q in indices.chunks_exact(3){
            let (i,j,k)=(q[0]as usize,q[1]as usize,q[2]as usize);
            triangle(&mut dst,tex,[at(positions[i]),at(positions[j]),at(positions[k])],[uv[i],uv[j],uv[k]],d.color);
        }
    }Ok(dst)
}
fn edge(a:glam::DVec2,b:glam::DVec2,p:glam::DVec2)->f64{(b-a).perp_dot(p-a)}
fn top_left(a:glam::DVec2,b:glam::DVec2)->bool{let d=b-a;d.y<0.||(d.y==0.&&d.x>0.)}
fn triangle(dst:&mut RgbaImage,tex:&RgbaImage,p:[Vec2;3],mut uv:[Vec2;3],color:[f32;4]){
    // Rasterize a common 1/256-pixel lattice in f64. Independently clipped
    // neighbouring triangles share edge ownership rather than leaving pinholes
    // or double compositing from f32 intersection roundoff. UV stays continuous.
    let mut p=p.map(|v|(v.as_dvec2()*256.).round()/256.);
    let mut area=edge(p[0],p[1],p[2]);if !area.is_finite()||area.abs()<1e-6{return}if area<0.{p.swap(1,2);uv.swap(1,2);area=-area;}
    let min=p[0].min(p[1]).min(p[2]);let max=p[0].max(p[1]).max(p[2]);let x0=min.x.floor().max(0.)as u32;let y0=min.y.floor().max(0.)as u32;
    let x1=max.x.ceil().min(dst.width()as f64).max(0.)as u32;let y1=max.y.ceil().min(dst.height()as f64).max(0.)as u32;
    let tl=[top_left(p[1],p[2]),top_left(p[2],p[0]),top_left(p[0],p[1])];
    for y in y0..y1{for x in x0..x1{let a=glam::DVec2::new(x as f64+0.5,y as f64+0.5);let es=[edge(p[1],p[2],a),edge(p[2],p[0],a),edge(p[0],p[1],a)];
        if es.iter().zip(tl).any(|(e,tl)|*e<0.||(*e==0.&&!tl)){continue}
        let v=uv[0]*(es[0]/area)as f32+uv[1]*(es[1]/area)as f32+uv[2]*(es[2]/area)as f32;let tx=(v.x*tex.width()as f32-0.5).clamp(0.,(tex.width()-1)as f32);let ty=(v.y*tex.height()as f32-0.5).clamp(0.,(tex.height()-1)as f32);
        let ix=tx.floor()as u32;let iy=ty.floor()as u32;let fx=tx-ix as f32;let fy=ty-iy as f32;
        let taps=[(ix,iy,(1.-fx)*(1.-fy)),((ix+1).min(tex.width()-1),iy,fx*(1.-fy)),(ix,(iy+1).min(tex.height()-1),(1.-fx)*fy),((ix+1).min(tex.width()-1),(iy+1).min(tex.height()-1),fx*fy)];
        let mut src=[0f32;4];for (tx,ty,weight) in taps{let c=tex.get_pixel(tx,ty).0;let a=c[3]as f32/255.;src[3]+=a*weight;for i in 0..3{src[i]+=c[i]as f32/255.*a*weight;}}
        if src[3]<=0.{continue}for i in 0..3{src[i]*=color[i]*color[3];}src[3]*=color[3];
        let d=dst.get_pixel_mut(x,y);let da=d[3]as f32/255.;let inv=1.-src[3];let oa=src[3]+da*inv;
        if oa>0.{for i in 0..3{d[i]=(((src[i]+d[i]as f32/255.*da*inv)/oa).clamp(0.,1.)*255.).round()as u8;}d[3]=(oa.clamp(0.,1.)*255.).round()as u8;}
    }}
}
pub fn export_sequence(dest:&Path,p:&Project,animation:&str,fps:u32,skin:Option<&str>)->Result<usize>{
    let rig=p.validate()?;let a=p.scene.animation(animation);let mix=p.scene.mixes.iter().find(|m|m.id==animation);let (duration,name)=a.map(|a|(a.duration,a.name.as_str())).or_else(||mix.map(|m|(m.duration,m.name.as_str()))).ok_or("Choose an animation first.")?;
    let plan=mix.map(|m|crate::mixing::MixPlan::new(&p.scene,&rig,m)).transpose()?;let mut scratch=crate::mixing::MixScratch::default();
    if !(1..=60).contains(&fps){return Err("FPS must be 1–60.".into())}
    let n=(duration*fps as f32).ceil().max(1.)as usize;let pixels=n as u64*p.scene.canvas.width as u64*p.scene.canvas.height as u64;
    if n>600||pixels>512*1024*1024{return Err("Sequence exceeds frame or pixel budget. Reduce duration, canvas size or FPS.".into())}
    let stage=stage_dir(dest)?;let cache=RasterCache::new(p)?;
    let mut pose=Pose::default();let mut draw=DrawList::new(&p.scene,&rig,skin);let looping=a.map(|a|a.looping).or(mix.map(|m|m.looping)).unwrap_or(false);
    let mut at=|t:f32,pose:&mut Pose|if let (Some(m),Some(plan))=(mix,&plan){plan.evaluate_into(&p.scene,&rig,m,t,false,pose,&mut scratch);}else{rig.evaluate_into(&p.scene,a,t,false,pose);};
    let mut frames=crate::sway::Frames::new(&p.scene,&rig,duration,fps,looping,&mut at);
    for i in 0..n{let t=i as f32/fps as f32;frames.pose(t,&mut pose,&mut at);draw.deform(&p.scene,&pose);let b=encode_png(render_draw(p,&draw,&cache)?)?;write_file(&stage.0.join(format!("frame-{i:04}.png")),&b)?}
    write_file(&stage.0.join("sequence.json"),&serde_json::to_vec_pretty(&serde_json::json!({"schema":"ply.sequence","version":1,"animation":name,"fps":fps,"frames":n,"pattern":"frame-%04d.png"})).map_err(err)?)?;write_notices(&stage.0,p)?;publish_dir(&stage,dest)?;Ok(n)
}
