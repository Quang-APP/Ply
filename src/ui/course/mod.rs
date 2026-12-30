//! Optional contextual instruction in the real editor. The canvas remains
//! the primary surface; the lesson outline and theory are explicit disclosures.
mod plan;
mod demo;
mod practice;
mod store;
mod live;
mod advanced;
pub use practice::Exercise;
pub use live::Focus;
use super::{editor::{Editor,Dialog},icons,theme::*,widgets::*};
use egui::{Align,Align2,Layout,Rect,Sense,Ui,vec2,pos2};
use plan::{Text,STAGES,lessons};
use demo::Play;

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Action { Close, Open(Exercise), Reference(Exercise), ResumePractice }
#[derive(Clone,Copy,PartialEq,Eq)]
enum Page { Path, Lesson(usize) }
pub struct Course{
 page:Page,active:Option<usize>,store:store::Store,demo:Play,details:bool,show_demo:bool,
 live:Option<live::Live>,reviewed:bool,reference:bool,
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
fn prefer_current(id:&str)->bool{matches!(id,"view"|"parts"|"smock"|"finish")&&!artist_lesson(id)}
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
 "keys"=>q("Make a 2 s clip. Select upper-back-arm; K at 0, R at 1 s, then K at 2 s.","Tạo clip 2 giây. Chọn upper-back-arm; K ở 0, R ở 1 giây rồi K ở 2 giây."),
 "curve"=>q("Arm timing practice: set a rotation key to Bézier, open Curve.","Arm timing practice: đổi key xoay sang Bézier, mở Đường cong."),
 "timing"=>q("Move the middle rotation key from 0.8 s toward 1.2 s.","Dời key xoay giữa từ 0,8 giây về 1,2 giây."),
 "idle"=>q("Make a 2 s looping clip. Key tail-feathers at 0, rotate at 1 s, match the start at 2 s.","Tạo clip lặp 2 giây. Key tail-feathers tại 0, xoay ở 1 giây, khớp đầu ở 2 giây."),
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
fn cue(id:&str,phase:u8,guide:bool,mechanical:bool)->&'static str{if artist_lesson(id){if let Some(c)=artist_cue(id,phase){return c}}match id{
 "view"=>match phase{
  0=>q("Press H and drag the canvas, or scroll to zoom.","Nhấn H rồi kéo vùng vẽ, hoặc cuộn để phóng."),
  1=>q("Press F to fit the artwork.","Nhấn F để vừa khung hình."),
  2=>q("Switch to Animate in the top bar.","Chuyển sang Hoạt ảnh ở thanh trên."),
  _=>q("Return to Setup.","Trở lại Thiết lập.")},
 "parts"=>if phase==0{q("In Slots, hide one limb.","Trong Slot, ẩn một chi.")}else{q("Inspect the overlap, then restore visibility.","Xem phần chồng, rồi bật lại hiển thị.")},
 "smock"=>q("Open a Smock manifest. Select Assets to inspect the linked layers.","Mở manifest Smock rồi chọn Tài nguyên để xem các lớp liên kết."),
 "pivot"=>if guide{if phase==1{q("Undo the misplaced bone. Select Base and redraw from 1 to 2.","Hoàn tác xương sai vị trí. Chọn Base rồi vẽ lại từ 1 đến 2.")}else{q("Select Base. Press B and drag from 1 to 2.","Chọn Base. Nhấn B rồi kéo từ 1 đến 2.")}}else{q("Select a parent bone. Press B and draw a child at its joint.","Chọn xương cha. Nhấn B rồi vẽ xương con ở khớp.")},
 "parent"=>if guide{if phase==1{q("Undo the misplaced bone. Select Upper arm and redraw from 1 to 2.","Hoàn tác xương sai vị trí. Chọn Upper arm rồi vẽ lại từ 1 đến 2.")}else{q("Select Upper arm. Press B and drag from 1 to 2.","Chọn Upper arm. Nhấn B rồi kéo từ 1 đến 2.")}}else{q("Select the upper bone. Press B and draw its child.","Chọn xương trên. Nhấn B rồi vẽ xương con.")},
 "bind"=>q("In Slots, bind the upper and lower plates to their matching bones.","Trong Slot, gắn hai mảnh tay vào các xương tương ứng."),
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
 "finish"=>q("Inspect Setup, then scrub both ends of an animation.","Kiểm tra Thiết lập, rồi kéo qua hai đầu animation."),
 _=>""
}}
impl Course{
 pub fn new()->Self{
  let store=store::Store::open();
  let active=store.progress.last.as_ref().and_then(|id|lessons().iter().position(|l|l.id==id&&!store.progress.done.contains(l.id)));
  Self{page:active.map(Page::Lesson).unwrap_or(Page::Path),active,store,demo:Play::default(),details:false,show_demo:false,live:None,reviewed:false,reference:false}
 }
 fn done(&self,i:usize)->bool{self.store.progress.done.contains(lessons()[i].id)}
 fn open(&mut self,i:usize){
  self.page=Page::Lesson(i);
  if self.active!=Some(i){self.active=Some(i);self.live=None;self.reviewed=false;self.details=false;self.show_demo=false;self.demo=Play::default();}
  self.store.visit(lessons()[i].id,2);
 }
 fn toggle_details(&mut self){self.details=!self.details;if !self.details{self.pause()}}
 pub fn pause(&mut self){self.demo.playing=false}
 pub fn target_guide(&self)->Option<(glam::Vec2,glam::Vec2)>{if !self.reference&&matches!(self.page,Page::Lesson(_)){self.live.as_ref().and_then(live::Live::guide)}else{None}}
 pub fn active_focus(&self)->Option<Focus>{if !self.reference&&self.live.as_ref().is_some_and(|l|!l.passed){if let Page::Lesson(i)=self.page{return Some(live::focus(lessons()[i].id));}}None}
 pub fn reference_opened(&mut self){self.reference=true;self.pause();}
 pub fn reference_returned(&mut self,e:&Editor){self.reference=false;if let Some(l)=&mut self.live{l.rebind_doc(e);}}
 pub fn start_live(&mut self,e:&Editor,fixture:bool){self.reference=false;if let Page::Lesson(i)=self.page{self.live=Some(live::Live::new(e,lessons()[i].id,fixture));self.reviewed=false;self.store.visit(lessons()[i].id,2);}}
 pub fn project_changed(&mut self,e:&Editor){
  if let Page::Lesson(i)=self.page{if lessons()[i].id=="smock"{self.start_live(e,false);return}}
  self.live=None;self.reviewed=false;
 }
 fn observe(&mut self,e:&Editor){if self.reference{return}let Page::Lesson(i)=self.page else{return};if let Some(l)=&mut self.live{
  if !l.same_doc(e){self.live=None;self.reviewed=false;}else{l.update(e,lessons()[i].id);}
 }}
 fn menu(&mut self,ui:&mut Ui,i:usize,e:Option<&Editor>,action:&mut Option<Action>){
  let l=lessons()[i];let (starter,finished)=l.exercises();
  let r=icon(ui,icons::DOTS,false,26.,q("Practice options","Tùy chọn luyện tập"),"");
  popup(&r,218.,|ui|{
   if self.reference{if menu_row(ui,q("Return to practice","Trở lại bài luyện"),"",Some(icons::LEFT)).clicked(){ui.close();*action=Some(Action::ResumePractice)}return}
   if l.id!="smock"&&menu_row(ui,q("Open practice copy","Mở bản luyện tập"),"",Some(icons::FOLDER)).clicked(){ui.close();*action=Some(Action::Open(starter))}
   if !artist_lesson(l.id)&&!advanced::is_advanced(l.id)&&menu_row(ui,if self.live.is_some(){q("Restart current check","Kiểm tra lại dự án")}else{q("Use current project","Dùng dự án hiện tại")},"",Some(icons::UNDO)).clicked(){ui.close();if let Some(e)=e{self.start_live(e,false)}}
   if let Some(f)=finished{if menu_row(ui,q("Open reference copy","Mở bản tham khảo"),"",Some(icons::COPY)).clicked(){ui.close();*action=Some(Action::Reference(f))}}
  });
 }
 pub fn dock(&mut self,ui:&mut Ui,r:Rect,e:Option<&Editor>)->Option<Action>{
  if let Some(e)=e{self.observe(e)}
  let t=theme();let mut action=None;ui.painter().rect_filled(r,0.,t.panel);
  let top=Rect::from_min_max(r.min,pos2(r.right(),r.top()+37.));
  {let mut u=child(ui,"learn-dock-header",top.shrink2(vec2(6.,3.)));u.horizontal(|ui|{
   match self.page{
    Page::Path=>{ui.label(egui::RichText::new(q("Learn","Học")).font(bold(14.)));note(ui,&format!("{}/{}",self.store.progress.done.len(),lessons().len()));},
    Page::Lesson(i)=>{if ui.add_enabled_ui(!self.reference,|ui|icon(ui,icons::LEFT,false,26.,q("Lesson outline","Danh sách bài"),"")).inner.clicked(){self.page=Page::Path;self.pause();}
      ui.label(egui::RichText::new(format!("{:02}/{}",i+1,lessons().len())).font(font(13.)).color(t.dim));}
   }
   ui.with_layout(Layout::right_to_left(Align::Center),|ui|{
    if icon(ui,icons::X,false,26.,q("Hide lessons","Ẩn bài học"),"F2").clicked(){action=Some(Action::Close);self.pause()}
    if let Page::Lesson(i)=self.page{self.menu(ui,i,e,&mut action);}
   });
  });}
  ui.painter().hline(top.x_range(),top.bottom(),egui::Stroke::new(1.,t.line));
  let footer_h=if matches!(self.page,Page::Lesson(_)){45.}else{0.};
  let footer=Rect::from_min_max(pos2(r.left(),r.bottom()-footer_h),r.max);
  let body=Rect::from_min_max(pos2(r.left()+10.,top.bottom()+9.),pos2(r.right()-9.,footer.top()-5.));
  let mut u=child(ui,"learn-dock-content",body);
  let page=self.page;
  egui::ScrollArea::vertical().id_salt(("learn-dock-scroll",match page{Page::Path=>usize::MAX,Page::Lesson(i)=>i})).auto_shrink([false,false]).show(&mut u,|ui|{
   ui.set_width(body.width()-1.);
   match page{
    Page::Path=>self.path(ui),
    Page::Lesson(i)=>self.lesson(ui,i,e,&mut action),
   }
  });
  if let Page::Lesson(i)=self.page{
   ui.painter().hline(footer.x_range(),footer.top(),egui::Stroke::new(1.,t.line));
   let mut u=child(ui,"learn-dock-footer",footer.shrink2(vec2(7.,6.)));
   u.horizontal(|ui|{
    ui.add_enabled_ui(i>0&&!self.reference,|ui|{if icon(ui,icons::LEFT,false,26.,q("Previous lesson","Bài trước"),"").clicked(){self.open(i-1)}});
    ui.with_layout(Layout::right_to_left(Align::Center),|ui|{
     let ready=self.live.as_ref().is_some_and(|l|l.passed)&&self.reviewed;
     ui.add_enabled_ui(!self.reference&&(ready||self.done(i)),|ui|{
      if button(ui,if i+1<lessons().len(){q("Next lesson","Bài tiếp theo")}else{q("Finish","Hoàn thành")},true).clicked(){
       if ready{self.store.complete(lessons()[i].id);}
       if i+1<lessons().len(){self.open(i+1)}else{self.page=Page::Path;self.pause()}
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
    p.text(r.left_center()+vec2(4.,0.),Align2::LEFT_CENTER,format!("{:02}",i+1),font(11.),t.dim);
    p.galley(pos2(r.left()+25.,r.center().y-g.size().y*0.5),g,t.text);
    if done{icons::CHECK.paint(&p,r.right_center()-vec2(8.,0.),13.,false,t.good);}
    if tip(resp,l.name.s(),"").clicked(){self.open(i);}
   }
  }
 }
 fn lesson(&mut self,ui:&mut Ui,i:usize,e:Option<&Editor>,action:&mut Option<Action>){
  let l=lessons()[i];let t=theme();
  ui.add(egui::Label::new(egui::RichText::new(l.name.s()).font(bold(16.)).color(t.text)).wrap());
  if let Some(artist)=(if self.reference{l.exercises().1}else{Some(l.exercises().0)}).and_then(Exercise::artist_name).filter(|_|practice::PRIVATE_ART){
   note(ui,&format!("{artist} · Esoteric Software"));
   note(ui,q("Private noncommercial study","Bài tập riêng phi thương mại"));
  }
  ui.add_space(8.);
  if self.reference{
   note(ui,q("Reference copy · your practice is kept","Bản tham khảo · bài luyện được giữ"));
   ui.add_space(6.);if button(ui,q("Return to practice","Trở lại bài luyện"),true).clicked(){*action=Some(Action::ResumePractice)}
   return
  }
  let active=self.live.is_some();let passed=self.live.as_ref().is_some_and(|l|l.passed);
  if passed{
   ui.horizontal(|ui|{
    icons::CHECK.paint(ui.painter(),ui.cursor().min+vec2(8.,9.),14.,false,t.good);ui.add_space(18.);
    ui.label(egui::RichText::new(q("Verified in editor","Đã kiểm tra trong trình sửa")).font(bold(12.)).color(t.good));
   });
   ui.add_space(4.);ui.checkbox(&mut self.reviewed,l.review.s());
  }else{
   let phase=self.live.as_ref().map(|state|state.phase(l.id)).unwrap_or(0);
   let instruction=if l.id=="view"&&e.is_some_and(|e|matches!(&e.dialog,Some(Dialog::Animation))){q("Close New animation, then return to Setup.","Đóng hộp thoại Hoạt ảnh mới, rồi trở lại Thiết lập.")}else{cue(l.id,phase,self.target_guide().is_some(),self.live.as_ref().is_some_and(live::Live::mechanical_fixture))};
   ui.add(egui::Label::new(egui::RichText::new(instruction).font(font(14.)).color(t.text)).wrap());
   if !active{
    ui.add_space(8.);let (starter,_)=l.exercises();
    if prefer_current(l.id){
     if button(ui,q("Use current project","Dùng dự án hiện tại"),true).clicked(){if let Some(e)=e{self.start_live(e,false)}}
    }else if button(ui,q("Open practice copy","Mở bản luyện tập"),true).clicked(){*action=Some(Action::Open(starter))}
   }
  }
  ui.add_space(12.);
  if disclosure(ui,q("Details","Chi tiết"),self.details).clicked(){self.toggle_details();}
  if self.details{
   note(ui,l.goal.s());ui.add_space(4.);ui.label(l.watch.s());ui.add_space(4.);
   ui.label(l.editor.s());
   if l.id=="reuse"&&!practice::PRIVATE_ART{ui.hyperlink_to(q("Peasant · ruberboy (CC0 source)","Peasant · ruberboy (nguồn CC0)"),"https://opengameart.org/content/peasantanimated");}
   if matches!(l.id,"export"|"finish"|"view")||practice::PRIVATE_ART&&l.id=="walk"{
    let credit=q("Reference: Klea by Skadii · CC BY 4.0. Converted to Ply; original artwork unchanged.","Tham khảo: Klea của Skadii · CC BY 4.0. Chuyển sang Ply; hình gốc giữ nguyên.");
    note(ui,credit);ui.hyperlink_to("Skadii · original source","https://rigby2d.com/demos/#community-klea");ui.hyperlink_to(q("CC BY 4.0 license","Giấy phép CC BY 4.0"),"https://creativecommons.org/licenses/by/4.0/");
   }
   if let Some(artist)=l.exercises().0.artist_name().filter(|_|practice::PRIVATE_ART){
    let explanation=match artist{
     "Alien"|"Owl"=>q("Finished source motions contain baked reference keys; practice variants are separate, editable Ply exercises.","Clip gốc có key tham chiếu đã bake; bài tập là bản Ply riêng có thể chỉnh sửa."),
     "Goblins"|"Speedy"=>q("Source-authored sparse curves preserved; a few exact curve splits represent the source easing.","Giữ đường cong thưa gốc; chia chính xác một số đoạn để giữ easing."),
     "Mix-and-match"=>q("Original outfits and sparse blink; source constraints resolved in the setup pose, not live.","Trang phục và blink thưa gốc; ràng buộc gốc đã giải ở dáng nghỉ, không trực tiếp."),
     "Windmill"=>q("Sparse source blade and leaf tracks; live link is a separate Ply teaching constraint.","Track cánh và lá thưa gốc; liên kết trực tiếp là bài tập ràng buộc riêng của Ply."),
     _=>q("Original art with native Ply teaching controls.","Hình gốc cùng điều khiển luyện tập Ply.")
    };
    note(ui,explanation);note(ui,q("The original notice travels with new practice copies and exports. No commercial use.","Giấy phép gốc đi cùng bản luyện tập mới và tệp xuất. Không dùng thương mại."));
    let url=format!("https://github.com/EsotericSoftware/spine-runtimes/tree/4.2/examples/{}",artist.to_ascii_lowercase());
    ui.hyperlink_to(q("Original artwork and license","Hình gốc và giấy phép"),url);
   }
   note(ui,q("Practice copies use the usual unsaved-changes check.","Mở bản luyện tập có kiểm tra thay đổi chưa lưu."));
   if l.demo!=plan::Demo::Native&&disclosure(ui,q("Illustration","Minh họa"),self.show_demo).clicked(){self.show_demo=!self.show_demo;if !self.show_demo{self.pause()}}
   if self.show_demo&&l.demo!=plan::Demo::Native{
    let w=ui.available_width();let(r,_)=ui.allocate_exact_size(vec2(w,126.),Sense::hover());
    demo::picture(ui.painter(),r,l.demo,self.demo.value,self.demo.choice,false);
    note(ui,l.practice.s());ui.scope(|ui|{ui.spacing_mut().slider_width=72.;demo::controls(ui,l.demo,&mut self.demo,false);});
    if demo::passed(l.demo,&self.demo,l.id){note(ui,q("Illustration target reached","Đã đạt mục tiêu minh họa"));}
   }
  }
 }
}

#[cfg(test)]mod tests{
 use super::*;
 #[test]fn details_and_outline_preserve_observation(){
  let mut c=Course{page:Page::Lesson(3),active:Some(3),store:store::Store::at(None),demo:Play::default(),details:false,show_demo:false,
   live:Some(live::Live::completed_for_test()),reviewed:true,reference:false};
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
 #[test]fn lessons_draw_at_two_widths_both_themes_and_languages(){
  for (size,dark,vi) in [(vec2(218.,516.),false,true),(vec2(230.,806.),true,false),(vec2(218.,516.),true,false),(vec2(230.,806.),false,true)]{
   let ctx=egui::Context::default();super::super::theme::setup(&ctx,dark);super::super::i18n::set_vi(vi);
   let frame=Rect::from_min_size(pos2(0.,0.),size);
   let mut c=Course{page:Page::Path,active:None,store:store::Store::at(None),demo:Play::default(),details:false,show_demo:false,live:None,reviewed:false,reference:false};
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
