//! Optional contextual instruction in the real editor. The canvas remains
//! the primary surface; the lesson outline and theory are explicit disclosures.
mod plan;
mod demo;
mod practice;
mod packed;
mod store;
pub(super) mod live;
mod advanced;
pub(super) mod workshop;
pub(super) mod build;
pub use practice::Exercise;
pub use live::Focus;
pub use build::{Kit,Locate};
use super::{editor::{Editor,Dialog,Tree},icons,theme::*,widgets::*};
use egui::{Align,Align2,Layout,Rect,Sense,Ui,vec2,pos2};
use plan::{Text,STAGES,lessons};
use demo::Play;

#[derive(Clone,Debug,PartialEq,Eq)]
pub enum Action { Close, Open(Exercise), Reference(Exercise), ResumePractice, ArtistSamples, ImportKit(Kit), Locate(Locate) }
#[derive(Clone,Copy,PartialEq,Eq)]
enum Page { Path, Lesson(usize), Build(Kit) }
pub struct Course{
 page:Page,active:Option<usize>,store:store::Store,demo:Play,details:bool,show_demo:bool,
 live:Option<live::Live>,reviewed:bool,reference:bool,build:Option<build::BuildSession>,build_step:Option<build::Step>,
}
fn q(en:&'static str,vi:&'static str)->&'static str{Text(en,vi).s()}
/// A flat utility-panel disclosure, aligned with the surrounding text.
 /// Both states reserve the same row and keep the affordance at the right;
 /// the entire row is clickable and has native keyboard accessibility.
fn disclosure(ui:&mut Ui,label:&str,open:bool)->egui::Response{
 let t=theme();let (r,mut resp)=ui.allocate_exact_size(vec2(ui.available_width().max(1.),28.),Sense::click());
 let p=ui.painter().with_clip_rect(r);
 if resp.hovered(){p.rect_filled(r,4.,t.hover);}
 if resp.has_focus(){p.rect_stroke(r.shrink(0.5),4.,egui::Stroke::new(1.,t.dim),egui::StrokeKind::Inside);}
 p.text(r.left_center(),Align2::LEFT_CENTER,label,font(13.),t.text);
 // Same native chevron geometry, painted directly at this small size so
 // texture resampling cannot attenuate the muted icon's contrast.
 let at=r.right_center()-vec2(7.,0.);
 let points=if open{[at+vec2(-4.5,-2.5),at+vec2(0.,2.),at+vec2(4.5,-2.5)]}
 else{[at+vec2(-2.5,-4.5),at+vec2(2.,0.),at+vec2(-2.5,4.5)]};
 p.add(egui::Shape::line(points.to_vec(),egui::Stroke::new(2.,t.dim)));
 if resp.clicked(){resp.mark_changed();}
 resp.widget_info(||egui::WidgetInfo::labeled(egui::Role::DisclosureTriangle,ui.is_enabled(),label));
 ui.ctx().accesskit_node_builder(resp.id,|node|node.set_expanded(open^resp.clicked()));
 resp
}
fn artist_lesson(id:&str)->bool{practice::PRIVATE_ART&&matches!(id,"parts"|"skin"|"fk"|"ik"|"walk"|"mesh"|"weights"|"deform"|"keys"|"curve"|"timing"|"idle"|"flight"|"event"|"swap"|"transition"|"layer"|"additive"|"skinset"|"transform"|"clip"|"path"|"reuse"|"closedpath")}
fn prefer_current(id:&str)->bool{if matches!(id,"workspace-preferences"|"image-import"|"smock-refresh"|"outputs"){return true}matches!(id,"view"|"parts"|"smock"|"finish")&&!artist_lesson(id)}
fn artist_cue(id:&str,phase:u8)->Option<&'static str>{Some(match id{
 "parts"=>if phase==0{q("In Setup > Slots, hide front-thigh.","Trong Thiết lập > Slot, ẩn front-thigh.")}else{q("Inspect the knee overlap, then restore front-thigh.","Xem phần chồng ở gối, rồi hiện lại front-thigh.")},
 "skin"=>q("Setup > Skins: activate full-skins/girl-spring-dress.","Thiết lập > Skin: chọn full-skins/girl-spring-dress rồi Dùng skin."),
 "fk"=>q("Setup: select upper-back-arm and rotate it with R.","Thiết lập: chọn upper-back-arm rồi xoay bằng R."),
 "ik"=>q("Animate Reach practice. Select Hand target and move it with G.","Hoạt ảnh Reach practice. Chọn Hand target rồi kéo bằng G."),
 "transition"=>match phase{0=>q("F3: Transition practice. Set jump Fade in to 0.5 s.","F3: Transition practice. Đặt Tăng dần của jump là 0,5 giây."),1=>q("Scrub to 1.25 s; inspect the crossfade.","Kéo tới 1,25 giây; xem chuyển mượt."),_=>q("Scrub past 1.5 s; inspect the incoming jump.","Kéo qua 1,5 giây; xem động tác nhảy.")},
 "layer"=>if phase==0{q("F3: Layer practice. Set arm-gesture Bone mask to upper-back-arm and weight 0.5.","F3: Layer practice. Chọn Mặt nạ xương upper-back-arm và trọng số 0,5.")}else{q("Scrub past 0.5 s and compare the running legs.","Kéo qua 0,5 giây và so sánh chân chạy.")},
 "skinset"=>q("Setup > Skins: activate the Amber traveler set.","Thiết lập > Skin: chọn Amber traveler rồi Dùng bộ skin."),
 "reuse"=>if phase==0{q("Assets: select coin-1-art then coin-2-art.","Tài nguyên: chọn coin-1-art rồi coin-2-art.")}else{q("Animate Orbit. Scrub near the middle.","Hoạt ảnh Orbit. Kéo đến giữa.")},
 "path"=>if phase==0{q("Setup > Constraints: Weighted vine path. Drag a point near the upper bend sideways.","Thiết lập > Ràng buộc: Weighted vine path. Kéo một điểm ở khúc cong trên sang bên.")}else{q("Animate Sway. Scrub past 0.5 s.","Hoạt ảnh Sway. Kéo qua 0,5 giây.")},
 "closedpath"=>match phase{0=>q("Animate Orbit. Select Orbit driver and at 0 s set Pose X to 0.12.","Hoạt ảnh Orbit. Chọn Orbit driver và tại 0 giây đặt Pose X = 0,12."),1=>q("At 4 s set Pose X to 1.12.","Tại 4 giây đặt Pose X = 1,12."),_=>q("Scrub above 3 s but before 4 s. Inspect spacing.","Kéo qua 3 giây nhưng trước 4 giây. Xem khoảng cách.")},
 "clip"=>if phase==0{q("Setup > Constraints: Left eye aperture. Set Last slot to L_eye-light.","Thiết lập > Ràng buộc: Left eye aperture. Đặt Slot cuối là L_eye-light.")}else{q("Animate Gaze sweep. Scrub near 1 s to check both pupils.","Hoạt ảnh Gaze sweep. Kéo gần 1 giây, kiểm tra hai đồng tử.")},
 "transform"=>if phase==0{q("Setup > Constraints: Synchronize blades. Set Rotation mix to 1.","Thiết lập > Ràng buộc: Synchronize blades. Đặt Trộn góc là 1.")}else{q("Animate Blade rotation · live link. Scrub past 0.5 s.","Hoạt ảnh Blade rotation · live link. Kéo qua 0,5 giây.")},
 "walk"=>if phase==0{q("Animate walk; scrub near the start.","Hoạt ảnh walk; kéo gần đầu.")}else{q("Scrub past 70%; compare the supporting leg.","Kéo qua 70%; so sánh chân chịu lực.")},
 "mesh"=>q("In Assets choose body. Press M, 2, then click inside one triangle.","Trong Tài nguyên chọn body. Nhấn M, 2 rồi bấm trong một tam giác."),
 "weights"=>q("Assets > body, M, W. Inspect a two-weight vertex; adjust one influence slightly and Set normalized weight.","Tài nguyên > body, M, W. Xem đỉnh hai trọng số; chỉnh nhẹ một ảnh hưởng rồi Đặt trọng số chuẩn hóa."),
 "deform"=>match phase{
 0=>q("In Animate choose the authored left pose.","Trong Hoạt ảnh chọn dáng gốc left."),
 1=>q("Choose right. Inspect the beak, eye fit and feather contour.","Chọn right. Xem mỏ, viền mắt và lông."),
 2=>q("Choose Deform practice. At 1 s select body in Assets, press M and gently drag one mesh vertex.","Chọn Deform practice. Tại 1 giây chọn body trong Tài nguyên, nhấn M rồi kéo nhẹ một đỉnh."),
 _=>q("Scrub to 2 s; the original contour should return.","Kéo đến 2 giây; đường viền ban đầu phải trở lại.")
 },
 "keys"=>match phase{0=>q("Click Animate; create Arm study, duration 2 s.","Bấm Hoạt ảnh; tạo Arm study, dài 2 giây."),1=>q("Select upper-back-arm. Time field: 0 s. Press K.","Chọn upper-back-arm. Ô thời gian: 0 giây. Nhấn K."),2=>q("Time: 1 s. Press R and rotate the selected arm.","Thời gian: 1 giây. Nhấn R và xoay tay đã chọn."),_=>q("Time: 2 s. Press K to key the end pose.","Thời gian: 2 giây. Nhấn K để tạo key cuối.")},
 "curve"=>if phase==0{q("Arm timing practice: expand upper-back-arm, select a Rotation key. Properties / Interpolation / Bézier.","Arm timing practice: mở upper-back-arm, chọn key Góc xoay. Thuộc tính / Nội suy / Bézier.")}else{q("Click Curve graph in the timeline toolbar to inspect the easing.","Bấm Đồ thị đường cong trên thanh dòng thời gian để xem tăng giảm tốc.")},
 "timing"=>q("Move the middle rotation key from 0.8 s toward 1.2 s.","Dời key xoay giữa từ 0,8 giây về 1,2 giây."),
 "idle"=>match phase{0=>q("Click Animate; create Tail idle, duration 2 s.","Bấm Hoạt ảnh; tạo Tail idle, dài 2 giây."),1=>q("Select tail-feathers. Time: 0 s. Press K. Note its rotation (°).","Chọn tail-feathers. Thời gian: 0 giây. Nhấn K. Ghi nhớ góc xoay."),2=>q("Time: 1 s. Press R and rotate the tail slightly.","Thời gian: 1 giây. Nhấn R và xoay nhẹ đuôi."),3=>q("Time: 2 s. Double-click the rotation value in Properties; restore the first angle.","Thời gian: 2 giây. Bấm đúp ô góc xoay ở Thuộc tính; nhập lại góc đầu."),_=>q("Enable Loop in the timeline toolbar; match the first and last pose.","Bật Lặp trên thanh dòng thời gian; khớp dáng đầu và cuối.")},
 "flight"=>match phase{
  0=>q("Animate jump; scrub below 0.12 s.","Hoạt ảnh jump; kéo dưới 0,12 giây."),
  1=>q("Scrub near the apex at 0.33 s.","Kéo gần đỉnh tại 0,33 giây."),
  _=>q("Scrub above 0.60 s. Compare the recovery.","Kéo qua 0,60 giây. So sánh hồi thế.")
 },
 "event"=>q("In jump, add an event named landing_fx at 0.60 s.","Trong jump, thêm sự kiện tên landing_fx ở 0,60 giây."),
 "swap"=>if phase<=1{q("Animate Wink practice; in slot L_eye-closed at 0.5 s choose L_eye-closed.","Hoạt ảnh Wink practice; ở slot L_eye-closed tại 0,5 giây chọn L_eye-closed.")}else{q("At 0.7 s choose No attachment.","Tại 0,7 giây chọn Không ảnh gắn.")},
 "additive"=>if phase==0{q("F3: Direction practice. Layer 2: Additive, weight 0.5; scroll to XY and move it.","F3: Direction practice. Lớp 2: Cộng thêm, trọng số 0,5; cuộn tới XY rồi kéo.")}else{q("Scrub past 0.5 s; inspect eyes and idle.","Kéo qua 0,5 giây; xem mắt và idle.")},
 _=>return None
})}

/// One imperative cue. The full bilingual rationale and exact instructions
/// remain available under Details, rather than competing with the real editor.
fn cue(id:&str,phase:u8,guide:bool,mechanical:bool)->&'static str{if packed::exercise(id).is_some(){return packed::cue(id,phase)}if workshop::is_workshop(id){return workshop::cue(id,phase)}if artist_lesson(id){if let Some(c)=artist_cue(id,phase){return c}}match id{
 "view"=>match phase{
  0=>q("Press H and drag the canvas, or scroll to zoom.","Nhấn H rồi kéo vùng vẽ, hoặc cuộn để phóng."),
  1=>q("Press F to fit the artwork.","Nhấn F để vừa khung hình."),
  2=>q("Switch to Animate in the top bar.","Chuyển sang Hoạt ảnh ở thanh trên."),
  _=>q("Return to Setup.","Trở lại Thiết lập.")},
 "parts"=>if phase==0{q("In Slots, hide one limb.","Trong Slot, ẩn một chi.")}else{q("Inspect the overlap, then restore visibility.","Xem phần chồng, rồi bật lại hiển thị.")},
 "smock"=>q("Open a Smock manifest. Select Assets to inspect the linked layers.","Mở manifest Smock rồi chọn Tài nguyên để xem các lớp liên kết."),
 "pivot"=>if guide{if phase==1{q("Undo the misplaced bone. Select Base and redraw from 1 to 2.","Hoàn tác xương sai vị trí. Chọn Base rồi vẽ lại từ 1 đến 2.")}else{q("Select Base. Press B and drag from 1 to 2.","Chọn Base. Nhấn B rồi kéo từ 1 đến 2.")}}else{q("Select a parent bone. Press B and draw a child at its joint.","Chọn xương cha. Nhấn B rồi vẽ xương con ở khớp.")},
 "parent"=>if guide{if phase==1{q("Undo the misplaced bone. Select Upper arm and redraw from 1 to 2.","Hoàn tác xương sai vị trí. Chọn Upper arm rồi vẽ lại từ 1 đến 2.")}else{q("Select Upper arm. Press B and drag from 1 to 2.","Chọn Upper arm. Nhấn B rồi kéo từ 1 đến 2.")}}else{q("Select the upper bone. Press B and draw its child.","Chọn xương trên. Nhấn B rồi vẽ xương con.")},
 "bind"=>q("Slots: bind Upper arm plate to Upper arm, then Forearm plate to Forearm.","Slot: gắn Upper arm plate vào Upper arm, rồi Forearm plate vào Forearm."),
 "skin"=>q("In Skins choose Ocean helmet, then activate it.","Trong Skin chọn Ocean helmet rồi kích hoạt."),
 "fk"=>q("In Animate, select Reach and rotate an arm bone with R.","Trong Hoạt ảnh, chọn Reach rồi nhấn R xoay một xương tay."),
 "ik"=>q("In Animate, select Hand IK.L and move its target with G or Pose X/Y.","Trong Hoạt ảnh, chọn Hand IK.L rồi di chuyển mục tiêu bằng G hoặc Tư thế X/Y."),
 "walk"=>if phase==0{q("Select Walk in Animate and scrub near the start.","Chọn Walk trong Hoạt ảnh rồi kéo gần đầu clip.")}else{q("Scrub near the end. Compare the poses.","Kéo gần cuối clip. So sánh tư thế.")},
 "mesh"=>q("Select Ribbon art in Assets. Press M, then create a mesh in Edit.","Chọn Ribbon art ở Tài nguyên. Nhấn M, rồi tạo lưới trong Chỉnh sửa."),
 "weights"=>q("M, then Weights and Inspect weights. Select a vertex and set a new normalized weight.","Nhấn M, mở Trọng số và Kiểm tra trọng số. Chọn đỉnh rồi đặt trọng số chuẩn hóa mới."),
 "deform"=>match phase{
 0=>q("Animate Wind and scrub near the start.","Chọn Wind trong Hoạt ảnh rồi kéo gần đầu."),
 1=>q("Scrub near the end. Inspect the deformation.","Kéo gần cuối. Kiểm tra biến dạng."),
 2=>q("Choose Deform practice. At 1 s select Ribbon art, press M and gently drag a vertex.","Chọn Deform practice. Tại 1 giây chọn Ribbon art, nhấn M rồi kéo nhẹ một đỉnh."),
 _=>q("Scrub to 2 s; the original contour should return.","Kéo đến 2 giây; đường viền ban đầu phải trở lại.")
 },
 "keys"=>q("Create a 2 s clip. Press K at 0, rotate at 1 s, then K at 2 s.","Tạo clip 2 giây. Nhấn K tại 0, xoay ở 1 giây, rồi K tại 2 giây."),
 "curve"=>q("Choose a key, change its interpolation and open the Curve graph.","Chọn key, đổi nội suy và mở đồ thị đường cong."),
 "timing"=>q("Drag a key diamond to a new time in the timeline.","Kéo hình thoi key đến thời điểm mới trên dòng thời gian."),
 "idle"=>if mechanical{q("Create a 2 s looping Idle. Key Upper arm at 0, change its pose at 1 s, then match 0 at 2 s.","Tạo Idle lặp 2 giây. Key Upper arm tại 0, đổi tư thế tại 1 giây, rồi khớp lại lúc 0 ở 2 giây.")}else{q("Create a looping Idle. Change a middle pose and match the first and last keys.","Tạo Idle lặp. Đổi tư thế giữa rồi khớp key đầu và cuối.")},
 "flight"=>match (phase,mechanical){
  (0,true)=>q("In Animate, select Reach action. Scrub near the start.","Trong Hoạt ảnh, chọn Reach action. Kéo gần đầu clip."),
  (1,true)=>q("Scrub to contact at 1 s. Compare the reach.","Kéo đến contact ở 1 giây. So sánh tầm vươn."),
  (_,true)=>q("Scrub to recover at 1.7 s. Inspect the returning arm.","Kéo đến recover ở 1,7 giây. Quan sát tay quay lại."),
  (0,false)=>q("Choose a non-looping action in Animate and inspect its beginning.","Chọn hành động không lặp trong Hoạt ảnh và xem phần đầu."),
  (1,false)=>q("Scrub to contact. Press F if the artwork is clipped.","Kéo đến nhịp chạm. Nhấn F nếu hình bị khuất."),
  _=>q("Scrub to recovery and inspect follow-through.","Kéo tới hồi thế và xem chuyển động nối tiếp.")
 },
 "event"=>if mechanical{q("At contact (1 s), add contact_fx from timeline options.","Tại contact (1 giây), thêm contact_fx từ tùy chọn dòng thời gian.")}else{q("At an action contact, add a gameplay event from timeline options.","Tại nhịp chạm, thêm sự kiện gameplay từ tùy chọn dòng thời gian.")},
 "reuse"=>if phase==0{q("In Assets, select two different Specimen carriers.","Trong Tài nguyên, chọn hai khay Specimen khác nhau.")}else{q("Switch to Animate and scrub past the middle.","Chuyển Hoạt ảnh rồi kéo qua giữa clip.")},
 "swap"=>match phase{0=>q("Select Blink practice in Animate. Select Helmet in Slots and press K at 0 s.","Chọn Blink practice trong Hoạt ảnh. Chọn Helmet ở Slot và nhấn K tại 0 giây."),1=>q("At 0.5 s, choose Helmet blink in Attachment.","Tại 0,5 giây, chọn Helmet blink ở Ảnh gắn."),_=>q("At 0.7 s, choose the original Helmet again.","Tại 0,7 giây, chọn lại Helmet gốc.")},
 "transition"=>match phase{0=>q("Press F3. Choose Transition practice and set Wave Fade in to 0.5 s.","Nhấn F3. Chọn Transition practice và đặt Tăng dần của Wave 0,5 giây."),1=>q("Scrub to 1.25 s to inspect the fade.","Kéo đến 1,25 giây để xem chuyển mượt."),_=>q("Scrub beyond 1.5 s to see the incoming clip.","Kéo qua 1,5 giây để xem clip mới.")},
 "layer"=>if phase==0{q("F3: choose Layer practice. Set Wave Bone mask to Arm.R only, then weight to 0.5.","F3: chọn Layer practice. Đặt Mặt nạ xương Wave chỉ Arm.R rồi trọng số 0,5.")}else{q("Scrub to a wave pose. Compare its walking legs.","Kéo đến tư thế vẫy. So sánh bước chân.")},
 "additive"=>if phase==0{q("F3: choose Direction practice. Set Additive, weight 0.5, then move the XY pad.","F3: chọn Direction practice. Đặt Cộng thêm, trọng số 0,5 rồi kéo bảng XY.")}else{q("Scrub and inspect the head over the base idle.","Kéo và quan sát đầu trên idle nền.")},
 "skinset"=>q("In Skins, select Travel gear. Add Ocean helmet and Moss chestplate; activate the set.","Trong Skin, chọn Travel gear. Thêm Ocean helmet và Moss chestplate; kích hoạt set."),
 "path"=>if phase==0{q("In Setup, select Main blade path in Constraints. Drag its top point sideways.","Trong Thiết lập, chọn đường Main blade ở Ràng buộc. Kéo điểm đầu sang ngang.")}else{q("Switch to Animate and scrub Tidal current.","Chuyển Hoạt ảnh rồi kéo Tidal current.")},
 "closedpath"=>match phase{0=>q("In Animate select Transport driver. At 0 s set Pose X to 0.12.","Trong Hoạt ảnh chọn Transport driver. Tại 0 giây đặt Tư thế X = 0,12."),1=>q("At 6 s set Pose X to 1.12 to preserve the loop.","Tại 6 giây đặt Tư thế X = 1,12 để giữ vòng lặp."),_=>q("Scrub just before the end. Check carrier spacing.","Kéo đến sát cuối. Kiểm tra khoảng cách giữa khay.")},
 "clip"=>q("In Setup select Inspection aperture in Constraints. Zoom in, then drag a corner inward.","Trong Thiết lập chọn Inspection aperture ở Ràng buộc. Phóng to rồi kéo góc vào trong."),
 "transform"=>if phase==0{q("In Constraints, select Secondary rotor. Set Rotation offset 45° and Rotation mix 0.5.","Ở Ràng buộc, chọn Secondary rotor. Đặt lệch góc 45° và Trộn góc 0,5.")}else{q("Switch to Animate and scrub to inspect linked rotation.","Chuyển Hoạt ảnh rồi kéo để xem liên kết xoay.")},
 "export"=>q("Use File > Export runtime, then choose a new destination folder.","Dùng Tệp > Xuất runtime, rồi chọn thư mục đích mới."),
 "finish"=>q("File menu / Export runtime; choose a destination folder.","Menu Tệp / Xuất runtime; chọn thư mục đích."),
 _=>""
}}
fn path_order()->&'static [usize]{static ORDER:std::sync::OnceLock<Vec<usize>>=std::sync::OnceLock::new();ORDER.get_or_init(||{let mut ids=(0..lessons().len()).collect::<Vec<_>>();ids.sort_by_key(|&i|lessons()[i].stage);ids})}
fn next_in_path(i:usize)->Option<usize>{let ids=path_order();let pos=ids.iter().position(|&x|x==i)?;ids.get(pos+1).copied()}
fn previous_in_path(i:usize)->Option<usize>{let ids=path_order();let pos=ids.iter().position(|&x|x==i)?;ids.get(pos.checked_sub(1)?).copied()}
fn is_study(id:&str)->bool{matches!(id,"walk"|"flight"|"reuse")}
fn lesson_locate(e:&Editor,id:&str)->Option<Locate>{if packed::exercise(id).is_some(){return packed::locate(e,id)}if workshop::is_workshop(id){return match id{"sheet-focus"|"sheet-edit"|"mix-create"=>Some(Locate::Timeline),"slot-motion"=>Some(Locate::Tree(Tree::Slots)),"mesh-create"|"mesh-outline"|"weight-paint"|"smock-refresh"=>Some(Locate::Tree(Tree::Assets)),"skin-create"=>Some(Locate::Tree(Tree::Skins)),"constraint-create"|"path-clip-create"=>Some(Locate::Tree(Tree::Ik)),"rig-edit"=>Some(Locate::Tree(Tree::Bones)),_=>None}}
 let bone=|name:&str|e.project.scene.bones.iter().find(|b|b.name==name).map(|b|Locate::Bone(b.id.clone()));
 let slot=|name:&str|e.project.scene.slots.iter().find(|s|s.name==name).map(|s|Locate::Slot(s.id.clone()));
 Some(match id{
  "view"=>Locate::Canvas,"parts"=>slot("front-thigh").unwrap_or(Locate::Tree(Tree::Slots)),
  "smock"=>Locate::Header,"pivot"=>bone("Base").unwrap_or(Locate::Tree(Tree::Bones)),"parent"=>bone("Upper arm").unwrap_or(Locate::Tree(Tree::Bones)),
  "bind"|"swap"=>Locate::Tree(Tree::Slots),"skin"|"skinset"=>Locate::Tree(Tree::Skins),
  "fk"|"keys"|"curve"|"timing"=>bone("upper-back-arm").or_else(||bone("Upper arm")).unwrap_or(Locate::Timeline),
  "ik"=>bone("Hand target").unwrap_or(Locate::Tree(Tree::Bones)),
  "mesh"|"weights"|"deform"|"reuse"=>Locate::Tree(Tree::Assets),
  "path"|"closedpath"|"clip"|"transform"=>Locate::Tree(Tree::Ik),
  "export"|"finish"=>Locate::Header,_=>Locate::Timeline
 })
}
fn where_result(id:&str,phase:u8)->(&'static str,&'static str){if packed::exercise(id).is_some(){return ("",packed::result(id,phase))}if workshop::is_workshop(id){return ("",workshop::result(id,phase))}match id{
 "view"=>(q("Left toolbar · H / F; top Setup / Animate.","Thanh trái · H / F; trên · Thiết lập / Hoạt ảnh."),q("Artwork pans or zooms; F returns to fit. Setup restores the rest pose.","Hình dịch hoặc phóng; F vừa khung. Thiết lập trả dáng nghỉ.")),
 "parts"=>(q("Right hierarchy · Slots tab (square icon), eye beside the named slot.","Cây bên phải · tab Slot (ô vuông), mắt cạnh slot."),q("One piece disappears, then returns without shifting the rig.","Một mảnh ẩn rồi hiện lại, rig không đổi.")),
 "smock"=>(q("File menu / Open project or Smock manifest; then right Assets tab.","Menu Tệp / Mở dự án/manifest Smock; rồi tab Tài nguyên."),q("The linked layers appear as independently editable assets.","Các lớp liên kết xuất hiện dưới dạng tài nguyên riêng.")),
 "pivot"|"parent"=>(q("Right Bones tab; select parent. Left bone tool B; drag marker 1 to 2.","Tab Xương bên phải; chọn cha. Công cụ B bên trái; kéo 1 đến 2."),q("A new bone connects to the right parent at the joint. Wrong? Ctrl+Z.","Xương mới nối đúng cha ở khớp. Sai? Ctrl+Z.")),
 "bind"=>(q("Setup · right Slots tab. Select each plate; Properties / Bind to bone.","Thiết lập · tab Slot phải. Chọn từng mảnh; Thuộc tính / Gắn xương."),q("Both plates follow their matching bones without changing position.","Hai mảnh đi theo đúng xương và không đổi vị trí.")),
 "skin"|"skinset"=>(q("Setup · right Skins tab. Select named skin/set; Activate.","Thiết lập · tab Skin bên phải. Chọn skin/bộ; kích hoạt."),q("Artwork changes; skeleton and animation remain.","Hình thay đổi; xương và hoạt ảnh giữ nguyên.")),
 "fk"|"ik"=>(q("Right Bones tab; choose named bone. Left Rotate R or Move G.","Tab Xương phải; chọn xương. Xoay R hoặc di chuyển G bên trái."),q("The named child chain follows the pivot/target without separation.","Chuỗi xương con theo tâm/mục tiêu không tách rời.")),
 "walk"|"flight"=>(q("Animate · clip list and frame ruler above Dope sheet.","Hoạt ảnh · danh sách clip và thước khung trên bảng keyframe."),q("Inspect the actual source poses at each beat; no authoring credit.","Quan sát dáng gốc theo nhịp; không tính là tự tạo rig.")),
 "mesh"|"weights"=>(q("Right Assets tab; select attachment. Press M to enter mesh workspace.","Tab Tài nguyên phải; chọn ảnh gắn. M để vào vùng mesh."),q("The target mesh changes with normalized weights, not unrelated art.","Chỉ mesh mục tiêu đổi, trọng số chuẩn hóa.")),
 "deform"=>(q("Animate · clip list + time field. Assets / body; M edits vertices.","Hoạt ảnh · clip + ô thời gian. Tài nguyên / body; M sửa đỉnh."),q("One authored middle deformation; neutral endpoints remain.","Một biến dạng giữa tự tạo; hai đầu giữ nguyên.")),
 "keys"=>(q("Animate · + New animation by clip list; time field on right; Bones tab.","Hoạt ảnh · + cạnh clip; ô thời gian phải; tab Xương."),q("Three real rotation keys appear on the target track.","Ba key xoay thật xuất hiện trên kênh đích.")),
 "curve"|"timing"=>(q("Dope sheet: expand bone / Rotation. Select diamond; Properties or Curve graph.","Bảng keyframe: mở xương / Góc xoay. Chọn key; Thuộc tính/Đường cong."),q("The intended segment becomes eased or moves in time; other keys remain.","Đoạn đích đổi nội suy/nhịp, các key khác giữ nguyên.")),
 "idle"=>(q("Animate · + new clip; Loop toggle; time field 0 / 1 / 2 s.","Hoạt ảnh · + clip; Lặp; ô thời gian 0 / 1 / 2 s."),q("Middle pose differs and both loop endpoints match.","Dáng giữa khác, hai đầu vòng lặp khớp.")),
 "event"=>(q("Animate · time field; timeline … / Add event.","Hoạt ảnh · ô thời gian; … / Thêm sự kiện."),q("An event marker appears at the intended contact frame.","Dấu sự kiện xuất hiện ở khung chạm.")),
 "reuse"=>(q("Right Assets tab; then Animate / Orbit.","Tab Tài nguyên phải; sau đó Hoạt ảnh / Orbit."),q("Two distinct attachments use one texture; observe their movement.","Hai ảnh gắn dùng một texture; quan sát chuyển động.")),
 "swap"=>(q("Animate · Slots tab; Properties / Attachment; time field.","Hoạt ảnh · tab Slot; Thuộc tính / Ảnh gắn; ô thời gian."),q("The slot changes at the exact frame; unrelated slots stay intact.","Slot đổi đúng khung; các slot khác giữ nguyên.")),
 "transition"|"layer"|"additive"=>(q("F3 opens Mixer; choose practice mix; select the named second layer.","F3 mở Mixer; chọn mix rồi lớp thứ hai."),q("The blend changes at the checked time; base motion remains.","Mix đổi tại thời điểm kiểm tra, chuyển động nền giữ nguyên.")),
 "path"|"closedpath"=>(q("Right Constraints tab; select the path or driver; canvas/time field.","Tab Ràng buộc phải; chọn đường/driver; vùng vẽ/ô thời gian."),q("Followers visibly travel along the edited path.","Các xương theo chuyển động trên đường đã chỉnh.")),
 "clip"=>(q("Setup · Constraints tab; choose clipping window; Last slot or polygon.","Thiết lập · tab Ràng buộc; chọn vùng cắt; Slot cuối/đa giác."),q("Artwork is clipped at the correct scope, not merely hidden.","Hình bị cắt đúng phạm vi, không chỉ ẩn.")),
 "transform"=>(q("Setup · Constraints tab; choose named link; Properties mix.","Thiết lập · tab Ràng buộc; chọn liên kết; Thuộc tính mix."),q("Follower responds to the driver without its own keys.","Xương theo phản hồi driver mà không có key riêng.")),
 "export"|"finish"=>(q("File menu / Export runtime; choose a destination.","Menu Tệp / Xuất runtime; chọn thư mục đích."),q("A runtime bundle is successfully written.","Gói runtime được ghi thành công.")),
 _=>{let _=phase;(q("Work in the real editor.","Thực hành trong trình sửa thật."),q("The required action is checked against the current scene.","Thao tác được kiểm tra trên cảnh hiện tại."))}
}}
fn references(id:&str)->(&'static str,Option<&'static str>){if let Some(url)=packed::reference(id){return (url,None)}match id{
 "workspace-preferences"|"smock-refresh"=>("https://github.com/Quang-APP/Ply/blob/main/GUIDE.md",None),
 "sheet-focus"|"sheet-edit"=>("https://esotericsoftware.com/spine-dopesheet",Some("https://rive.app/docs/editor/animate-mode/graph-editor")),
 "mesh-create"|"mesh-outline"=>("https://esotericsoftware.com/spine-meshes",Some("https://rive.app/docs/editor/manipulating-shapes/meshes")),
 "weight-paint"=>("https://esotericsoftware.com/spine-weights",Some("https://rive.app/docs/editor/manipulating-shapes/meshes")),
 "path-clip-create"=>("https://esotericsoftware.com/spine-path-constraints",Some("https://rive.app/docs/editor/manipulating-shapes/clipping")),
 "skin-create"=>("https://esotericsoftware.com/spine-skins",None),
 "slot-motion"|"image-import"=>("https://esotericsoftware.com/spine-slots",None),
 "constraint-create"=>("https://esotericsoftware.com/spine-ik-constraints",Some("https://rive.app/docs/editor/constraints/ik-constraint")),
 "mix-create"=>("https://en.esotericsoftware.com/spine-applying-animations",None),
 "outputs"=>("https://esotericsoftware.com/spine-export",Some("https://docs.godotengine.org/en/stable/getting_started/first_2d_game/index.html")),
 "view"|"parts"|"smock"|"pivot"|"parent"|"bind"|"fk"=>("https://esotericsoftware.com/spine-first-steps",Some("https://rive.app/docs/editor/manipulating-shapes/bones")),
 "skin"|"skinset"=>("https://esotericsoftware.com/spine-skins",Some("https://rive.app/docs/editor/interface-overview/hierarchy")),
 "ik"=>("https://esotericsoftware.com/spine-ik-constraints",Some("https://rive.app/docs/editor/constraints/ik-constraint")),
 "mesh"|"deform"=>("https://esotericsoftware.com/spine-meshes",Some("https://rive.app/docs/editor/manipulating-shapes/meshes")),
 "weights"=>("https://esotericsoftware.com/spine-weights",Some("https://rive.app/docs/editor/manipulating-shapes/meshes")),
 "timing"=>("https://esotericsoftware.com/spine-dopesheet",Some("https://rive.app/docs/editor/animate-mode/interpolation-easing")),
 "event"=>("https://esotericsoftware.com/spine-events",None),
 "keys"|"idle"|"swap"=>("https://esotericsoftware.com/spine-keys",Some("https://rive.app/docs/editor/animate-mode/keys")),
 "curve"=>("https://esotericsoftware.com/spine-graph",Some("https://rive.app/docs/editor/animate-mode/graph-editor")),
 "clip"=>("https://esotericsoftware.com/spine-clipping",Some("https://rive.app/docs/editor/manipulating-shapes/clipping")),
 "export"|"finish"=>("https://esotericsoftware.com/spine-export",Some("https://rive.app/docs/editor/exporting/exporting-for-runtime")),
 "path"|"closedpath"=>("https://esotericsoftware.com/spine-path-constraints",None),
 "transform"=>("https://esotericsoftware.com/spine-transform-constraints",None),
 "transition"|"layer"|"additive"=>("https://en.esotericsoftware.com/spine-applying-animations",Some("https://rive.app/docs/editor/state-machine/state-machine")),
 _=>("https://esotericsoftware.com/spine-videos",Some("https://rive.app/docs/editor/fundamentals/design-vs-animate-mode"))
}}
fn locate_label(loc:&Locate)->&'static str{match loc{
 Locate::Bone(_)=>q("Select bone","Chọn xương"),Locate::Slot(_)=>q("Select slot","Chọn slot"),
 Locate::TrackBone(..)|Locate::TrackSlot(_)=>q("Find target track","Tìm kênh đích"),
 Locate::Tree(Tree::Bones)=>q("Open Bones","Mở Xương"),Locate::Tree(Tree::Slots)=>q("Open Slots","Mở Slot"),
 Locate::Tree(Tree::Skins)=>q("Open Skins","Mở Skin"),Locate::Tree(Tree::Ik)=>q("Open Constraints","Mở Ràng buộc"),
 Locate::Tree(Tree::Assets)=>q("Open Assets","Mở Tài nguyên"),Locate::Timeline=>q("Show timeline","Hiện dòng thời gian"),
 _=>q("Find control","Tìm điều khiển"),
}}
fn rationale(id:&str)->&'static str{if packed::exercise(id).is_some(){return packed::rationale(id)}match id{
 "view"=>q("Setup defines the rest pose. Animate records changes in a clip, without altering that rest pose.","Thiết lập định nghĩa dáng nghỉ. Hoạt ảnh ghi thay đổi vào clip, không sửa dáng nghỉ."),
 "parts"=>q("A slot is a drawing-order position that holds an attachment. Visibility does not delete the image.","Slot là vị trí trong thứ tự vẽ chứa ảnh gắn. Ẩn slot không xóa hình."),
 "smock"|"smock-refresh"=>q("A linked layer has a stable identity. Refresh its pixels instead of rebuilding the skeleton.","Lớp liên kết có định danh ổn định. Làm mới pixel thay vì dựng lại xương."),
 "pivot"=>q("Place the pivot at a joint, not the center of the image. Rotation should look like a hinge.","Đặt tâm xoay ở khớp, không phải giữa ảnh. Xoay như một bản lề."),
 "parent"|"rig-edit"=>q("A child inherits its parent's motion. A clear hierarchy keeps related parts moving together.","Xương con kế thừa chuyển động của cha. Phân cấp rõ giúp các phần liên quan đi cùng nhau."),
 "bind"=>q("A slot follows its bone; rebinding should preserve the artwork's position in the rest pose.","Slot đi theo xương; gắn lại cần giữ vị trí hình ở dáng nghỉ."),
 "skin"|"skin-create"=>q("A skin changes attachments but reuses the skeleton and animation. You need only one rig for many outfits.","Skin đổi ảnh gắn nhưng dùng lại xương và hoạt ảnh. Nhiều trang phục chỉ cần một rig."),
 "fk"=>q("Forward kinematics (FK) means rotating the parent and child joints yourself.","Động học thuận (FK) nghĩa là tự xoay các khớp cha và con."),
 "ik"|"constraint-create"=>q("Inverse kinematics (IK) aims a bone chain at a target. Connect the elbow before solving; keep translation and stretch deliberate.","Động học nghịch (IK) hướng chuỗi xương tới mục tiêu. Nối khuỷu trước khi giải; chủ động kiểm soát dịch chuyển và co giãn."),
 "walk"=>q("Observe which foot supports the weight, then how the body passes over it. This is a reference study.","Quan sát chân chịu trọng lượng, rồi cách thân đi qua chân đó. Đây là bài tham khảo."),
 "mesh"|"mesh-create"|"mesh-outline"=>q("Use enough triangles to bend a silhouette cleanly, but avoid unnecessary vertices on rigid areas.","Dùng đủ tam giác để uốn viền mượt, tránh đỉnh dư ở vùng cứng."),
 "weights"|"weight-paint"=>q("Weights blend the influence of bones on a vertex. Normalized weights prevent unintended scaling.","Trọng số phối ảnh hưởng xương lên một đỉnh. Chuẩn hóa giúp tránh biến đổi tỷ lệ ngoài ý muốn."),
 "deform"=>q("Deform keys store offsets relative to the bind mesh. Neutral endpoints restore the original contour.","Key biến dạng lưu độ lệch so với mesh gốc. Hai đầu trung tính trả lại đường viền."),
 "keys"=>q("Key the important poses, then let interpolation fill the gaps. Fewer well-chosen keys are easier to revise.","Tạo key cho dáng quan trọng rồi để nội suy điền khoảng giữa. Ít key đúng chỗ giúp sửa dễ hơn."),
 "curve"=>q("Easing controls how fast the joint moves between poses, without changing the keyed poses.","Độ mượt nội suy điều khiển tốc độ giữa các dáng mà không đổi dáng đã tạo key."),
 "timing"|"sheet-edit"=>q("Retiming changes when a pose arrives, not its values. Move related keys together to keep the pose coherent.","Đổi nhịp thay thời điểm đến của dáng, không đổi giá trị. Dời các key liên quan cùng nhau để giữ dáng."),
 "idle"=>q("A loop needs matching first and last poses. Inspect the seam at playback speed, not only while scrubbing.","Vòng lặp cần dáng đầu và cuối khớp. Xem điểm nối ở tốc độ phát thật, không chỉ kéo thanh thời gian."),
 "flight"=>q("Find the anticipation, strongest action and recovery. Compare how these poses communicate weight and intention.","Tìm nhịp chuẩn bị, động tác chính và hồi thế. So cách các dáng thể hiện trọng lượng và ý định."),
 "event"=>q("An event marks a time for game logic such as a particle or footstep. It is not a visible pose key.","Sự kiện đánh dấu thời điểm cho logic game như hạt hiệu ứng hoặc bước chân. Nó không phải key dáng."),
 "reuse"=>q("Several slots can share one texture. This reduces duplicated artwork and keeps edits consistent.","Nhiều slot có thể dùng chung texture, giảm ảnh trùng và giữ chỉnh sửa đồng nhất."),
 "swap"=>q("A discrete attachment key switches an image at a chosen frame. It does not interpolate pixels.","Key ảnh gắn rời rạc đổi hình tại khung chọn; không nội suy pixel."),
 "transition"=>q("A fade blends from one clip into another so the incoming motion does not snap into place.","Chuyển mượt phối hai clip để chuyển động mới không nhảy đột ngột."),
 "layer"=>q("A bone mask restricts an animation layer to its intended subtree. The base pose remains elsewhere.","Mặt nạ xương giới hạn lớp hoạt ảnh vào nhánh cần tác động. Dáng nền còn nguyên ở phần khác."),
 "additive"|"mix-create"=>q("An additive layer adds motion offsets; an override replaces the affected pose. Blend points mix source clips without baking them.","Lớp cộng thêm tạo độ lệch; lớp ghi đè thay dáng chịu tác động. Điểm trộn phối clip gốc không cần bake."),
 "skinset"=>q("A skin set combines modular parts such as a helmet and chestplate in one reusable selection.","Bộ skin kết hợp các phần như mũ và áo giáp thành một lựa chọn dùng lại được."),
 "path"|"closedpath"|"path-clip-create"=>q("A follower samples a path using a position value. A closed path wraps that value, useful for repeating travel.","Xương theo đường lấy vị trí theo một giá trị. Đường kín lặp giá trị đó, hữu ích cho chuyển động tuần hoàn."),
 "clip"=>q("A clipping window limits a range of slots to a polygon. It does not erase their textures.","Vùng cắt giới hạn một dải slot trong đa giác. Nó không xóa texture."),
 "transform"=>q("A transform constraint copies selected motion channels from another bone. Keep unused mix channels at zero.","Ràng buộc biến đổi sao chép các kênh chuyển động được chọn. Giữ kênh trộn không dùng ở 0."),
 "export"|"finish"|"outputs"=>q("Keep the editable .ply separate from output: runtime for live rigs, atlas for packed textures, sequence for rendered frames.","Giữ tệp .ply chỉnh sửa riêng khỏi đầu ra: runtime cho rig sống, atlas cho texture đóng gói, sequence cho khung đã render."),
 "workspace-preferences"=>q("Editor settings change your workspace, not the artwork. Choose the appearance and motion behavior you prefer.","Cài đặt thay vùng làm việc, không sửa hình. Chọn giao diện và chuyển động phù hợp với bạn."),
 "sheet-focus"=>q("Pin and filter channels you are working on; the Summary row still represents all pose keys.","Ghim và lọc kênh đang sửa; hàng Tổng hợp vẫn đại diện các key dáng."),
 "slot-motion"=>q("Visibility, tint and draw order are animatable slot properties. They give effects without changing the skeleton.","Hiển thị, màu và thứ tự vẽ là thuộc tính slot có thể animate, tạo hiệu ứng mà không đổi xương."),
 "image-import"=>q("Keep character parts as separate transparent images. A slot lets you position and bind each part independently.","Giữ bộ phận nhân vật là ảnh trong suốt riêng. Slot cho phép đặt và gắn từng phần độc lập."),
 _=>"",
}}
fn reference_label(id:&str,rive:bool)->&'static str{
 if packed::exercise(id).is_some(){return q("Spine · original project","Spine · dự án gốc")}
 if rive{match id{"outputs"=>q("Godot · 2D workflow","Godot · quy trình 2D"),"sheet-focus"|"sheet-edit"=>q("Rive · graph editor","Rive · đồ thị"),"mesh-create"|"mesh-outline"|"weight-paint"=>q("Rive · mesh editing","Rive · chỉnh mesh"),"constraint-create"=>q("Rive · IK","Rive · IK"),"path-clip-create"=>q("Rive · clipping","Rive · cắt hình"),"keys"|"timing"|"idle"|"event"|"swap"=>q("Rive · animation keys","Rive · key hoạt ảnh"),"curve"=>q("Rive · graph editor","Rive · đồ thị"),"mesh"|"weights"|"deform"=>q("Rive · mesh editing","Rive · chỉnh mesh"),"ik"=>q("Rive · IK","Rive · IK"),"clip"=>q("Rive · clipping","Rive · cắt hình"),"export"|"finish"=>q("Rive · runtime export","Rive · xuất runtime"),"transition"|"layer"|"additive"=>q("Rive · state machine","Rive · máy trạng thái"),"skin"|"skinset"=>q("Rive · hierarchy","Rive · phân cấp"),_=>q("Rive · bones / hierarchy","Rive · xương / phân cấp")}}
 else{match id{"workspace-preferences"|"smock-refresh"=>q("Ply · full guide","Ply · hướng dẫn"),"sheet-focus"|"sheet-edit"=>q("Spine · dope sheet","Spine · bảng key"),"slot-motion"|"image-import"=>q("Spine · slots","Spine · slot"),"mesh-create"|"mesh-outline"=>q("Spine · meshes","Spine · mesh"),"weight-paint"=>q("Spine · weights","Spine · trọng số"),"skin-create"=>q("Spine · skins","Spine · skin"),"constraint-create"=>q("Spine · IK","Spine · IK"),"path-clip-create"=>q("Spine · path constraints","Spine · ràng buộc đường"),"mix-create"=>q("Spine · applying animations","Spine · phối hoạt ảnh"),"outputs"=>q("Spine · runtime export","Spine · xuất runtime"),"keys"|"idle"|"swap"=>q("Spine · animation keys","Spine · key hoạt ảnh"),"curve"=>q("Spine · graph","Spine · đồ thị"),"timing"=>q("Spine · dope sheet","Spine · bảng key"),"event"=>q("Spine · events","Spine · sự kiện"),"skin"|"skinset"=>q("Spine · skins","Spine · skin"),"ik"=>q("Spine · IK","Spine · IK"),"mesh"|"deform"=>q("Spine · meshes","Spine · mesh"),"weights"=>q("Spine · weights","Spine · trọng số"),"clip"=>q("Spine · clipping","Spine · cắt hình"),"path"|"closedpath"=>q("Spine · path constraints","Spine · ràng buộc đường"),"transform"=>q("Spine · transform constraints","Spine · ràng buộc biến đổi"),"transition"|"layer"|"additive"=>q("Spine · applying animations","Spine · phối hoạt ảnh"),"export"|"finish"=>q("Spine · runtime export","Spine · xuất runtime"),_=>q("Spine · first steps","Spine · bước đầu")}}
}
impl Course{
 #[cfg(test)]pub(super) fn qa_lesson(id:&str)->Self{
  let i=lessons().iter().position(|l|l.id==id).expect("QA lesson");
  Self{page:Page::Lesson(i),active:Some(i),store:store::Store::at(None),demo:Play::default(),details:false,show_demo:false,live:None,reviewed:false,reference:false,build:None,build_step:None}
 }
 #[cfg(test)]pub(super) fn qa_missing_pack(value:bool){packed::qa_missing(value);}
 #[cfg(test)]pub(super) fn qa_progress(&self)->(Option<u8>,bool,usize){
  let phase=self.live.as_ref().and_then(|s|self.active.map(|i|s.phase(lessons()[i].id)));
  (phase,self.live.as_ref().is_some_and(|l|l.passed),self.store.progress.done.len())
 }
 pub fn new()->Self{
  let store=store::Store::open();
  let active=store.progress.last.as_ref().and_then(|id|lessons().iter().position(|l|l.id==id&&!store.progress.done.contains(l.id)));
  let project=[Kit::Humanoid,Kit::Owl].into_iter().find(|k|k.available()&&store.progress.last.as_deref()==Some(k.id()));
  Self{page:project.map(Page::Build).or_else(||active.map(Page::Lesson)).unwrap_or(Page::Path),active,store,demo:Play::default(),details:false,show_demo:false,live:None,reviewed:false,reference:false,build:None,build_step:None}
 }
 fn done(&self,i:usize)->bool{self.store.progress.done.contains(lessons()[i].id)}
 fn open(&mut self,i:usize){
  self.page=Page::Lesson(i);self.build=None;self.build_step=None;
  if self.active!=Some(i){self.active=Some(i);self.live=None;self.reviewed=false;self.details=false;self.show_demo=false;self.demo=Play::default();}
  self.store.visit(lessons()[i].id,2);
 }
 fn open_build(&mut self,kit:Kit){self.page=Page::Build(kit);self.active=None;self.live=None;self.build=None;self.build_step=None;self.details=false;self.store.visit(kit.id(),0);}
 fn toggle_details(&mut self){self.details=!self.details;if !self.details{self.pause()}}
 pub fn pause(&mut self){self.demo.playing=false}
 pub fn target_guide(&self)->Option<(glam::Vec2,glam::Vec2)>{
  if self.reference{return None}
  match self.page{Page::Build(_)=>self.build_step.as_ref().and_then(|s|s.guide),Page::Lesson(_)=>self.live.as_ref().and_then(live::Live::guide),Page::Path=>None}
 }
 pub fn active_focus(&self)->Option<Focus>{
  if self.reference{return None}
  match self.page{
   Page::Build(_)=>self.build_step.as_ref().and_then(|s|{if s.guide.is_some(){Some(Focus::Canvas)}else{match s.locate.as_ref(){Some(Locate::Bone(_)|Locate::Slot(_)|Locate::Tree(_))=>Some(Focus::Inspector),Some(Locate::Timeline)=>Some(Focus::Timeline),Some(Locate::Header)=>Some(Focus::Header),_=>None}}}),
   Page::Lesson(i) if self.live.as_ref().is_some_and(|l|!l.passed)=>{let id=lessons()[i].id;if self.target_guide().is_some(){Some(Focus::Canvas)}else if id=="constraint-create"{Some(Focus::Inspector)}else{Some(live::focus(id))}},
   _=>None
  }
 }
 pub fn reference_opened(&mut self){self.reference=true;self.pause();}
 pub fn reference_returned(&mut self,e:&Editor){self.reference=false;if let Some(l)=&mut self.live{l.rebind_doc(e);}if let Some(b)=&mut self.build{b.rebind_doc(e);}}
 pub fn start_live(&mut self,e:&Editor,fixture:bool){self.reference=false;match self.page{
  Page::Lesson(i)=>{self.live=Some(live::Live::new(e,lessons()[i].id,fixture));self.reviewed=false;self.store.visit(lessons()[i].id,0);},
  Page::Build(kit) if build::BuildSession::can_continue(e,kit)=>{self.build=Some(build::BuildSession::new(e,kit));self.build_step=None;self.store.visit(kit.id(),0);},
  _=>{}
 }}
 pub fn project_changed(&mut self,e:&Editor){
  match self.page{Page::Lesson(i) if matches!(lessons()[i].id,"smock"|"smock-refresh")=>{self.start_live(e,false);return},
   Page::Build(kit) if build::BuildSession::can_continue(e,kit)=>{self.start_live(e,false);return},_=>{}}
  self.live=None;self.reviewed=false;self.build=None;self.build_step=None;
 }
 fn observe(&mut self,e:&Editor){
  if self.reference{return}
  match self.page{
   Page::Lesson(i)=>if let Some(l)=&mut self.live{if !l.same_doc(e){self.live=None;self.reviewed=false;}else{l.update(e,lessons()[i].id);}},
   Page::Build(_)=>if let Some(b)=&mut self.build{if !b.same_doc(e){self.build=None;self.build_step=None;}else if !e.busy()&&!e.course_edit_in_progress()&&e.canvas_drag.is_none()&&e.timeline_drag.is_none(){self.build_step=Some(b.update(e));}},
   Page::Path=>{}
  }
 }
 fn build_menu(&mut self,ui:&mut Ui,kit:Kit,action:&mut Option<Action>){
  let r=icon(ui,icons::DOTS,false,26.,q("Project options","Tùy chọn dự án"),"");
  popup(&r,218.,|ui|{
   if self.reference{if menu_row(ui,q("Return to your rig","Trở lại rig của bạn"),"",Some(icons::LEFT)).clicked(){ui.close();*action=Some(Action::ResumePractice);}return}
   if menu_row(ui,q("Restart with blank rig","Bắt đầu lại rig trống"),"",Some(icons::NEW)).clicked(){ui.close();*action=Some(Action::Open(kit.start()));}
   if menu_row(ui,q("Finished artist reference","Bản tham khảo gốc"),"",Some(icons::COPY)).clicked(){ui.close();*action=Some(Action::Reference(kit.source()));}
  });
 }
 fn menu(&mut self,ui:&mut Ui,i:usize,e:Option<&Editor>,action:&mut Option<Action>){
  let l=lessons()[i];let (starter,finished)=l.exercises();
  let r=icon(ui,icons::DOTS,false,26.,q("Practice options","Tùy chọn luyện tập"),"");
  popup(&r,218.,|ui|{
   if self.reference{if menu_row(ui,q("Return to practice","Trở lại bài luyện"),"",Some(icons::LEFT)).clicked(){ui.close();*action=Some(Action::ResumePractice)}return}
   if packed::exercise(l.id).is_some()&&!packed::available(starter){if menu_row(ui,q("Install samples","Cài gói mẫu"),"",Some(icons::FOLDER)).clicked(){ui.close();*action=Some(Action::ArtistSamples);}return}
   if l.id!="smock"&&menu_row(ui,q("Open practice copy","Mở bản luyện tập"),"",Some(icons::FOLDER)).clicked(){ui.close();*action=Some(Action::Open(starter))}
   if packed::exercise(l.id).is_none()&&!artist_lesson(l.id)&&!advanced::is_advanced(l.id)&&menu_row(ui,if self.live.is_some(){q("Restart current check","Kiểm tra lại dự án")}else{q("Use current project","Dùng dự án hiện tại")},"",Some(icons::UNDO)).clicked(){ui.close();if let Some(e)=e{self.start_live(e,false)}}
   if let Some(f)=finished{if menu_row(ui,q("Open reference copy","Mở bản tham khảo"),"",Some(icons::COPY)).clicked(){ui.close();*action=Some(Action::Reference(f))}}
  });
 }
 pub fn dock(&mut self,ui:&mut Ui,r:Rect,e:Option<&Editor>)->Option<Action>{
  if let Some(e)=e{self.observe(e)}
  let t=theme();let mut action=None;ui.painter().rect_filled(r,0.,t.panel);
  let top=Rect::from_min_max(r.min,pos2(r.right(),r.top()+37.));
  {let mut u=child(ui,"learn-dock-header",top.shrink2(vec2(6.,3.)));u.horizontal(|ui|{
   match self.page{
    Page::Path=>{ui.label(egui::RichText::new(q("Learn","Học")).font(bold(14.)));},
    Page::Lesson(i)=>{if ui.add_enabled_ui(!self.reference,|ui|icon(ui,icons::LEFT,false,26.,q("Lesson outline","Danh sách bài"),"")).inner.clicked(){self.page=Page::Path;self.pause();}
      ui.label(egui::RichText::new(format!("{:02}/{}",path_order().iter().position(|&x|x==i).unwrap_or(i)+1,lessons().len())).font(font(13.)).color(t.dim));},
    Page::Build(_)=>{if ui.add_enabled_ui(!self.reference,|ui|icon(ui,icons::LEFT,false,26.,q("Learn projects","Dự án học"),"")).inner.clicked(){self.page=Page::Path;self.pause();}ui.label(egui::RichText::new(q("Guided project","Dự án hướng dẫn")).font(font(12.)).color(t.dim));}
   }
   ui.with_layout(Layout::right_to_left(Align::Center),|ui|{
    if icon(ui,icons::X,false,26.,q("Hide lessons","Ẩn bài học"),"F2").clicked(){action=Some(Action::Close);self.pause()}
    match self.page{Page::Lesson(i)=>self.menu(ui,i,e,&mut action),Page::Build(kit)=>self.build_menu(ui,kit,&mut action),Page::Path=>{}}
   });
  });}
  ui.painter().hline(top.x_range(),top.bottom(),egui::Stroke::new(1.,t.line));
  let footer_h=if matches!(self.page,Page::Lesson(_)){45.}else{0.};
  let footer=Rect::from_min_max(pos2(r.left(),r.bottom()-footer_h),r.max);
  let body=Rect::from_min_max(pos2(r.left()+10.,top.bottom()+9.),pos2(r.right()-9.,footer.top()-5.));
  let mut u=child(ui,"learn-dock-content",body);
  let page=self.page;
  egui::ScrollArea::vertical().id_salt(("learn-dock-scroll",match page{Page::Path=>usize::MAX,Page::Lesson(i)=>i,Page::Build(Kit::Humanoid)=>1000,Page::Build(Kit::Owl)=>1001})).auto_shrink([false,false]).show(&mut u,|ui|{
   ui.set_width(body.width()-1.);
   match page{
    Page::Path=>self.path(ui),
    Page::Lesson(i)=>self.lesson(ui,i,e,&mut action),
    Page::Build(kit)=>self.build_page(ui,kit,e,&mut action),
   }
  });
  if let Page::Lesson(i)=self.page{
   ui.painter().hline(footer.x_range(),footer.top(),egui::Stroke::new(1.,t.line));
   let mut u=child(ui,"learn-dock-footer",footer.shrink2(vec2(7.,6.)));
   u.horizontal(|ui|{
    ui.add_enabled_ui(previous_in_path(i).is_some()&&!self.reference,|ui|{if icon(ui,icons::LEFT,false,26.,q("Previous lesson","Bài trước"),"").clicked(){if let Some(previous)=previous_in_path(i){self.open(previous)}}});
    ui.with_layout(Layout::right_to_left(Align::Center),|ui|{
     let ready=self.live.as_ref().is_some_and(|l|l.passed);
     let optional=packed::exercise(lessons()[i].id).is_some();
     ui.add_enabled_ui(!self.reference&&(ready||self.done(i)||optional),|ui|{
      if button(ui,if optional&&!ready&&!self.done(i){q("Skip for now","Để sau")}else if next_in_path(i).is_some(){q("Next lesson","Bài tiếp theo")}else{q("Finish","Hoàn thành")},true).clicked(){
       if ready{self.store.complete(lessons()[i].id);}
       if let Some(next)=next_in_path(i){self.open(next)}else{self.page=Page::Path;self.pause()}
      }
     });
    });
   });
  }
  action
 }
 fn path(&mut self,ui:&mut Ui){
  let t=theme();ui.spacing_mut().item_spacing.y=2.;
  if self.store.warning{note(ui,q("Progress could not be saved","Không lưu được tiến bộ"));}
  ui.label(egui::RichText::new(q("Guided projects","Dự án hướng dẫn")).font(bold(13.)).color(t.text));
  for kit in [Kit::Owl,Kit::Humanoid].into_iter().filter(|k|k.available()){
   let label=kit.title().s();let line=if self.store.progress.done.contains(kit.id()){q("Completed · re-open anytime","Đã hoàn thành · mở lại bất cứ lúc nào")}else if kit==Kit::Humanoid{q("15 bones · from layered artwork","15 xương · từ hình tách lớp")}else{q("5 bones · wings, head and tail","5 xương · cánh, đầu và đuôi")};
   if menu_row(ui,label,"",Some(icons::FIGURE)).clicked(){self.open_build(kit);}note(ui,line);ui.add_space(4.);
  }
  rule(ui);ui.label(egui::RichText::new(q("Skill labs","Bài luyện kỹ năng")).font(bold(13.)).color(t.text));
  if !self.store.progress.legacy_done.is_empty(){note(ui,q("Earlier study history kept; new checks start fresh.","Lịch sử học cũ được giữ; kiểm tra mới bắt đầu lại."));}
  for (s,(name,_)) in STAGES.iter().enumerate(){
   if s>0{ui.add_space(9.);}
   ui.label(egui::RichText::new(name.s()).font(bold(12.)).color(t.dim));
   for (i,l) in lessons().iter().enumerate().filter(|(_,l)|l.stage==s){
    let done=self.done(i);let current=self.active==Some(i);
    let w=ui.available_width().max(60.);
    let g=ui.painter().layout(l.name.s().into(),font(13.),t.text,(w-42.).max(40.));
    let (r,resp)=ui.allocate_exact_size(vec2(w,(g.size().y+9.).max(27.)),Sense::click());
    let p=ui.painter().with_clip_rect(r);
    if current||resp.hovered(){p.rect_filled(r,6.,if current{t.raised}else{t.hover});}
    p.text(r.left_center()+vec2(4.,0.),Align2::LEFT_CENTER,format!("{:02}",path_order().iter().position(|&x|x==i).unwrap_or(i)+1),font(11.),t.dim);
    p.galley(pos2(r.left()+25.,r.center().y-g.size().y*0.5),g,t.text);
    if done{icons::CHECK.paint(&p,r.right_center()-vec2(8.,0.),13.,false,t.good);}else if is_study(l.id){icons::EYE.paint(&p,r.right_center()-vec2(8.,0.),13.,false,t.dim);}
    if tip(resp,l.name.s(),"").clicked(){self.open(i);}
   }
  }
  rule(ui);ui.hyperlink_to(q("Godot · install Ply runtime","Godot · cài runtime Ply"),"https://github.com/Quang-APP/Ply/blob/main/GUIDE.md#godot-runtime-setup");note(ui,q("External workflow; not graded by Ply.","Quy trình bên ngoài; Ply không chấm."));
 }
 fn build_page(&mut self,ui:&mut Ui,kit:Kit,e:Option<&Editor>,action:&mut Option<Action>){
  let t=theme();
  ui.add(egui::Label::new(egui::RichText::new(kit.title().s()).font(bold(16.)).color(t.text)).wrap());note(ui,kit.credit());
  if self.reference{note(ui,q("Artist reference · your rig is kept","Tham khảo gốc · rig của bạn được giữ"));if button(ui,q("Return to your rig","Trở lại rig của bạn"),true).clicked(){*action=Some(Action::ResumePractice);}return}
  if self.build.is_none(){
   ui.add_space(10.);note(ui,q("Import separated art, draw your own bones, bind layers, animate and export one real rig.","Nhập hình tách lớp, vẽ xương, gắn hình, animate và xuất một rig thật."));
   if let Some(e)=e{if build::BuildSession::can_continue(e,kit){if button(ui,q("Continue current rig","Tiếp tục rig hiện tại"),true).clicked(){self.start_live(e,false);}ui.add_space(6.);}}
   if button(ui,q("Start blank rig","Bắt đầu rig trống"),true).clicked(){*action=Some(Action::Open(kit.start()));}
   ui.add_space(6.);if button(ui,q("Open finished reference","Mở bản tham khảo hoàn chỉnh"),false).clicked(){*action=Some(Action::Reference(kit.source()));}
  }else if let Some(st)=&self.build_step{
   ui.add_space(12.);
   ui.horizontal(|ui|{ui.label(egui::RichText::new(st.phase.title().s()).font(bold(12.)).color(t.dim));ui.with_layout(Layout::right_to_left(Align::Center),|ui|{note(ui,&format!("{}/{}",st.progress.0,st.progress.1));});});
   let(r,_)=ui.allocate_exact_size(vec2(ui.available_width(),3.),Sense::hover());
   ui.painter().rect_filled(r,1.5,t.line);let f=(st.progress.0 as f32/st.progress.1.max(1)as f32).clamp(0.,1.);ui.painter().rect_filled(Rect::from_min_size(r.min,vec2(r.width()*f,3.)),1.5,t.good);
   ui.add_space(10.);ui.add(egui::Label::new(egui::RichText::new(&st.action).font(bold(14.)).color(t.text)).wrap());
   ui.add_space(5.);note(ui,&st.result);
   if st.import{note(ui,q("Your own art: File / Import image for PNG; open a Smock manifest for aligned layers.","Hình của bạn: Tệp / Nhập hình PNG; mở manifest Smock cho các lớp đã căn."));ui.add_space(6.);if button(ui,q("Import layered art","Nhập hình tách lớp"),true).clicked(){*action=Some(Action::ImportKit(kit));}}
   if let Some(l)=&st.locate.as_ref().filter(|l|!matches!(l,Locate::Header|Locate::Canvas)){ui.add_space(8.);if button_with_key(ui,locate_label(l),false,"").clicked(){*action=Some(Action::Locate((*l).clone()));}}
   if st.phase==build::Phase::Done{self.store.complete(kit.id());ui.add_space(10.);if button(ui,q("Back to Learn","Về mục Học"),true).clicked(){self.page=Page::Path;}}
  }else{note(ui,q("Preparing the live workspace…","Đang chuẩn bị vùng làm việc…"));}
  ui.add_space(14.);rule(ui);
  let phase=self.build_step.as_ref().map(|s|s.phase).unwrap_or(build::Phase::Import);
  use build::Phase;
  let(id,label,url)=match phase{
   Phase::Import=>("view",q("Spine · prepare artwork","Spine · chuẩn bị hình"),"https://esotericsoftware.com/spine-first-steps"),
   Phase::Skeleton=>("pivot",q("Spine · bones","Spine · xương"),"https://esotericsoftware.com/spine-bones"),
   Phase::Bind=>("bind",q("Spine · slots","Spine · slot"),"https://esotericsoftware.com/spine-slots"),
   Phase::Animate=>("keys",q("Spine · keys","Spine · keyframe"),"https://esotericsoftware.com/spine-keys"),
   Phase::Save|Phase::Export|Phase::Done=>("export",q("Spine · export","Spine · xuất"),"https://esotericsoftware.com/spine-export"),
  };
  ui.hyperlink_to(label,url);if let Some(url)=references(id).1{ui.hyperlink_to(reference_label(id,true),url);}
  if self.build.is_none(){note(ui,q("To resume later, open your saved .ply, then Continue current rig.","Để học tiếp, mở .ply đã lưu rồi Tiếp tục rig hiện tại."));}
 }
 fn lesson(&mut self,ui:&mut Ui,i:usize,e:Option<&Editor>,action:&mut Option<Action>){
  let l=lessons()[i];let t=theme();let study=is_study(l.id);
  ui.add(egui::Label::new(egui::RichText::new(l.name.s()).font(bold(16.)).color(t.text)).wrap());
  if study{note(ui,q("Reference study","Bài tham khảo"));}
  if packed::exercise(l.id).is_some(){note(ui,q("Optional · Artist Samples","Tùy chọn · Artist Samples"));}
  if let Some(artist)=(if self.reference{l.exercises().1}else{Some(l.exercises().0)}).and_then(Exercise::artist_name).filter(|_|practice::PRIVATE_ART||packed::exercise(l.id).is_some()){note(ui,&format!("{artist} · Esoteric Software"));}
  if self.reference{
   ui.add_space(10.);note(ui,q("Reference copy · your practice is kept","Bản tham khảo · bài luyện được giữ"));
   if button(ui,q("Return to practice","Trở lại bài luyện"),true).clicked(){*action=Some(Action::ResumePractice);}return
  }
  ui.add_space(12.);let active=self.live.is_some();let passed=self.live.as_ref().is_some_and(|l|l.passed);
  if !active{
   note(ui,l.goal.s());ui.add_space(8.);
   if let Some(exercise)=packed::exercise(l.id){
    if packed::can_resume(e,l.id){if button(ui,q("Continue saved practice","Tiếp tục bài đã lưu"),true).clicked(){if let Some(e)=e{self.start_live(e,false)}}ui.add_space(3.);}
    if !packed::available(exercise){note(ui,q("Requires the optional Artist Samples pack. Install the extracted folder once.","Cần gói Artist Samples tùy chọn. Cài thư mục đã giải nén một lần."));ui.add_space(5.);if button(ui,q("Install samples","Cài gói mẫu"),true).clicked(){*action=Some(Action::ArtistSamples);}}
    else{if button(ui,q("Open artist practice","Mở bài luyện gốc"),true).clicked(){*action=Some(Action::Open(exercise));}ui.add_space(3.);if button(ui,q("Open original reference","Mở bản gốc tham khảo"),false).clicked(){*action=Some(Action::Reference(exercise));}}
   }else if prefer_current(l.id){if button(ui,q("Use current project","Dùng dự án hiện tại"),true).clicked(){if let Some(e)=e{self.start_live(e,false)}}}
   else if button(ui,q("Open practice art","Mở hình luyện tập"),true).clicked(){*action=Some(Action::Open(l.exercises().0));}
   if packed::exercise(l.id).is_none()&&l.exercises().1.is_some(){ui.add_space(3.);if button(ui,q("View finished reference","Xem bản tham khảo"),false).clicked(){*action=Some(Action::Reference(l.exercises().1.unwrap()));}}
  }else if passed{
   ui.horizontal(|ui|{icons::CHECK.paint(ui.painter(),ui.cursor().min+vec2(8.,9.),14.,false,t.good);ui.add_space(18.);ui.label(egui::RichText::new(if study{q("Reference inspected","Đã xem tham khảo")}else{q("Action verified","Đã kiểm tra thao tác")}).font(bold(13.)).color(t.good));});

  }else{
   let phase=self.live.as_ref().map(|state|state.phase(l.id)).unwrap_or(0);
   let instruction=if l.id=="view"&&e.is_some_and(|e|matches!(&e.dialog,Some(Dialog::Animation))){q("Close New animation, then return to Setup.","Đóng hộp thoại Hoạt ảnh mới, rồi trở lại Thiết lập.")}else{cue(l.id,phase,self.target_guide().is_some(),self.live.as_ref().is_some_and(live::Live::mechanical_fixture))};
   ui.label(egui::RichText::new(if let Some(total)=packed::steps(l.id).or_else(||workshop::steps(l.id)){format!("{} {} / {}",q("Step","Bước"),phase+1,total)}else{format!("{} {}",q("Step","Bước"),phase+1)}).font(bold(12.)).color(t.dim));
   ui.add(egui::Label::new(egui::RichText::new(instruction).font(bold(14.)).color(t.text)).wrap());
   ui.add_space(5.);let (where_,result)=where_result(l.id,phase);
   if !where_.is_empty(){note(ui,where_);ui.add_space(4.);}note(ui,result);
   if let Some(e)=e{if let Some(locate)=(if (l.id=="constraint-create"&&matches!(phase,0|5))||(l.id=="path-clip-create"&&matches!(phase,0|1)){e.project.scene.bones.iter().find(|b|b.parent.is_none()).map(|b|Locate::Bone(b.id.clone()))}else if l.id=="constraint-create"&&phase==4{let upper=e.project.scene.bones.iter().find(|b|b.name=="upperarm_r");let lower=e.project.scene.bones.iter().find(|b|b.name=="forearm_r");let name=if upper.zip(lower).is_some_and(|(u,l)|(u.length-l.rest.x).abs()<=0.01){"forearm_r"}else{"upperarm_r"};e.project.scene.bones.iter().find(|b|b.name==name).map(|b|Locate::Bone(b.id.clone()))}else{lesson_locate(e,l.id)}).filter(|l|!matches!(l,Locate::Header|Locate::Canvas)){ui.add_space(6.);if button(ui,locate_label(&locate),false).clicked(){*action=Some(Action::Locate(locate));}}}
  }
  ui.add_space(13.);rule(ui);
  if disclosure(ui,q("Why this matters","Vì sao cần"),self.details).clicked(){self.toggle_details();}
  if self.details{note(ui,rationale(l.id));}
  ui.add_space(5.);
  let (spine,rive)=references(l.id);
  ui.hyperlink_to(reference_label(l.id,false),spine);
  if let Some(url)=rive{ui.hyperlink_to(reference_label(l.id,true),url);}
 }

}

#[cfg(test)]mod tests{
 use super::*;
 #[test]fn details_and_outline_preserve_observation(){
  let mut c=Course{page:Page::Lesson(3),active:Some(3),store:store::Store::at(None),demo:Play::default(),details:false,show_demo:false,
   live:Some(live::Live::completed_for_test()),reviewed:true,reference:false,build:None,build_step:None};
  c.toggle_details();assert!(c.details&&c.reviewed&&c.live.as_ref().unwrap().passed);
  c.toggle_details();c.page=Page::Path;c.open(3);
  assert!(!c.details&&c.reviewed&&c.live.as_ref().unwrap().passed);
 }
 #[test]fn disclosure_uses_whole_row_and_stable_geometry(){
  for (width,dark) in [(218.,false),(230.,true)]{
   let ctx=egui::Context::default();super::super::theme::setup(&ctx,dark);
   let area=Rect::from_min_size(pos2(0.,0.),vec2(width,160.));
   let mut rects=Vec::new();
   for open in [false,true]{
    let mut out=ctx.run_ui(egui::RawInput{screen_rect:Some(area),..Default::default()},|ui|{
     let mut u=child(ui,"test-disclosure",area.shrink(10.));
     let r=disclosure(&mut u,"Details",open);
     rects.push(r.rect);
    });
    // This layout-only test has no renderer; explicitly discard texture uploads.
    out.textures_delta.clear();
   }
   assert_eq!(rects[0],rects[1]);assert_eq!(rects[0].height(),28.);
   assert!((rects[0].width()-(width-20.)).abs()<1.);
  }
 }
 #[test]fn every_current_lesson_has_compact_bilingual_action_and_distinct_rationale(){
  for vi in [false,true]{super::super::i18n::set_vi(vi);let ctx=egui::Context::default();super::super::theme::setup(&ctx,true);
   for l in lessons(){let why=rationale(l.id);assert!(!why.is_empty(),"missing rationale for {}",l.id);assert_ne!(why,l.goal.s(),"duplicated rationale for {}",l.id);
    let phases=packed::steps(l.id).or_else(||workshop::steps(l.id)).unwrap_or(1);
    for phase in 0..phases{let action=cue(l.id,phase,false,false);assert!(!action.is_empty(),"empty cue {} {}",l.id,phase);let (_,result)=where_result(l.id,phase);assert!(!result.is_empty());let mut out=ctx.run_ui(egui::RawInput{screen_rect:Some(Rect::from_min_size(pos2(0.,0.),vec2(218.,516.))),..Default::default()},|ui|{let t=theme();let label=egui::Label::new(egui::RichText::new(action).font(bold(14.)).color(t.text)).wrap();ui.add(label);note(ui,result);note(ui,why);});out.textures_delta.clear();assert!(!out.shapes.is_empty());}
   }
  }super::super::i18n::set_vi(false);
  let order=path_order();assert_eq!(order.len(),52);for pair in order.windows(2){assert_eq!(next_in_path(pair[0]),Some(pair[1]));assert_eq!(previous_in_path(pair[1]),Some(pair[0]));}
 }
 #[test]fn lessons_draw_at_two_widths_both_themes_and_languages(){
  for (size,dark,vi) in [(vec2(218.,516.),false,true),(vec2(230.,806.),true,false),(vec2(218.,516.),true,false),(vec2(230.,806.),false,true)]{
   let ctx=egui::Context::default();super::super::theme::setup(&ctx,dark);super::super::i18n::set_vi(vi);
   let frame=Rect::from_min_size(pos2(0.,0.),size);
   let mut c=Course{page:Page::Path,active:None,store:store::Store::at(None),demo:Play::default(),details:false,show_demo:false,live:None,reviewed:false,reference:false,build:None,build_step:None};
   for page in [Page::Path].into_iter().chain((0..lessons().len()).map(Page::Lesson)){
    c.page=page;
    for mode in if matches!(page,Page::Lesson(_)){0..5}else{0..1}{
     c.reference=mode==4;c.details=mode==1||mode==2;c.show_demo=mode==2;c.live=if mode==3{Some(live::Live::completed_for_test())}else{None};c.demo.value=0.42;c.demo.choice=1;
     let mut out=ctx.run_ui(egui::RawInput{screen_rect:Some(frame),..Default::default()},|ui|{let _=c.dock(ui,frame,None);});
     // Tessellate geometry without a renderer; explicitly discard texture uploads.
     out.textures_delta.clear();
     assert!(!out.shapes.is_empty());
     for p in ctx.tessellate(out.shapes,out.pixels_per_point){if let egui::epaint::Primitive::Mesh(m)=p.primitive{assert!(m.vertices.iter().all(|v|v.pos.x.is_finite()&&v.pos.y.is_finite()));}}
    }
   }
  }
  super::super::i18n::set_vi(false);
 }
}
