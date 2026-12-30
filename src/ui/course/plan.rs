//! Bilingual course source. Plain text, one stable lesson ID per row.
use std::sync::OnceLock;
use super::{super::i18n,practice::{Exercise,PRIVATE_ART}};
#[derive(Clone,Copy,Debug)]pub struct Text(pub &'static str,pub &'static str);
impl Text{pub fn s(self)->&'static str{if i18n::vi(){self.1}else{self.0}}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum Demo{View,Layers,Bind,Flow,Pivot,Parent,Fk,Skin,Ik,Mesh,Weights,Key,Curve,Timeline,Loop,Strike,Event,Native}
impl Demo{fn read(s:&str)->Option<Self>{Some(match s{"view"=>Self::View,"layers"=>Self::Layers,"bind"=>Self::Bind,"pivot"=>Self::Pivot,"parent"=>Self::Parent,"flow"=>Self::Flow,"fk"=>Self::Fk,"skin"=>Self::Skin,"ik"=>Self::Ik,"mesh"=>Self::Mesh,"weights"=>Self::Weights,"key"=>Self::Key,"curve"=>Self::Curve,"timeline"=>Self::Timeline,"loop"=>Self::Loop,"strike"=>Self::Strike,"event"=>Self::Event,"native"=>Self::Native,_=>return None})}}
#[derive(Clone,Copy,Debug)]pub struct Lesson{pub id:&'static str,pub stage:usize,pub demo:Demo,pub name:Text,pub goal:Text,pub watch:Text,pub practice:Text,pub editor:Text,pub review:Text}
pub const STAGES:[(Text,Text);10]=[
 (Text("First steps","Bước đầu"),Text("See the workspace and prepare separate artwork.","Hiểu giao diện và chuẩn bị hình tách mảnh.")),
 (Text("Build a skeleton","Tạo bộ xương"),Text("Mechanical arm: pivots, hierarchy, binding.","Tay máy: tâm xoay, phân cấp, gắn hình.")),
 (Text("Control the rig","Điều khiển rig"),Text("FK, hand IK, skins and authored walk.","FK, IK tay, skin và đi bộ gốc.")),
 (Text("Deform soft artwork","Biến dạng hình mềm"),Text("Mesh vertices, weights and movement.","Đỉnh lưới, trọng số và chuyển động.")),
 (Text("Animate with intention","Tạo chuyển động có chủ đích"),Text("Keys, easing and timing for any rig.","Key, easing và nhịp cho mọi rig.")),
 (Text("Action and timing","Hành động và nhịp"),Text("Idle, authored actions and gameplay cues.","Idle, hành động gốc và tín hiệu gameplay.")),
 (Text("Compose animation","Kết hợp hoạt ảnh"),Text("Texture reuse, frame swaps, layers, transitions, additive blends and skins.","Dùng lại ảnh, đổi khung, lớp, chuyển mượt, trộn cộng và skin.")),
 (Text("Live constraints","Ràng buộc trực tiếp"),Text("Open and closed paths, clipping and transform links.","Đường mở và kín, vùng cắt và liên kết transform.")),
 (Text("Into the game","Đưa vào game"),Text("Export, check and refine your work.","Xuất, kiểm tra và tinh chỉnh sản phẩm.")),
 (Text("Artist studies · optional","Thực hành nghệ sĩ · tùy chọn"),Text("Edit verified source rigs from the optional Artist Samples pack.","Chỉnh rig gốc đã kiểm chứng từ gói Artist Samples tùy chọn.")),
];
pub fn lessons()->&'static [Lesson]{static ALL:OnceLock<Vec<Lesson>>=OnceLock::new();ALL.get_or_init(||{
 let base=concat!(include_str!("lessons.txt"),"\n", include_str!("packed_lessons.txt"));
 let extras=if PRIVATE_ART{include_str!("artist_lessons.txt")}else{""};
 let replacements:std::collections::HashMap<_,_>=extras.lines().filter(|s|!s.starts_with('#')&&!s.is_empty()).map(|s|(s.split('|').next().unwrap(),s)).collect();
 base.lines().filter(|s|!s.starts_with('#')&&!s.is_empty()).map(|s|{let s=replacements.get(s.split('|').next().unwrap()).copied().unwrap_or(s);let v:Vec<_>=s.split('|').collect();assert_eq!(v.len(),15,"{s}");Lesson{id:v[0],stage:v[1].parse().expect("stage"),demo:Demo::read(v[2]).expect("demo"),name:Text(v[3],v[4]),goal:Text(v[5],v[6]),watch:Text(v[7],v[8]),practice:Text(v[9],v[10]),editor:Text(v[11],v[12]),review:Text(v[13],v[14])}}).collect()})}
impl Lesson{
 pub fn exercises(self)->(Exercise,Option<Exercise>){
    if let Some(e)=super::packed::exercise(self.id){return (e,Some(e))}
    if self.id=="skin-create"{return (if PRIVATE_ART{Exercise::Outfit}else{Exercise::CourierLab},None)}
    if self.id=="weight-paint"{return (if PRIVATE_ART{Exercise::Owl}else{Exercise::RibbonDone},None)}
    if self.id=="slot-motion"{return (if PRIVATE_ART{Exercise::Owl}else{Exercise::Klea},None)}
    if matches!(self.id,"workspace-preferences"|"image-import"|"smock-refresh"|"constraint-create"|"mesh-create"|"mesh-outline"|"sheet-focus"|"sheet-edit"|"mix-create"|"outputs"|"path-clip-create"|"rig-edit"){return (Exercise::Klea,None)}
    if PRIVATE_ART{match self.id{
        "view"|"smock"=>return (Exercise::Klea,None),
        "parts"=>return (Exercise::Alien,None),
        "skin"|"skinset"=>return (Exercise::Outfit,None),
        "fk"=>return (Exercise::AlienKeys,Some(Exercise::Alien)),
        "ik"=>return (Exercise::AlienIk,None),
        "transition"|"layer"=>return (Exercise::AlienMix,None),
        "transform"=>return (Exercise::WindmillLink,Some(Exercise::Windmill)),
        "clip"=>return (Exercise::OwlClip,None),
        "path"=>return (Exercise::Vine,None),
        "reuse"|"closedpath"=>return (Exercise::Coin,None),
        "walk"=>return (Exercise::Goblingirl,Some(Exercise::Klea)),
        "mesh"|"weights"=>return (Exercise::Owl,None),
        "deform"=>return (Exercise::OwlDeform,Some(Exercise::Goblin)),
        "keys"=>return (Exercise::AlienKeys,Some(Exercise::Alien)),
        "curve"|"timing"=>return (Exercise::AlienTiming,Some(Exercise::Speedy)),
        "idle"=>return (Exercise::OwlIdle,Some(Exercise::Windmill)),
        "flight"|"event"=>return (Exercise::Alien,None),
        "swap"=>return (Exercise::OwlSwap,Some(Exercise::Owl)),
        "additive"=>return (Exercise::OwlMix,Some(Exercise::Owl)),
        _=>{}
    }}
    match self.id{
        "pivot"=>(Exercise::Arm,Some(Exercise::ArmDone)),
        "parent"=>(Exercise::ArmParent,Some(Exercise::ArmDone)),
        "bind"=>(Exercise::ArmBind,Some(Exercise::ArmDone)),
        "fk"|"keys"|"curve"|"timing"=>(Exercise::ArmDone,None),
        "mesh"=>(Exercise::Ribbon,Some(Exercise::RibbonDone)),
        "weights"=>(Exercise::RibbonDone,None),
        "deform"=>(Exercise::RibbonDeform,None),
        "idle"=>(Exercise::ArmIdle,Some(Exercise::ArmDone)),
        "flight"|"event"=>(Exercise::ArmAction,None),
        "reuse"|"closedpath"|"clip"|"transform"=>(Exercise::Lumen,None),
        "path"=>(Exercise::Kelp,None),
        "skin"|"swap"|"transition"|"layer"|"additive"|"skinset"=>(Exercise::CourierLab,None),
        "export"=>(Exercise::Klea,None),
        "finish"=>(Exercise::Klea,None),
        _=>(Exercise::Courier,None),
    }
 }
}
#[cfg(test)]mod tests{use super::*;#[test]fn all_rows_valid_and_bilingual(){let all=lessons();assert_eq!(all.len(),52);let mut ids=std::collections::HashSet::new();let mut count=[0;10];for l in all{assert!(ids.insert(l.id));count[l.stage]+=1;for t in [l.name,l.goal,l.watch,l.practice,l.editor,l.review]{assert!(!t.0.is_empty()&&!t.1.is_empty());assert_ne!(t.0,t.1);}}assert!(count.into_iter().all(|n|n>=2));for id in ["reuse","swap","transition","layer","mesh","weights","skin","skinset","ik","additive","path","closedpath","clip","transform","walk","export","finish"]{assert!(ids.contains(id),"Missing lesson {id}");}}}

#[cfg(all(test,feature="private-course-art"))]
#[test]fn all_private_routes_avoid_legacy_character_and_lab(){
 use Exercise::*;
 for l in lessons(){
  let (a,b)=l.exercises();
  assert!(!matches!(a,Courier|CourierLab|Lumen|Kelp|Ribbon|RibbonDone|ArmIdle|ArmAction),"legacy fixture in {}",l.id);
  assert!(!matches!(b,Some(Courier|CourierLab|Lumen|Kelp|Ribbon|RibbonDone|ArmIdle|ArmAction)),"legacy reference in {}",l.id);
 }
}
