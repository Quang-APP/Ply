//! The course: chapters of short lessons in the real editor, each with small figures that move, one step at a time.
pub(super) mod cast;
mod more_plan;
pub(super) mod pip_plan;
pub(super) mod pip;
mod store;
use super::{editor::{Editor,Tree},icons,theme::*,widgets::*};
use egui::{Align,Align2,Layout,Rect,Sense,Ui,vec2,pos2};
use more_plan::CHAPTERS;
use pip_plan::{Ask,LESSONS,chapter};
use ply::{document::Project,model::{Id,Result}};

/// The same words in English and in Vietnamese.
#[derive(Clone,Copy,Debug)]pub struct Text(pub &'static str,pub &'static str);
impl Text{pub fn s(self)->&'static str{if super::i18n::vi(){self.1}else{self.0}}}
/// The part of the window a step takes place in.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum Focus{Canvas,Inspector,Timeline,Header}
/// Something in the open file that a button of the lesson can choose.
#[derive(Clone,Debug,PartialEq)]pub enum Locate{Bone(Id),Slot(Id),Picture(Id),Skin(Id),Rule(Id),Tree(Tree)}
/// A file the course opens.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum File{Start(usize),Finished(cast::Cast)}
impl File{
 pub fn project(self)->Result<Project>{match self{Self::Start(i)=>pip::start(i),Self::Finished(c)=>Ok(cast::book(c).project.clone())}}
 /// Where the figure goes in this lesson, when that is more than where it stands.
 pub fn room(self)->Option<[f32;4]>{let Self::Start(i)=self else{return None};Some(match LESSONS[i].id{"slime-hop"|"slime-net"=>[60.,10.,580.,610.],"slime-spikes"=>[60.,120.,580.,610.],"trick-portal"=>[-110.,-25.,890.,790.],"own-cut"=>[120.,-130.,520.,740.],_=>return None})}
 /// Made for one lesson and not meant to be kept.
 pub fn passing(self)->bool{match self{Self::Start(i)=>chapter(i).0>0,Self::Finished(_)=>true}}
}
/// The finished Pip, for a window without a file of its own.
pub fn demo()->Project{let mut p=cast::book(cast::Cast::Pip).project.clone();p.name="Pip".into();p}

#[derive(Clone,Debug)]
pub enum Action { Close, Open(File), Locate(Locate),
 /// To this clip and time.
 Go(&'static str,f32),
 Setup, Mixer,
 /// Do this step of the lesson for the learner.
 Do(Ask,cast::Cast),
 /// A step is done: what was chosen for it is let go.
 StepDone }
#[derive(Clone,Copy,PartialEq,Eq)]
enum Page { Path, Lesson(usize) }
pub struct Course{
 page:Page,store:store::Store,pip:Option<pip::Session>,stage:pip::Stage,
 /// The chapter that stands open in the list.
 open:Option<usize>,follow:bool,
 /// When the last letter was typed.
 typed:f64,
}
fn q(en:&'static str,vi:&'static str)->&'static str{Text(en,vi).s()}
fn words(ui:&mut Ui,s:&str,size:f32,c:egui::Color32){ui.add(egui::Label::new(egui::RichText::new(s).font(font(size)).color(c)).wrap());}
impl Course{
 pub fn new()->Self{Self::with(store::Store::open())}
 fn with(store:store::Store)->Self{
  let last=store.progress.last.as_deref().and_then(pip::index);
  let mut c=Self{page:last.map_or(Page::Path,Page::Lesson),store,pip:None,stage:Default::default(),open:None,follow:false,typed:-9.};
  c.open=c.next().map(|i|chapter(i).0);c
 }
 #[cfg(test)]pub(super) fn qa(i:usize)->Self{let mut c=Self::with(store::Store::at(None));c.page=Page::Lesson(i);c}
 fn has(&self,i:usize)->bool{self.store.progress.done.contains(LESSONS[i].id)}
 /// The first lesson that is not done yet.
 fn next(&self)->Option<usize>{(0..LESSONS.len()).find(|&i|!self.has(i))}
 pub fn marks(&self,e:&Editor)->Option<pip::Marks>{self.pip.as_ref().and_then(|p|p.marks(e))}
 pub fn active_focus(&self)->Option<Focus>{if matches!(self.page,Page::Lesson(_)){self.pip.as_ref().and_then(pip::Session::focus)}else{None}}
 pub fn start(&mut self,e:&Editor){if let Page::Lesson(i)=self.page{self.pip=Some(pip::Session::new(e,i));self.store.visit(LESSONS[i].id,0);}}
 /// Another file is open now.
 pub fn project_changed(&mut self,e:&Editor){
  // One lesson is about exactly that: a drawing that arrives.
  if let (Page::Lesson(i),Some(p))=(self.page,&self.pip){if pip::own_file(i)&&!p.done{self.start(e);return}}
  self.pip=None;
 }
 fn observe(&mut self,e:&Editor){if let (Page::Lesson(_),Some(p))=(self.page,&mut self.pip){if !p.same_doc(e){self.project_changed(e);}else{p.update(e);if p.done{let id=p.plan().id;self.store.complete(id);}}}}
 pub fn dock(&mut self,ui:&mut Ui,r:Rect,e:Option<&Editor>)->Option<Action>{
  let at=|c:&Self|c.pip.as_ref().map(|p|(p.step,p.done));
  // Half a number can already be a right answer: wait until the typing pauses.
  let now=ui.input(|i|{if i.events.iter().any(|e|matches!(e,egui::Event::Text(_))){self.typed=i.time;}i.time});
  let wait=if ui.input(|i|i.key_pressed(egui::Key::Enter)||i.pointer.any_pressed()){0.}else{0.8-(now-self.typed)};
  let before=at(self);if let Some(e)=e{if wait<=0.||!ui.ctx().egui_wants_keyboard_input(){self.observe(e)}else{ui.ctx().request_repaint_after(std::time::Duration::from_secs_f64(wait));}}
  let moved=before.is_some()&&at(self).is_some()&&at(self)!=before;
  // The name is typed and right: the next key press is a command again, not a letter.
  if moved{ui.ctx().memory_mut(|m|m.stop_text_input());self.follow=true;}
  let t=theme();let mut action=moved.then_some(Action::StepDone);ui.painter().rect_filled(r,0.,t.panel);
  let top=Rect::from_min_max(r.min,pos2(r.right(),r.top()+37.));
  {let mut u=child(ui,"learn-dock-header",top.shrink2(vec2(6.,3.)));u.horizontal(|ui|{
   match self.page{
    Page::Path=>{ui.add_space(4.);ui.label(egui::RichText::new(q("Learn","Học")).font(bold(14.)));},
    Page::Lesson(i)=>{if icon(ui,icons::LEFT,false,26.,q("All lessons","Danh sách bài"),"").clicked(){self.page=Page::Path;self.open=Some(chapter(i).0);}
     let (c,k)=chapter(i);ui.label(egui::RichText::new(format!("{} {}/{}",q("Lesson","Bài"),k+1,CHAPTERS[c].lessons.len())).font(font(13.)).color(t.dim)).on_hover_text(CHAPTERS[c].name.s());}
   }
   ui.with_layout(Layout::right_to_left(Align::Center),|ui|{
    if icon(ui,icons::X,false,26.,q("Hide lessons","Ẩn bài học"),"F2").clicked(){action=Some(Action::Close)}
    if let Page::Lesson(i)=self.page{self.menu(ui,i,&mut action);}
   });
  });}
  ui.painter().hline(top.x_range(),top.bottom(),egui::Stroke::new(1.,t.line));
  let footer=Rect::from_min_max(pos2(r.left(),r.bottom()-if matches!(self.page,Page::Lesson(_)){45.}else{0.}),r.max);
  let body=Rect::from_min_max(pos2(r.left()+10.,top.bottom()+9.),pos2(r.right()-9.,footer.top()-5.));
  let mut u=child(ui,"learn-dock-content",body);let page=self.page;
  egui::ScrollArea::vertical().id_salt(("learn-dock-scroll",match page{Page::Path=>usize::MAX,Page::Lesson(i)=>i})).auto_shrink([false,false]).show(&mut u,|ui|{
   ui.set_width(body.width()-1.);
   match page{Page::Path=>self.path(ui),Page::Lesson(i)=>self.lesson(ui,i,e,&mut action)}
  });
  if let Page::Lesson(i)=self.page{self.footer(ui,footer,i);}
  action
 }
 /// The pose the learner works towards, for the canvas.
 pub fn ghost(&mut self,ctx:&egui::Context,e:&Editor)->Option<pip::Ghost>{
  if !matches!(self.page,Page::Lesson(_)){return None}
  self.stage.ghost(ctx,self.pip.as_ref()?,e)
 }
 /// The chapters, each with a figure that shows what it is about. One stands open.
 fn path(&mut self,ui:&mut Ui){
  let t=theme();ui.spacing_mut().item_spacing.y=0.;
  if self.store.warning{note(ui,q("Progress could not be saved","Không lưu được tiến bộ"));ui.add_space(6.);}
  let calm=ui.style().animation_time==0.;let next=self.next();
  let done=(0..LESSONS.len()).filter(|&i|self.has(i)).count();
  // What comes next, one press away.
  if let Some(i)=next{
   let w=ui.available_width();let g=ui.painter().layout(LESSONS[i].name.s().into(),bold(14.),t.on_text,(w-62.).max(60.));
   let (r,resp)=ui.allocate_exact_size(vec2(w,g.size().y+33.),Sense::click());
   ui.painter().rect_filled(r,12.,if resp.hovered()||resp.has_focus(){t.on.gamma_multiply(0.88)}else{t.on});
   ui.painter().text(r.min+vec2(14.,9.),Align2::LEFT_TOP,if done==0{q("Start here","Bắt đầu từ đây")}else{q("Go on","Học tiếp")},font(11.5),t.on_text.gamma_multiply(0.75));
   let h=g.size().y;ui.painter().galley(pos2(r.left()+14.,r.bottom()-9.-h),g,t.on_text);icons::RIGHT.paint(ui.painter(),r.right_center()-vec2(20.,0.),16.,false,t.on_text);
   resp.widget_info(||egui::WidgetInfo::labeled(egui::Role::Button,true,LESSONS[i].name.s()));
   if resp.on_hover_text(LESSONS[i].goal.s()).clicked(){self.go(i);}
   ui.add_space(12.);
  }
  let mut first=0;
  for (c,ch) in CHAPTERS.iter().enumerate(){
   let n=ch.lessons.len();let have=(first..first+n).filter(|&i|self.has(i)).count();let open=self.open==Some(c);
   let w=ui.available_width();let (card,resp)=ui.allocate_exact_size(vec2(w,84.),Sense::click());
   if ui.is_rect_visible(card){
    let p=ui.painter().clone();if open||resp.hovered()||resp.has_focus(){p.rect_filled(card,12.,if open{t.raised.gamma_multiply(0.6)}else{t.hover});}
    let pic=Rect::from_min_size(card.min+vec2(6.,6.),vec2(72.,72.));self.stage.portrait(ui,pic,usize::MAX-1-c,&ch.face,calm);
    let left=pic.right()+11.;let wide=(card.right()-left-8.).max(40.);
    let name=p.layout(ch.name.s().into(),bold(13.5),t.text,wide);let line=p.layout(ch.line.s().into(),font(11.5),t.dim,wide);
    let tall=name.size().y+line.size().y+17.;let y=card.center().y-tall*0.5;let ny=name.size().y;let ly=line.size().y;
    p.galley(pos2(left,y),name,t.text);p.galley(pos2(left,y+ny+1.),line,t.dim);
    // One dash for every lesson.
    let y=y+ny+ly+11.;let label=p.layout_no_wrap(format!("{have}/{n}"),font(11.),if have==n{t.good}else{t.dim});let room=wide-label.size().x-8.;let gap=3.;let d=((room-gap*(n-1)as f32)/n as f32).min(34.);
    for k in 0..n{p.rect_filled(Rect::from_min_size(pos2(left+k as f32*(d+gap),y),vec2(d,3.5)),2.,if self.has(first+k){t.good}else{t.line});}
    p.galley(pos2(card.right()-8.-label.size().x,y+1.75-label.size().y*0.5),label,t.dim);
   }
   resp.widget_info(||egui::WidgetInfo::labeled(egui::Role::Button,true,ch.name.s()));
   if resp.clicked(){self.open=if open{None}else{Some(c)};}
   if open{ui.add_space(3.);for (k,l) in ch.lessons.iter().enumerate(){if self.row(ui,k,l,self.has(first+k),next==Some(first+k)){self.go(first+k);}}ui.add_space(4.);}
   ui.add_space(5.);first+=n;
  }
  if next.is_none(){ui.add_space(6.);egui::Frame::new().fill(t.good.gamma_multiply(0.16)).corner_radius(11).inner_margin(egui::Margin::symmetric(11,10)).show(ui,|ui|{ui.set_width(ui.available_width());words(ui,q("All lessons are done. Now make someone of your own.","Bạn đã học hết mọi bài. Giờ hãy làm một nhân vật của riêng bạn."),13.5,t.text);});}
 }
 fn row(&self,ui:&mut Ui,k:usize,l:&pip_plan::Lesson,on:bool,now:bool)->bool{
  let t=theme();let w=ui.available_width();
  let g=ui.painter().layout(l.name.s().into(),if now{bold(13.5)}else{font(13.5)},t.text,(w-58.).max(60.));
  let (r,resp)=ui.allocate_exact_size(vec2(w,(g.size().y+15.).max(34.)),Sense::click());
  if resp.hovered()||resp.has_focus(){ui.painter().rect_filled(r,9.,t.hover);}
  let c=r.left_center()+vec2(24.,0.);
  if on{ui.painter().circle_filled(c,10.5,t.good.gamma_multiply(0.2));icons::CHECK.paint(ui.painter(),c,13.,false,t.good);}
  else{if now{ui.painter().circle_filled(c,10.5,t.on);}else{ui.painter().circle_stroke(c,10.5,egui::Stroke::new(1.2,t.line));}ui.painter().text(c,Align2::CENTER_CENTER,k+1,bold(11.5),if now{t.on_text}else{t.dim});}
  ui.painter().galley(pos2(r.left()+43.,r.center().y-g.size().y*0.5),g,t.text);
  resp.widget_info(||egui::WidgetInfo::labeled(egui::Role::Button,true,l.name.s()));
  resp.on_hover_text(l.goal.s()).clicked()
 }
 fn go(&mut self,i:usize){if self.page!=Page::Lesson(i){self.page=Page::Lesson(i);self.pip=None;}self.store.visit(LESSONS[i].id,0);}
 fn menu(&mut self,ui:&mut Ui,i:usize,action:&mut Option<Action>){
  let r=icon(ui,icons::DOTS,false,26.,q("More","Thêm"),"");
  popup(&r,250.,|ui|{
   if !pip::own_file(i)&&menu_row(ui,q("Start this lesson again","Làm lại bài này từ đầu"),"",Some(icons::UNDO)).clicked(){ui.close();*action=Some(Action::Open(File::Start(i)));}
   if menu_row(ui,q("Open the finished one","Mở bản đã làm xong"),"",Some(icons::EYE)).clicked(){ui.close();self.pip=None;*action=Some(Action::Open(File::Finished(pip::finished(i))));}
  });
 }
 fn footer(&mut self,ui:&mut Ui,footer:Rect,i:usize){
  let t=theme();ui.painter().hline(footer.x_range(),footer.top(),egui::Stroke::new(1.,t.line));
  let done=self.pip.as_ref().is_some_and(|p|p.done)||self.has(i);
  let mut u=child(ui,"learn-dock-footer",footer.shrink2(vec2(7.,6.)));
  u.horizontal(|ui|{
   ui.add_enabled_ui(i>0,|ui|if icon(ui,icons::LEFT,false,26.,q("Previous lesson","Bài trước"),"").clicked(){self.go(i-1);});
   ui.with_layout(Layout::right_to_left(Align::Center),|ui|{
    let last=i+1==LESSONS.len();
    if button(ui,if last{q("All lessons","Danh sách bài")}else if done{q("Next lesson","Bài tiếp theo")}else{q("Skip for now","Để sau")},done).clicked(){if last{self.page=Page::Path;self.open=None;}else{self.go(i+1);}}
   });
  });
 }
 fn lesson(&mut self,ui:&mut Ui,i:usize,e:Option<&Editor>,action:&mut Option<Action>){
  let t=theme();let l=LESSONS[i];
  ui.add(egui::Label::new(egui::RichText::new(l.name.s()).font(bold(17.)).color(t.text)).wrap());ui.add_space(3.);
  words(ui,l.goal.s(),13.,t.dim);ui.add_space(8.);
  let calm=ui.style().animation_time==0.;self.stage.show(ui,i,l.shows,calm);
  if !l.shows.is_empty(){ui.add_space(8.);}
  let Some(s)=&mut self.pip else{
   words(ui,l.idea.s(),13.,t.text);ui.add_space(12.);
   let (c,_)=chapter(i);let mine=e.is_some_and(|e|pip::fits(e,i));
   if pip::own_file(i){if button(ui,q("Start the lesson","Bắt đầu bài học"),true).clicked(){if let Some(e)=e{self.start(e);}}return}
   if mine{if button(ui,q("Go on with your Pip","Làm tiếp với Pip của bạn"),true).clicked(){if let Some(e)=e{self.start(e);}return}ui.add_space(5.);}
   if button(ui,if i==0{q("Open Pip","Mở Pip")}else if mine{q("Start from a ready-made Pip","Dùng Pip đã làm sẵn tới đây")}else{q("Start the lesson","Bắt đầu bài học")},!mine).clicked(){*action=Some(Action::Open(File::Start(i)));}
   if c>0{ui.add_space(6.);note(ui,q("This opens a practice file. Your own pip.ply is not touched.","Nút này mở một file luyện tập. File pip.ply của bạn không bị đụng tới."));}
   else if i>1&&!mine{ui.add_space(6.);note(ui,q("You get a Pip with everything from the lessons before. To go on with your own, open your pip.ply first.","Bạn sẽ có một Pip đã làm xong các bài trước. Muốn làm tiếp trên Pip của bạn, hãy mở pip.ply trước."));}
   return
  };
  // The steps: done ones small, the one at hand open, the rest by name.
  for (k,st) in l.steps.iter().enumerate(){
   let past=k<s.step||s.done;let now=k==s.step&&!s.done;
   if !now{
    let g=ui.painter().layout(st.name.s().into(),font(13.),t.dim,(ui.available_width()-28.).max(60.));
    let(r,_)=ui.allocate_exact_size(vec2(ui.available_width(),(g.size().y+7.).max(23.)),Sense::hover());let c=pos2(r.left()+9.,r.center().y);
    if past{icons::CHECK.paint(ui.painter(),c,13.,false,t.good);}else{ui.painter().circle_stroke(c,4.,egui::Stroke::new(1.3,t.line));}
    ui.painter().galley(pos2(r.left()+24.,r.center().y-g.size().y*0.5),g,t.dim);continue
   }
   ui.add_space(4.);
   let card=egui::Frame::new().fill(t.panel.lerp_to_gamma(t.raised,0.45)).stroke(egui::Stroke::new(1.,t.line)).corner_radius(11).inner_margin(egui::Margin::symmetric(11,10)).show(ui,|ui|{
    ui.set_width(ui.available_width());ui.spacing_mut().item_spacing.y=6.;
    ui.add(egui::Label::new(egui::RichText::new(st.name.s()).font(bold(14.5)).color(t.text)).wrap());
    words(ui,st.act.s(),13.5,t.text);
    if let Some(n)=&s.note{egui::Frame::new().fill(t.on.gamma_multiply(0.16)).corner_radius(8).inner_margin(egui::Margin::symmetric(9,7)).show(ui,|ui|{ui.set_width(ui.available_width());words(ui,n,13.,t.text);});}
    ui.horizontal_wrapped(|ui|{ui.spacing_mut().item_spacing=vec2(6.,6.);
     if let Some(e)=e{
      if pip::at_rest(st.ask)&&e.mode!=super::editor::Mode::Setup{if button(ui,q("Setup","Thiết lập"),true).clicked(){*action=Some(Action::Setup);}}
      if pip::in_mixer(st.ask)&&!e.mix_open{if button(ui,q("Open the mixer","Mở bộ phối"),true).clicked(){*action=Some(Action::Mixer);}}
      if let Some((c,at))=s.away(e){let go=if pip::anytime(st.ask){format!("{} {c}",q("Open","Mở"))}else if matches!(st.ask,Ask::Paste(..)){String::new()}else{format!("{} {at:.2} s",q("Go to","Tới"))};
       if !go.is_empty()&&button(ui,&go,true).clicked(){*action=Some(Action::Go(c,at));}}
      // Copying needs two places: one button for each.
      if let Ask::Paste(c,from,to,_)=st.ask{for at in [from,to]{let here=e.current_animation().is_some_and(|a|a.name==c)&&(e.time-at).abs()<0.02;if ui.add_enabled_ui(!here,|ui|button(ui,&format!("{at:.2} s"),false)).inner.on_hover_text(q("Go there","Tới đó")).clicked(){*action=Some(Action::Go(c,at));}}}
      if let Some(loc)=s.meant(e){if button(ui,q("Select it","Chọn giúp mình"),false).clicked(){*action=Some(Action::Locate(loc));}}
     }
     if pip::can_solve(st.ask)&&button(ui,q("Do it for me","Làm giúp mình"),false).clicked(){*action=Some(Action::Do(st.ask,l.cast));}
     if matches!(st.ask,Ask::Script){
      if button(ui,q("Copy the script","Chép script"),false).clicked(){ui.ctx().copy_text(pip::script());}
      if button(ui,q("He runs!","Pip chạy rồi!"),true).clicked(){s.confirmed=true;}
     }
    });
    if matches!(st.ask,Ask::Script){egui::Frame::new().fill(t.panel).corner_radius(8).inner_margin(8).show(ui,|ui|{egui::ScrollArea::both().id_salt("pip-script").max_height(190.).show(ui,|ui|{ui.add(egui::Label::new(egui::RichText::new(pip::script()).font(egui::FontId::monospace(11.)).color(t.text)).selectable(true).wrap_mode(egui::TextWrapMode::Extend));});});}
    words(ui,st.why.s(),12.5,t.dim);
   });if std::mem::take(&mut self.follow){card.response.scroll_to_me(Some(Align::Center));}
   ui.add_space(4.);
  }
  if s.done{
   ui.add_space(8.);egui::Frame::new().fill(t.good.gamma_multiply(0.16)).corner_radius(11).inner_margin(egui::Margin::symmetric(11,10)).show(ui,|ui|{ui.set_width(ui.available_width());
    ui.add(egui::Label::new(egui::RichText::new(q("Done","Xong")).font(bold(14.5)).color(t.text)).wrap());words(ui,l.end.s(),13.5,t.text);});
   if i>0&&chapter(i)==(0,i)&&i+1<CHAPTERS[0].lessons.len()&&e.is_some_and(|e|!e.course_saved()){ui.add_space(5.);note(ui,q("Press Ctrl+S to keep this Pip.","Nhấn Ctrl+S để giữ lại Pip này."));}
  }
 }
}

#[cfg(test)]mod tests{
 use super::*;
 #[test]fn every_page_draws_at_two_widths_both_themes_and_languages(){
  for (size,dark,vi) in [(vec2(218.,516.),false,true),(vec2(360.,806.),true,false)]{
   let ctx=egui::Context::default();super::super::theme::setup(&ctx,dark);super::super::i18n::set_vi(vi);
   let frame=Rect::from_min_size(pos2(0.,0.),size);
   for page in [None].into_iter().chain((0..LESSONS.len()).map(Some)){
    for open in 0..if page.is_none(){CHAPTERS.len()}else{1}{
     let mut c=Course::qa(0);c.page=page.map_or(Page::Path,Page::Lesson);c.open=Some(open);
     for _ in 0..2{
      let mut out=ctx.run_ui(egui::RawInput{screen_rect:Some(frame),..Default::default()},|ui|{let _=c.dock(ui,frame,None);});
      // Tessellate geometry without a renderer; explicitly discard texture uploads.
      out.textures_delta.clear();assert!(!out.shapes.is_empty());
      for p in ctx.tessellate(out.shapes,out.pixels_per_point){if let egui::epaint::Primitive::Mesh(m)=p.primitive{assert!(m.vertices.iter().all(|v|v.pos.x.is_finite()&&v.pos.y.is_finite()));}}
     }
    }
   }
  }
  super::super::i18n::set_vi(false);
 }
 #[test]fn lessons_keep_their_order_and_their_old_names(){
  let first=["pip-meet","pip-bones","pip-idle","pip-sway","pip-walk","pip-walk2","pip-run"];
  for (i,id) in first.iter().enumerate(){assert_eq!(LESSONS[i].id,*id);assert_eq!(chapter(i),(0,i));}
  assert_eq!(chapter(10),(1,0));assert_eq!(LESSONS.len(),CHAPTERS.iter().map(|c|c.lessons.len()).sum::<usize>());
 }
}
