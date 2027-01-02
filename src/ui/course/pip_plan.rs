//! What the lessons with Pip say and ask for. How a step is checked, shown and done for the learner is in pip.rs.
use super::{cast::Cast, more_plan, Text};
use std::sync::LazyLock;

/// What a step asks for. Times are in seconds; poses are those of the finished Pip.
#[derive(Clone, Copy, Debug)]
pub enum Ask {
    Play(&'static str),
    Scrub(&'static str, f32, f32),
    Pull,
    Undo,
    Setup,
    Bone(&'static str),
    Tie(&'static str),
    Save,
    Clip(&'static str, f32, bool),
    /// The chest goes up a little, and not a lot.
    Breath,
    /// These bones turn away from rest by so many degrees, all to one side or each to its own.
    Turn(&'static str, f32, &'static [&'static str], f32, f32),
    /// The pose at the second time is the one at the first; `true`: with near and far swapped.
    Paste(&'static str, f32, f32, bool),
    Speed(&'static str, Option<f32>, ply::clips::Speed),
    /// The key of this bone that stood at the first time now comes later.
    Late(&'static str, &'static str, f32),
    Sway(&'static str),
    Hips(&'static str, f32),
    Pose(&'static str, f32, &'static [&'static str]),
    Event(&'static str, &'static str, f32),
    Godot,
    /// Outside Ply; the learner says when it works.
    Script,
    /// From this moment the slot shows another picture.
    Swap(&'static str, &'static str, f32, &'static str),
    /// How much of a slot can be seen at a time, from 0 to 1.
    Fade(&'static str, &'static str, f32, f32, f32),
    Place(&'static str, f32, &'static str),
    Size(&'static str, f32, &'static str),
    /// The X of a bone that stands for a number.
    Value(&'static str, f32, &'static str),
    Copy(&'static str, &'static str),
    Long(&'static str, f32),
    /// Chest and head hang, all the way through.
    Bow(&'static str),
    Net(&'static str), Soft(&'static str), Face(&'static str),
    /// Points of the net pulled out, or all back in place.
    Dent(&'static str, f32, bool),
    Under(&'static str, &'static str),
    Reach(&'static str, &'static str, &'static str),
    /// This skin is on.
    On(&'static str),
    Wear(&'static str, &'static str, &'static str),
    Follow(&'static str, f32),
    Drive(&'static str),
    Window(&'static str, &'static str, &'static str),
    Frame,
    NewMix(f32),
    Layer(usize, &'static str),
    When(usize, f32, f32),
    Soften(usize, f32),
    Mask(usize, &'static str),
    Steer(usize, bool),
    Between(usize, &'static str),
    PlayMix,
    Look(&'static str, &'static str),
    Legs, Tied, Wag,
    /// Something turns at this moment.
    Any(&'static str, f32),
    Drawn, Newest,
    /// Saved as a GIF (0) or as sheets (1).
    Film(u8),
}
pub struct Step { pub ask: Ask, pub name: Text, pub act: Text, pub why: Text }
/// One small figure that moves in the lesson. `bend` spoils or changes the clip to show a point.
pub struct Show { pub cast: Cast, pub clip: &'static str, pub bend: Bend, pub good: Option<bool>, pub say: Text, /// Seen from close: the middle, how much of it from top to bottom, and the lowest line.
    pub view: Option<[f32; 3]> }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bend { No, Bellows, Stiff, Skate, Wooden, Grounded, NoCrouch, NoWind, /// Never blinks.
    Stare, NoLight, /// The blow takes its time.
    Lazy, /// Keeps its shape.
    Stone, /// Only the bones move.
    Bones }
pub struct Lesson { pub id: &'static str, pub cast: Cast, pub name: Text, pub goal: Text, pub idea: Text, pub shows: &'static [Show], pub steps: &'static [Step], pub end: Text }
pub struct Chapter { pub name: Text, pub line: Text, pub face: Show, pub lessons: &'static [Lesson] }
/// All lessons in the order they are learned.
pub static LESSONS: LazyLock<Vec<&'static Lesson>> = LazyLock::new(|| more_plan::CHAPTERS.iter().flat_map(|c| c.lessons).collect());
/// The chapter of a lesson, and its place in it.
pub fn chapter(lesson: usize) -> (usize, usize) {
    let mut i = lesson;
    for (k, c) in more_plan::CHAPTERS.iter().enumerate() { if i < c.lessons.len() { return (k, i); } i -= c.lessons.len(); }
    (0, 0)
}

pub const LEGS: &[&str] = &["Upper leg near", "Lower leg near", "Foot near", "Upper leg far", "Lower leg far", "Foot far"];
pub const TOP: &[&str] = &["Chest", "Head", "Upper arm near", "Lower arm near", "Upper arm far", "Lower arm far", "Staff"];
pub const ALL: &[&str] = &["Chest", "Head", "Upper leg near", "Lower leg near", "Foot near", "Upper leg far", "Lower leg far", "Foot far", "Upper arm near", "Lower arm near", "Upper arm far", "Lower arm far", "Staff"];
pub(super) const fn t(en: &'static str, vi: &'static str) -> Text { Text(en, vi) }
pub(super) const fn s(ask: Ask, name: Text, act: Text, why: Text) -> Step { Step { ask, name, act, why } }
use ply::clips::Speed;
use Ask::*;

/// The words for a part of Pip, as they read in a sentence.
pub fn part(name: &str) -> Text {
    match name {
        "Hips" => t("the hips", "hông"), "Chest" => t("the chest", "ngực"), "Head" => t("the head", "đầu"), "Staff" => t("the staff", "cây gậy"),
        "Hat" => t("the hat tip", "chóp mũ"), "Scarf" => t("the scarf", "khăn quàng"),
        "Upper arm near" => t("the near upper arm", "bắp tay gần"), "Lower arm near" => t("the near forearm", "cẳng tay gần"),
        "Upper arm far" => t("the far upper arm", "bắp tay xa"), "Lower arm far" => t("the far forearm", "cẳng tay xa"),
        "Upper leg near" => t("the near thigh", "đùi gần"), "Lower leg near" => t("the near shin", "cẳng chân gần"), "Foot near" => t("the near foot", "bàn chân gần"),
        "Upper leg far" => t("the far thigh", "đùi xa"), "Lower leg far" => t("the far shin", "cẳng chân xa"), "Foot far" => t("the far foot", "bàn chân xa"),
        "Slime" => t("the slime", "slime"), "Pull 1" => t("Pull 1", "Pull 1"), "Pull 2" => t("Pull 2", "Pull 2"), "Pull 3" => t("Pull 3", "Pull 3"),
        "Upper front leg L" => t("the near front leg", "chân trước bên gần"), "Lower front leg L" => t("the lower part of the near front leg", "nửa dưới chân trước bên gần"),
        "Upper front leg R" => t("the far front leg", "chân trước bên xa"), "Lower front leg R" => t("the lower part of the far front leg", "nửa dưới chân trước bên xa"),
        "Upper back leg L" => t("the near back leg", "chân sau bên gần"), "Lower back leg L" => t("the lower part of the near back leg", "nửa dưới chân sau bên gần"),
        "Upper back leg R" => t("the far back leg", "chân sau bên xa"), "Lower back leg R" => t("the lower part of the far back leg", "nửa dưới chân sau bên xa"),
        _ => t("this part", "phần này"),
    }
}

pub const PIP: &[Lesson] = &[
    Lesson {
        cast: Cast::Pip,
        id: "pip-meet", name: t("Meet Pip", "Làm quen với Pip"),
        goal: t("Look at the finished Pip, so you know where you are going.", "Xem Pip đã làm xong, để biết mình sẽ đi tới đâu."),
        idea: t("In this course you bring one little wizard to life: he will breathe, walk, run, jump, swing his staff, and end up in your Godot game. This is the Pip you will have at the end.",
            "Trong khóa này bạn làm cho một cậu phù thủy nhỏ sống dậy: biết thở, đi, chạy, nhảy, vung gậy, rồi vào game Godot của bạn. Đây là Pip mà bạn sẽ có ở cuối khóa."),
        shows: &[Show { view: None, cast: Cast::Pip, clip: "Walk", bend: Bend::No, good: None, say: t("Walk", "Đi") }, Show { view: None, cast: Cast::Pip, clip: "Attack", bend: Bend::No, good: None, say: t("Attack", "Đánh") }],
        steps: &[
            s(Play("Idle"), t("Let him breathe", "Cho Pip thở"), t("Press Space and watch him for a few breaths. Space again stops him.", "Nhấn Space và nhìn Pip thở vài nhịp. Nhấn Space lần nữa để dừng."),
                t("Watch the chest, then the head, then the hat tip: they do not move at the same moment. That small delay is what makes a drawing look alive.", "Nhìn ngực, rồi đầu, rồi chóp mũ: chúng không nhúc nhích cùng một lúc. Chính chút trễ đó làm hình vẽ trông như sống.")),
            s(Scrub("Attack", 0.18, 0.32), t("Find the big wind-up", "Tìm lúc lấy đà"), t("Under the canvas open the list that says Idle and choose Attack. Now drag slowly along the numbers above the keys, until the staff is as far back as it goes.", "Dưới vùng vẽ, mở danh sách đang ghi Idle và chọn Attack. Rồi kéo chậm trên hàng số phía trên các key, tới khi cây gậy ra sau xa nhất."),
                t("Before he hits, he goes the other way first. Without this the eye misses the hit. The numbers you drag along are frames: 30 of them make a second.", "Trước khi đánh, Pip đi ngược lại đã. Thiếu đoạn này, mắt người xem không kịp thấy cú đánh. Các con số bạn kéo qua là khung hình: 30 khung là một giây.")),
            s(Scrub("Walk", 0.34, 0.46), t("Find the widest step", "Tìm bước rộng nhất"), t("Choose Walk in the same list. Drag along the numbers to the middle of the clip, where the legs are spread the most.", "Chọn Walk trong danh sách đó. Kéo trên hàng số tới giữa clip, chỗ hai chân dang rộng nhất."),
                t("This pose is called contact: one heel has just touched the ground. Every walk starts from it.", "Dáng này gọi là contact (chạm đất): một gót chân vừa chạm đất. Mọi dáng đi đều bắt đầu từ nó.")),
            s(Pull, t("Pull his hand", "Kéo tay Pip"), t("Stay in Animate. Grab a hand or a foot in the picture and drag it.", "Vẫn ở Hoạt ảnh. Nắm một bàn tay hay bàn chân trong hình rồi kéo."),
                t("What you drag turns around its joint, and Ply remembers it as a key: a small diamond that says “at this moment, this angle”. Ply fills in everything between two keys.", "Phần bạn kéo sẽ xoay quanh khớp, và Ply ghi lại thành một key: viên kim cương nhỏ nói rằng “lúc này, góc này”. Ở giữa hai key, Ply tự điền.")),
            s(Undo, t("Take it back", "Trả lại như cũ"), t("Press Ctrl+Z until he looks the way he did.", "Nhấn Ctrl+Z tới khi Pip trở lại như lúc đầu."),
                t("You cannot break anything here. Try things, and take them back.", "Ở đây không có gì hỏng được cả. Cứ thử, rồi trả lại.")),
            s(Setup, t("See him at rest", "Xem Pip lúc nghỉ"), t("Press Setup at the top.", "Bấm Thiết lập ở thanh trên."),
                t("Setup is Pip without time: his pictures, his bones and how he stands. What you change here changes in every animation. Movement is only made in Animate.", "Thiết lập là Pip khi không có thời gian: hình, xương và dáng đứng. Sửa ở đây thì mọi hoạt ảnh đều đổi theo. Chuyển động thì chỉ làm trong Hoạt ảnh.")),
        ],
        end: t("You know the two halves of Ply now: Setup for the figure, Animate for the movement.", "Giờ bạn đã biết hai nửa của Ply: Thiết lập cho nhân vật, Hoạt ảnh cho chuyển động."),
    },
    Lesson {
        cast: Cast::Pip,
        id: "pip-bones", name: t("Give the arm its bones", "Gắn xương cho cánh tay"),
        goal: t("Draw the two missing bones and tie the arm to them.", "Vẽ hai khúc xương còn thiếu và gắn cánh tay vào."),
        idea: t("Pip has bones everywhere except in the arm closest to you. A bone is only a line with a joint at its start; the picture tied to it turns around that joint. So one thing matters: the start has to sit exactly where the real joint would be.",
            "Pip đã có xương, trừ cánh tay gần bạn nhất. Xương chỉ là một đường thẳng có khớp ở đầu; hình gắn vào nó sẽ xoay quanh khớp đó. Nên chỉ có một điều quan trọng: đầu xương phải nằm đúng chỗ khớp thật."),
        shows: &[],
        steps: &[
            s(Bone("Upper arm near"), t("Shoulder to elbow", "Từ vai tới khuỷu tay"), t("In the list on the right click Chest. Press B, then drag in the picture from 1 (the shoulder) to 2 (the elbow).", "Trong danh sách bên phải, bấm Chest. Nhấn B, rồi kéo trong hình từ 1 (vai) tới 2 (khuỷu tay)."),
                t("Chest is chosen first because the arm hangs on it: when the chest leans, the arm has to come along.", "Chọn Chest trước vì cánh tay treo vào ngực: khi ngực nghiêng, tay phải đi theo.")),
            s(Bone("Lower arm near"), t("Elbow to wrist", "Từ khuỷu tay tới cổ tay"), t("The new bone is still chosen. Press B again and drag from 1 (the elbow) to 2 (the hand).", "Xương mới vẫn đang được chọn. Nhấn B lần nữa và kéo từ 1 (khuỷu tay) tới 2 (bàn tay)."),
                t("The word near matters: Upper arm near and Upper arm far are a pair, and later Ply can swap their poses for you.", "Chữ near (gần) rất quan trọng: Upper arm near và Upper arm far là một cặp, sau này Ply có thể đổi dáng hai bên cho bạn.")),
            s(Tie("Upper arm near"), t("Tie the upper arm", "Gắn bắp tay"), t("On the right open Slots: the list of his pictures. Click Upper arm near. Further up, next to the small bone, it says Root: choose Upper arm near there.", "Bên phải mở tab Slot: danh sách các tấm hình của Pip. Bấm Upper arm near. Ở phía trên, cạnh hình khúc xương nhỏ đang ghi Root: đổi thành Upper arm near."),
                t("Nothing seems to happen, and that is right: tying never moves a picture. It only says who it follows.", "Trông như không có gì xảy ra, và vậy là đúng: gắn xương không làm hình nhúc nhích. Nó chỉ quy định hình đi theo ai.")),
            s(Tie("Lower arm near"), t("Tie the forearm", "Gắn cẳng tay"), t("Do the same with Lower arm near: click it in Slots, then change Root to Lower arm near next to the small bone.", "Làm y vậy với Lower arm near: bấm nó trong tab Slot, rồi đổi Root thành Lower arm near ở cạnh khúc xương nhỏ."),
                t("With your own characters Ply can do this for all pictures at once: Tie the pictures, under the figure.", "Với nhân vật của bạn, Ply làm một lần cho mọi hình được: nút Gắn ảnh vào xương nằm dưới nhân vật.")),
            s(Save, t("Save your Pip", "Lưu Pip của bạn"), t("Press Ctrl+S and save him as pip.ply somewhere you will find again.", "Nhấn Ctrl+S và lưu thành pip.ply ở chỗ bạn dễ tìm lại."),
                t("This file is yours. Every next lesson goes on with it.", "File này là của bạn. Các bài sau sẽ làm tiếp trên chính nó.")),
        ],
        end: t("Pip can move every limb now. Next he starts to breathe.", "Giờ Pip cử động được cả tay lẫn chân. Bài sau cậu bắt đầu thở."),
    },
    Lesson {
        cast: Cast::Pip,
        id: "pip-idle", name: t("Idle: he breathes", "Đứng yên: Pip thở"),
        goal: t("Two seconds of breathing that repeat without a jump.", "Hai giây thở, lặp lại mà không bị giật."),
        idea: t("In a game the player sees the idle longer than anything else. It must be quiet. Too little and he is a picture, too much and he pants like after a race.",
            "Trong game, người chơi nhìn dáng đứng yên lâu hơn mọi dáng khác. Nó phải êm. Ít quá thì như tấm ảnh, nhiều quá thì như vừa chạy đua xong."),
        shows: &[Show { view: None, cast: Cast::Pip, clip: "Idle", bend: Bend::Bellows, good: Some(false), say: t("Too much", "Quá đà") }, Show { view: None, cast: Cast::Pip, clip: "Idle", bend: Bend::No, good: Some(true), say: t("Quiet", "Vừa phải") }],
        steps: &[
            s(Clip("Idle", 2., true), t("Make the clip", "Tạo clip"), t("Press Animate at the top. In the window click Idle, then Create.", "Bấm Hoạt ảnh ở thanh trên. Trong cửa sổ, bấm Idle rồi Tạo."),
                t("A clip is one movement with a length. Two seconds is one calm breath in and out.", "Clip là một chuyển động có độ dài. Hai giây là một nhịp thở chậm: hít vào, thở ra.")),
            s(Breath, t("Breathe in", "Hít vào"), t("Go to 1.00 s. Hold Shift and drag the chest up, just a little: about half as much as his belt is high.", "Tới giây 1,00. Giữ Shift và kéo ngực lên một chút thôi: khoảng nửa bề cao của thắt lưng."),
                t("The middle of the clip is the full breath. Shift moves a part instead of turning it. Head and arms hang on the chest, so they rise with it.", "Giữa clip là lúc hít đầy. Giữ Shift thì phần đó di chuyển thay vì xoay. Đầu và tay treo vào ngực nên cùng nâng lên.")),
            s(Turn("Idle", 1., &["Upper arm near", "Upper arm far"], 2., 16.), t("Let the arms give way", "Hai tay hơi dang ra"), t("Still at 1.00 s, drag each upper arm a little away from the body, about 5 degrees.", "Vẫn ở giây 1,00, kéo mỗi bắp tay ra khỏi thân một chút, khoảng 5 độ."),
                t("A full chest pushes the arms outwards. You would not notice it, but you notice when it is missing.", "Ngực đầy hơi sẽ đẩy hai tay ra. Có thì bạn không để ý, thiếu thì thấy ngay.")),
            s(Turn("Idle", 1., &["Head"], 1., 7.), t("Keep the eyes level", "Giữ ánh mắt"), t("Drag the head a tiny bit back (to the left), 2 or 3 degrees.", "Kéo đầu ngả ra sau (sang trái) một xíu, 2 hay 3 độ."),
                t("The head floats on the breath instead of riding it like a hat on a box.", "Đầu sẽ bồng bềnh theo nhịp thở thay vì cứng đờ như cái mũ đặt trên hộp.")),
            s(Paste("Idle", 0., 2., false), t("Close the loop", "Khép vòng lặp"), t("Go to 0.00 s and press Ctrl+C. Go to 2.00 s and press Ctrl+V.", "Về giây 0,00 và nhấn Ctrl+C. Tới giây 2,00 và nhấn Ctrl+V."),
                t("After the last frame comes the first one again. If they differ, he twitches every two seconds.", "Sau khung cuối lại là khung đầu. Nếu hai khung khác nhau, cứ hai giây Pip lại giật một cái.")),
            s(Speed("Idle", None, Speed::Smooth), t("Take the robot out", "Bỏ chất robot"), t("Press Ctrl+A to choose all keys. Click the button with the two diamonds above the keys, then Smooth.", "Nhấn Ctrl+A để chọn hết key. Bấm nút có hai viên kim cương phía trên bảng key, rồi chọn Mượt hai đầu."),
                t("Until now he moved at one even speed and turned around in an instant. Breathing slows down before it turns.", "Nãy giờ Pip di chuyển với một tốc độ đều rồi quay ngoắt lại. Hơi thở thật thì chậm dần trước khi đổi chiều.")),
            s(Late("Idle", "Head", 1.), t("Let the head come late", "Cho đầu tới trễ"), t("In the list of keys find Head. Drag its middle diamond a little to the right, from 30 to about 36 on the ruler.", "Trong bảng key, tìm hàng Head. Kéo viên kim cương ở giữa sang phải một chút, từ số 30 tới khoảng 36 trên thước."),
                t("Nothing alive moves all at once. The chest leads, the head follows. Animators call this overlap, and you will use it everywhere.", "Không có gì sống mà mọi phần cử động cùng lúc. Ngực đi trước, đầu theo sau. Dân làm hoạt hình gọi đó là overlap, bạn sẽ dùng nó ở khắp nơi.")),
            s(Play("Idle"), t("Watch him", "Xem thành quả"), t("Press Space. Look away, then back: does he look calm?", "Nhấn Space. Nhìn chỗ khác rồi nhìn lại: Pip có thấy bình thản không?"),
                t("If he looks busy, you have moved something too far. Make it smaller.", "Nếu trông cậu bận rộn quá, có chỗ bạn kéo hơi nhiều. Giảm bớt lại.")),
        ],
        end: t("Small, slow, and not all at once. That is the whole secret of an idle.", "Nhỏ, chậm, và không cùng một lúc. Bí quyết của dáng đứng yên chỉ có vậy."),
    },
    Lesson {
        cast: Cast::Pip,
        id: "pip-sway", name: t("Hat and scarf swing by themselves", "Mũ và khăn tự đung đưa"),
        goal: t("Let Ply move what hangs loose.", "Để Ply tự lo những thứ treo lủng lẳng."),
        idea: t("You could key the hat tip by hand in every clip. Do not: say once how soft it is, and Ply swings it in every animation, and in the game too, even when he is thrown around by something you never animated.",
            "Bạn có thể tự đặt key cho chóp mũ trong từng clip. Đừng làm vậy: chỉ cần nói một lần nó mềm cỡ nào, Ply sẽ cho nó đung đưa trong mọi hoạt ảnh, và cả trong game, kể cả lúc Pip bị hất văng mà bạn chưa từng làm hoạt ảnh."),
        shows: &[Show { view: None, cast: Cast::Pip, clip: "Run", bend: Bend::Stiff, good: Some(false), say: t("Stiff", "Cứng đờ") }, Show { view: None, cast: Cast::Pip, clip: "Run", bend: Bend::No, good: Some(true), say: t("With sway", "Có đung đưa") }],
        steps: &[
            s(Sway("Hat"), t("The hat tip", "Chóp mũ"), t("In the list on the right click the bone Hat. Further down, under Sway, press Hair.", "Trong danh sách bên phải, bấm xương Hat. Kéo xuống mục Đung đưa, bấm Tóc."),
                t("Hair is soft and bouncy, which suits a floppy hat. The bone below it, Hat 2, follows by itself.", "Kiểu Tóc mềm và nảy, hợp với chiếc mũ ẻo lả. Xương bên dưới, Hat 2, sẽ tự đi theo.")),
            s(Sway("Scarf"), t("The scarf", "Khăn quàng"), t("Now click the bone Scarf and press Clothes.", "Giờ bấm xương Scarf rồi chọn Áo quần."),
                t("Cloth is heavier: it hangs down, hardly bounces, and a little wind catches it. Play with the sliders; the scarf shows you at once what they do.", "Vải nặng hơn: nó rũ xuống, ít nảy, và hơi bắt gió. Cứ thử kéo các thanh trượt; khăn sẽ cho bạn thấy ngay chúng làm gì.")),
            s(Play("Idle"), t("Watch both", "Xem cả hai"), t("Press Animate, then Space.", "Bấm Hoạt ảnh, rồi nhấn Space."),
                t("Even the quiet breathing now has an echo in the hat and the scarf. When he runs it gets wild.", "Ngay cả nhịp thở nhẹ giờ cũng lan tới mũ và khăn. Lúc chạy thì chúng bay tứ tung.")),
        ],
        end: t("From now on everything you animate gets this for free.", "Từ giờ, mọi hoạt ảnh bạn làm đều được hưởng phần này miễn phí."),
    },
    Lesson {
        cast: Cast::Pip,
        id: "pip-walk", name: t("Walk 1: the two steps", "Đi 1: hai bước chân"),
        goal: t("Make one step, and let Ply make the other.", "Làm một bước, bước kia để Ply làm."),
        idea: t("A walk is falling forward and catching yourself, again and again. It has one pose that matters most: contact, when the front heel touches down. Make it well once, swap the legs, and half of the walk is done.",
            "Đi bộ là ngã về trước rồi tự đỡ mình, cứ thế lặp lại. Dáng quan trọng nhất là contact: gót chân trước vừa chạm đất. Làm đẹp dáng đó một lần, đổi chân, là xong nửa dáng đi."),
        shows: &[Show { view: None, cast: Cast::Pip, clip: "Walk", bend: Bend::Wooden, good: Some(false), say: t("Arm and leg on the same side", "Tay và chân cùng bên") }, Show { view: None, cast: Cast::Pip, clip: "Walk", bend: Bend::No, good: Some(true), say: t("Arm against leg", "Tay ngược chân") }],
        steps: &[
            s(Clip("Walk", 0.8, true), t("Make the clip", "Tạo clip"), t("Press + next to the list of clips, choose Walk, then Create.", "Bấm + cạnh danh sách clip, chọn Walk rồi Tạo."),
                t("0.8 seconds is two steps of someone who knows where he is going. A longer clip walks slower and looks tired, a shorter one is in a hurry.", "0,8 giây là hai bước chân của người biết mình đi đâu. Clip dài hơn thì đi chậm và trông mệt, ngắn hơn thì trông vội.")),
            s(Hips("Walk", 0.), t("Hips down", "Hạ hông xuống"), t("At 0.00 s, hold Shift and drag the hips down until he fits the shadow.", "Ở giây 0,00, giữ Shift và kéo hông xuống tới khi Pip khớp với bóng."),
                t("Spread legs reach less high, so the body sinks. The green shadow is where he should be; fill it and the step is done.", "Chân dang ra thì không cao bằng chân đứng, nên thân hạ xuống. Bóng xanh là chỗ Pip cần tới; lấp đầy nó là xong bước này.")),
            s(Pose("Walk", 0., LEGS), t("The legs", "Hai chân"), t("Near leg forward, heel down, toes up. Far leg back, standing on its toes. Start with the thigh, then the shin, then the foot.", "Chân gần đưa ra trước, gót chạm đất, mũi chân hếch lên. Chân xa ở phía sau, đứng trên mũi chân. Kéo đùi trước, rồi cẳng chân, rồi bàn chân."),
                t("Always work from the body outwards: moving the thigh takes the shin and the foot along, never the other way round.", "Luôn làm từ thân ra ngoài: kéo đùi thì cẳng chân và bàn chân đi theo, không bao giờ ngược lại.")),
            s(Pose("Walk", 0., TOP), t("The arms", "Hai tay"), t("The near leg is in front, so the near arm swings back and the far arm with the staff comes forward. Keep the staff upright. Lean the chest forward a little.", "Chân gần ở trước, nên tay gần vung ra sau, tay xa cầm gậy đưa ra trước. Giữ gậy đứng thẳng. Ngực hơi chúi về trước."),
                t("Arms swing against the legs to keep the balance. Look at the two small Pips above: the left one has it wrong, and everybody can tell.", "Tay vung ngược với chân để giữ thăng bằng. Nhìn hai cậu Pip nhỏ ở trên: cậu bên trái bị sai, và ai nhìn cũng thấy.")),
            s(Paste("Walk", 0., 0.4, true), t("The other step, for free", "Bước còn lại, khỏi làm"), t("Press Ctrl+C at 0.00 s. Go to 0.40 s and press Ctrl+Shift+V.", "Nhấn Ctrl+C ở giây 0,00. Tới giây 0,40 và nhấn Ctrl+Shift+V."),
                t("This pastes the pose with near and far swapped. This is why the bones have those names.", "Lệnh này dán dáng vừa chép nhưng đổi bên gần với bên xa. Vì vậy mà xương được đặt tên như thế.")),
            s(Paste("Walk", 0., 0.8, false), t("Close the loop", "Khép vòng lặp"), t("Go to 0.80 s and press Ctrl+V. The first pose is still copied.", "Tới giây 0,80 và nhấn Ctrl+V. Dáng đầu tiên vẫn còn được chép."),
                t("Same pose at the start and the end, as in the idle.", "Đầu và cuối cùng một dáng, như ở bài đứng yên.")),
            s(Play("Walk"), t("Watch him skate", "Xem Pip trượt băng"), t("Press Space.", "Nhấn Space."),
                t("Something is wrong, isn't it? Both feet stay on the ground and slide past each other. He needs a moment on one leg. That is the next lesson.", "Thấy sai sai không? Cả hai chân đều dính đất và trượt qua nhau. Cậu cần một khoảnh khắc đứng trên một chân. Đó là bài sau.")),
        ],
        end: t("The steps are there. Next, he learns to lift his feet.", "Hai bước đã có. Bài sau, Pip học nhấc chân lên."),
    },
    Lesson {
        cast: Cast::Pip,
        id: "pip-walk2", name: t("Walk 2: over the standing leg", "Đi 2: bước qua chân trụ"),
        goal: t("Add the pose in the middle, and the walk comes alive.", "Thêm dáng ở giữa, và dáng đi sống dậy."),
        idea: t("Between two contacts he stands on one leg and the other one passes it with a bent knee. He is at his tallest there. Down at contact, up in the middle: that bobbing is the weight of a body.",
            "Giữa hai lần chạm đất, Pip đứng trên một chân, chân kia co gối đi ngang qua. Lúc đó cậu cao nhất. Chạm đất thì thấp, ở giữa thì cao: nhịp nhấp nhô đó chính là sức nặng của cơ thể."),
        shows: &[Show { view: None, cast: Cast::Pip, clip: "Walk", bend: Bend::Skate, good: Some(false), say: t("Without it", "Khi thiếu") }, Show { view: None, cast: Cast::Pip, clip: "Walk", bend: Bend::No, good: Some(true), say: t("With it", "Khi có") }],
        steps: &[
            s(Hips("Walk", 0.2), t("Tall on one leg", "Cao lên trên một chân"), t("Choose Walk and go to 0.20 s. Hold Shift and drag the hips up to the shadow.", "Chọn Walk và tới giây 0,20. Giữ Shift và kéo hông lên cho khớp bóng."),
                t("This pose is called passing. The straight standing leg lifts the whole body.", "Dáng này gọi là passing (lướt qua). Chân trụ thẳng ra sẽ nâng cả thân lên.")),
            s(Pose("Walk", 0.2, LEGS), t("Bend the passing knee", "Co gối chân đang lướt"), t("Near leg straight down under the body. Far leg: knee forward, shin back, the foot clear of the ground.", "Chân gần thẳng đứng ngay dưới thân. Chân xa: gối đưa ra trước, cẳng chân gập ra sau, bàn chân rời đất."),
                t("If the knee stays straight, the foot has to go through the floor. Look at the left Pip above.", "Nếu gối không co, bàn chân phải xuyên qua mặt đất. Nhìn cậu Pip bên trái ở trên.")),
            s(Paste("Walk", 0.2, 0.6, true), t("And on the other leg", "Rồi tới chân kia"), t("Ctrl+C at 0.20 s, then go to 0.60 s and press Ctrl+Shift+V.", "Ctrl+C ở giây 0,20, rồi tới giây 0,60 và nhấn Ctrl+Shift+V."),
                t("Four poses, two of them made by you. That is a complete walk.", "Bốn dáng, bạn chỉ làm hai. Vậy là đủ một dáng đi hoàn chỉnh.")),
            s(Play("Walk"), t("Watch him walk", "Xem Pip đi"), t("Press Space. Follow only one foot with your eyes, then only the belt.", "Nhấn Space. Chỉ nhìn theo một bàn chân, rồi chỉ nhìn cái thắt lưng."),
                t("The foot on the ground should glide back evenly, and the belt should go up and down twice in each round.", "Bàn chân trên đất phải lùi đều về sau, còn thắt lưng nhấp nhô hai lần trong mỗi vòng.")),
        ],
        end: t("Want a mood? Lean the chest back and he is proud, hang the head and he is sad. The legs can stay.", "Muốn có tâm trạng? Ngả ngực ra sau là kiêu hãnh, cúi đầu xuống là buồn. Chân cứ để nguyên."),
    },
    Lesson {
        cast: Cast::Pip,
        id: "pip-run", name: t("Run: off the ground", "Chạy: rời khỏi mặt đất"),
        goal: t("Turn what you know about walking into a run.", "Biến những gì đã biết về đi bộ thành chạy."),
        idea: t("A run is not a fast walk. In a walk one foot is always on the ground; in a run there is a moment when both are in the air. He leans into it, the arms fold, and he lands on a bent knee that catches the weight.",
            "Chạy không phải là đi nhanh. Khi đi, luôn có một chân trên đất; khi chạy, có lúc cả hai chân đều ở trên không. Thân chúi tới, hai tay gập lại, và tiếp đất bằng gối cong để đỡ sức nặng."),
        shows: &[Show { view: None, cast: Cast::Pip, clip: "Run", bend: Bend::Grounded, good: Some(false), say: t("A hurried walk", "Chỉ là đi vội") }, Show { view: None, cast: Cast::Pip, clip: "Run", bend: Bend::No, good: Some(true), say: t("A run", "Đang chạy") }],
        steps: &[
            s(Clip("Run", 0.6, true), t("Make the clip", "Tạo clip"), t("Press +, choose Run, then Create.", "Bấm +, chọn Run rồi Tạo."), t("Two strides in 0.6 seconds.", "Hai sải chân trong 0,6 giây.")),
            s(Hips("Run", 0.), t("Into the air", "Bay lên"), t("At 0.00 s, hold Shift and drag the hips to the shadow. The line is the ground: his feet will be above it.", "Ở giây 0,00, giữ Shift và kéo hông tới bóng. Đường kẻ là mặt đất: hai chân sẽ ở phía trên nó."),
                t("This time the key pose is the flight, not the contact.", "Lần này dáng chính là lúc bay, không phải lúc chạm đất.")),
            s(Pose("Run", 0., LEGS), t("The big stride", "Sải chân rộng"), t("Near knee high in front, far leg stretched far behind.", "Gối gần nâng cao phía trước, chân xa duỗi xa ra sau."), t("Go further than feels right. The pose is on the screen for a tenth of a second, and only a clear shape reaches the eye.", "Kéo nhiều hơn mức bạn thấy hợp lý. Dáng này chỉ hiện một phần mười giây, chỉ hình dáng thật rõ mới kịp vào mắt.")),
            s(Pose("Run", 0., TOP), t("Lean and fold", "Chúi người, gập tay"), t("Chest well forward, both elbows bent, the staff carried along the body.", "Ngực chúi hẳn về trước, hai khuỷu tay gập, gậy cầm xuôi theo thân."), t("Short arms swing faster. The head stays up: he looks where he runs.", "Tay gập thì vung nhanh hơn. Đầu vẫn ngẩng: Pip nhìn nơi mình chạy tới.")),
            s(Hips("Run", 0.1), t("Catch the weight", "Đỡ sức nặng"), t("Go to 0.10 s and drag the hips down to the shadow.", "Tới giây 0,10 và kéo hông xuống cho khớp bóng."), t("In the walk he was tallest on one leg. In the run he is lowest there, because he lands from the air.", "Khi đi, đứng một chân là lúc cao nhất. Khi chạy thì đó là lúc thấp nhất, vì cậu đáp từ trên không xuống.")),
            s(Pose("Run", 0.1, LEGS), t("Land on a bent knee", "Đáp bằng gối cong"), t("Near leg under the body with a bent knee, far heel almost at his seat.", "Chân gần ở dưới thân, gối cong; gót chân xa gần chạm mông."), t("A folded leg swings through quickly, just like the short arms.", "Chân gập lại thì vung tới nhanh, y như tay gập.")),
            s(Paste("Run", 0., 0.3, true), t("The other stride", "Sải chân bên kia"), t("Ctrl+C at 0.00 s, then Ctrl+Shift+V at 0.30 s.", "Ctrl+C ở giây 0,00, rồi Ctrl+Shift+V ở giây 0,30."), t("You know this from the walk.", "Bạn đã làm việc này ở dáng đi.")),
            s(Paste("Run", 0.1, 0.4, true), t("The other landing", "Lần đáp bên kia"), t("Ctrl+C at 0.10 s, then Ctrl+Shift+V at 0.40 s.", "Ctrl+C ở giây 0,10, rồi Ctrl+Shift+V ở giây 0,40."), t("Landing takes 0.1 s, pushing off 0.2 s. Down quickly, up with effort.", "Đáp xuống mất 0,1 giây, đạp lên mất 0,2 giây. Xuống thì nhanh, lên thì tốn sức.")),
            s(Paste("Run", 0., 0.6, false), t("Close the loop", "Khép vòng lặp"), t("Ctrl+C at 0.00 s, then Ctrl+V at 0.60 s.", "Ctrl+C ở giây 0,00, rồi Ctrl+V ở giây 0,60."), t("The end is the start, as always.", "Cuối bằng đầu, như mọi khi.")),
            s(Play("Run"), t("Watch him go", "Xem Pip chạy"), t("Press Space.", "Nhấn Space."), t("Look at the scarf and the hat: you never touched them.", "Nhìn khăn và mũ kìa: bạn có đụng vào chúng đâu.")),
        ],
        end: t("Flight, landing, and the same mirrored. Every run is built like this.", "Bay, đáp, rồi đổi bên. Mọi dáng chạy đều dựng như vậy."),
    },
    Lesson {
        cast: Cast::Pip,
        id: "pip-jump", name: t("Jump: down before up", "Nhảy: xuống trước, lên sau"),
        goal: t("Crouch, stretch, tuck, land.", "Nhún, duỗi, co, đáp."),
        idea: t("Nobody jumps from straight legs. He goes down first, so the eye knows something is coming, and the jump looks stronger than it is. Your game moves him up and down; the clip only shows what his body does.",
            "Không ai nhảy lên khi chân đang thẳng. Pip nhún xuống trước để mắt người xem biết sắp có chuyện, và cú nhảy trông mạnh hơn. Game sẽ đưa cậu lên xuống; clip chỉ diễn phần cơ thể."),
        shows: &[Show { view: None, cast: Cast::Pip, clip: "Jump", bend: Bend::NoCrouch, good: Some(false), say: t("No crouch", "Không nhún") }, Show { view: None, cast: Cast::Pip, clip: "Jump", bend: Bend::No, good: Some(true), say: t("With crouch", "Có nhún") }],
        steps: &[
            s(Clip("Jump", 1., false), t("Make the clip", "Tạo clip"), t("Press +, choose Jump, then Create. Loop stays off.", "Bấm +, chọn Jump rồi Tạo. Để tắt Lặp."), t("A jump happens once. If Loop is on, the game would make him jump forever.", "Nhảy chỉ xảy ra một lần. Nếu bật Lặp, vào game Pip sẽ nhảy mãi.")),
            s(Hips("Jump", 0.2), t("Go down", "Nhún xuống"), t("At 0.20 s drag the hips far down with Shift.", "Ở giây 0,20, giữ Shift và kéo hông xuống thật thấp."), t("The lower he goes, the higher the jump feels.", "Nhún càng sâu, cú nhảy càng có cảm giác cao.")),
            s(Pose("Jump", 0.2, ALL), t("Press the spring", "Nén lò xo"), t("Knees forward, feet flat on the ground, chest over the knees, both arms back.", "Gối đưa ra trước, bàn chân bẹt trên đất, ngực gập trên gối, hai tay vung ra sau."), t("The feet must not move: that is where the force comes from.", "Bàn chân không được xê dịch: lực bật từ đó mà ra.")),
            s(Hips("Jump", 0.3), t("Shoot up", "Bật lên"), t("Go to 0.30 s and drag the hips up to the shadow.", "Tới giây 0,30 và kéo hông lên cho khớp bóng."), t("Only 0.1 seconds after the lowest point: a spring does not hesitate.", "Chỉ 0,1 giây sau điểm thấp nhất: lò xo bung ra thì không chần chừ.")),
            s(Pose("Jump", 0.3, ALL), t("One long line", "Một đường dài"), t("Legs straight, toes pointing down, arms thrown up, chest and head upright.", "Chân duỗi thẳng, mũi chân chúc xuống, tay vung lên, ngực và đầu thẳng."), t("From a ball to a line: the change of shape is what you feel as power.", "Từ quả bóng thành một đường thẳng: chính sự thay đổi hình dáng đó tạo cảm giác mạnh.")),
            s(Hips("Jump", 0.5), t("At the top", "Trên đỉnh"), t("Go to 0.50 s and drag the hips to the shadow.", "Tới giây 0,50 và kéo hông tới bóng."), t("In the game he is at his highest here.", "Trong game, đây là lúc Pip ở cao nhất.")),
            s(Pose("Jump", 0.5, ALL), t("Tuck the legs", "Co chân lại"), t("Pull both knees up, one a little higher than the other. Let the arms sink.", "Co hai gối lên, một bên cao hơn bên kia một chút. Để tay hạ dần."), t("Two legs doing the same thing look like a doll. A small difference is enough.", "Hai chân làm y hệt nhau thì trông như búp bê. Chỉ cần lệch nhau một chút.")),
            s(Paste("Jump", 0.2, 0.7, false), t("Land in the crouch", "Đáp xuống tư thế nhún"), t("Ctrl+C at 0.20 s, then Ctrl+V at 0.70 s.", "Ctrl+C ở giây 0,20, rồi Ctrl+V ở giây 0,70."), t("Landing looks like the start: the knees catch him.", "Lúc đáp giống lúc bắt đầu: gối đỡ lấy thân.")),
            s(Paste("Jump", 0., 1., false), t("Stand up again", "Đứng dậy"), t("Ctrl+C at 0.00 s, then Ctrl+V at 1.00 s.", "Ctrl+C ở giây 0,00, rồi Ctrl+V ở giây 1,00."), t("He ends in the pose the idle begins with, so the two fit together.", "Pip kết thúc ở đúng dáng mà clip đứng yên bắt đầu, nên hai clip nối liền nhau.")),
            s(Speed("Jump", Some(0.3), Speed::SlowEnd), t("Lose speed going up", "Lên thì chậm dần"), t("Go to 0.30 s. Click the button with the two diamonds and choose Slow end.", "Tới giây 0,30. Bấm nút có hai viên kim cương và chọn Chậm lúc cuối."), t("It changes the stretch from this key to the next one. Gravity pulls, so he rises fast and floats at the top.", "Nó đổi đoạn từ key này tới key sau. Trọng lực kéo lại, nên Pip lên nhanh rồi lơ lửng trên đỉnh.")),
            s(Speed("Jump", Some(0.5), Speed::SlowStart), t("Gain speed going down", "Xuống thì nhanh dần"), t("Go to 0.50 s and choose Slow start in the same menu.", "Tới giây 0,50 và chọn Chậm lúc đầu trong cùng menu."), t("Slow at the top, fast into the ground. A ball you throw does the same.", "Chậm ở đỉnh, nhanh khi xuống đất. Quả bóng bạn ném lên cũng y vậy.")),
            s(Play("Jump"), t("Watch him jump", "Xem Pip nhảy"), t("Go back to 0.00 s and press Space.", "Về giây 0,00 và nhấn Space."), t("He hardly leaves the ground here, and that is right. In Godot your script lifts him.", "Ở đây Pip hầu như không rời đất, và vậy là đúng. Trong Godot, script của bạn sẽ nâng cậu lên.")),
        ],
        end: t("Down before up. The same trick works for a throw, a hit, a door that opens.", "Xuống trước, lên sau. Mẹo này dùng được cho cú ném, cú đánh, cả cánh cửa bật mở."),
    },
    Lesson {
        cast: Cast::Pip,
        id: "pip-attack", name: t("Attack: wait, then hit", "Đánh: chờ, rồi vung"),
        goal: t("A hit that feels heavy, and tells the game when it lands.", "Một cú đánh có lực, và báo cho game biết lúc nào trúng."),
        idea: t("What makes a hit strong is not the hit. It is the moment of stillness before it. He winds up, holds his breath for two frames, and then the staff is suddenly there.",
            "Thứ làm cú đánh mạnh không phải là cú đánh, mà là khoảnh khắc đứng im ngay trước đó. Pip lấy đà, nín thở một chút, rồi cây gậy bỗng đã ở phía trước."),
        shows: &[Show { view: None, cast: Cast::Pip, clip: "Attack", bend: Bend::NoWind, good: Some(false), say: t("Even speed: he pushes", "Đều đều: như đang đẩy") }, Show { view: None, cast: Cast::Pip, clip: "Attack", bend: Bend::No, good: Some(true), say: t("Hold, then snap", "Chờ, rồi bật") }],
        steps: &[
            s(Clip("Attack", 0.8, false), t("Make the clip", "Tạo clip"), t("Press +, choose Attack, then Create.", "Bấm +, chọn Attack rồi Tạo."), t("Players press the button and want the hit now. Keep the wind-up short.", "Người chơi bấm nút là muốn đánh liền. Đoạn lấy đà phải ngắn.")),
            s(Hips("Attack", 0.2), t("Weight back", "Dồn người ra sau"), t("At 0.20 s move the hips to the shadow with Shift.", "Ở giây 0,20, giữ Shift và đưa hông tới bóng."), t("The strike goes forward, so the wind-up goes back.", "Cú đánh đi về trước, nên lấy đà phải đi về sau.")),
            s(Pose("Attack", 0.2, ALL), t("Wind up", "Lấy đà"), t("Far arm up and back, the staff behind his head. Chest leans back, the far foot steps forward.", "Tay xa đưa lên và ra sau, gậy ở sau đầu. Ngực ngả ra sau, chân xa bước tới."), t("Look at the outline alone: could you tell what comes next? Then the pose is good.", "Chỉ nhìn đường viền: bạn đoán được chuyện sắp xảy ra không? Nếu được thì dáng đã tốt.")),
            s(Paste("Attack", 0.2, 0.3, false), t("Hold it", "Giữ yên"), t("Ctrl+C at 0.20 s, then Ctrl+V at 0.30 s.", "Ctrl+C ở giây 0,20, rồi Ctrl+V ở giây 0,30."), t("Two equal poses are a pause. This is where the tension comes from.", "Hai dáng giống nhau là một quãng dừng. Sức căng đến từ đây.")),
            s(Hips("Attack", 0.4), t("Lunge", "Lao tới"), t("Go to 0.40 s and drag the hips down to the shadow.", "Tới giây 0,40 và kéo hông xuống cho khớp bóng."), t("The whole body goes into the hit, not only the arm.", "Cả cơ thể dồn vào cú đánh, không chỉ cánh tay.")),
            s(Pose("Attack", 0.4, ALL), t("Strike", "Vung gậy"), t("Staff straight out in front, chest thrown forward, far knee bent, near leg stretched behind.", "Gậy vươn thẳng ra trước, ngực lao tới, gối xa cong, chân gần duỗi ra sau."), t("From all the way back to all the way forward in a tenth of a second. There is no pose between them, and there should be none.", "Từ tận phía sau tới tận phía trước trong một phần mười giây. Ở giữa không có dáng nào, và không nên có.")),
            s(Paste("Attack", 0., 0.8, false), t("Come back", "Thu về"), t("Ctrl+C at 0.00 s, then Ctrl+V at 0.80 s.", "Ctrl+C ở giây 0,00, rồi Ctrl+V ở giây 0,80."), t("The way back is four times as long as the hit. He has to recover, and the player sees what he did.", "Đường về dài gấp bốn lần cú đánh. Pip cần lấy lại thăng bằng, và người chơi kịp thấy mình vừa làm gì.")),
            s(Speed("Attack", Some(0.4), Speed::SlowStart), t("Let it sink in", "Để cú đánh ngấm"), t("Go to 0.40 s, click the button with the two diamonds and choose Slow start.", "Tới giây 0,40, bấm nút có hai viên kim cương và chọn Chậm lúc đầu."), t("He stays in the strike a moment before he moves back. Games live from these few frames.", "Pip nán lại ở dáng đánh một chút rồi mới thu về. Cảm giác đánh trong game sống nhờ mấy khung hình này.")),
            s(Event("Attack", "hit", 0.4), t("Tell the game", "Báo cho game"), t("Still at 0.40 s, open … above the keys, choose Add event, type hit and press Add event.", "Vẫn ở giây 0,40, mở nút … phía trên bảng key, chọn Thêm sự kiện, gõ hit rồi bấm Thêm sự kiện."), t("An event is a message at an exact moment. Your script deals the damage when it hears “hit”, not when the button is pressed.", "Sự kiện là một tin nhắn gửi đúng thời điểm. Script của bạn trừ máu khi nghe “hit”, chứ không phải lúc bấm nút.")),
            s(Play("Attack"), t("Watch the hit", "Xem cú đánh"), t("Go back to 0.00 s and press Space. Do it a few times.", "Về giây 0,00 và nhấn Space. Xem vài lần."), t("Too soft? Shorten the strike, never lengthen it.", "Thấy yếu? Hãy rút ngắn cú vung, đừng kéo dài.")),
        ],
        end: t("Wind up, hold, hit, recover. Five clips, one Pip. Time to play with him.", "Lấy đà, giữ, đánh, thu về. Năm clip, một cậu Pip. Tới lúc chơi với cậu rồi."),
    },
    Lesson {
        cast: Cast::Pip,
        id: "pip-godot", name: t("Into your game", "Đưa vào game"),
        goal: t("Walk, run, jump and hit in Godot with your own Pip.", "Đi, chạy, nhảy và đánh trong Godot với Pip của bạn."),
        idea: t("Ply puts Pip into your Godot project as a ready scene. A short script then chooses the clip: on the floor it is idle, walk or run, in the air it is the jump.",
            "Ply đưa Pip vào dự án Godot của bạn dưới dạng một scene có sẵn. Một script ngắn sẽ chọn clip: trên đất thì đứng, đi hoặc chạy; trên không thì nhảy."),
        shows: &[Show { view: None, cast: Cast::Pip, clip: "Idle", bend: Bend::No, good: None, say: t("Idle", "Đứng") }, Show { view: None, cast: Cast::Pip, clip: "Run", bend: Bend::No, good: None, say: t("Run", "Chạy") }, Show { view: None, cast: Cast::Pip, clip: "Jump", bend: Bend::No, good: None, say: t("Jump", "Nhảy") }],
        steps: &[
            s(Save, t("Save first", "Lưu trước đã"), t("Press Ctrl+S.", "Nhấn Ctrl+S."), t("Then a later change is only two keys away from the game.", "Để sau này có sửa gì, chỉ cần hai phím là vào game.")),
            s(Godot, t("Send him over", "Gửi Pip sang"), t("Press Send to Godot at the top right and choose the folder of your game, the one that holds project.godot.", "Bấm Gửi sang Godot ở góc trên bên phải và chọn thư mục game của bạn, thư mục có file project.godot."), t("No game yet? Make an empty project in Godot first. Changed something later? Send again: the new Pip takes the old one's place.", "Chưa có game? Tạo một dự án trống trong Godot trước. Sau này sửa gì, cứ gửi lại: Pip mới thay chỗ Pip cũ.")),
            s(Script, t("Let him run", "Cho Pip chạy nhảy"), t("In Godot make a new 2D scene with a CharacterBody2D. Give it a CollisionShape2D, and drag the Pip scene onto it. Put the script below on the CharacterBody2D, add some floor, press F6. Arrows walk, Shift runs, Space jumps, X hits.", "Trong Godot, tạo scene 2D mới với một CharacterBody2D. Thêm CollisionShape2D cho nó, và kéo scene của Pip thả vào. Gắn script bên dưới vào CharacterBody2D, thêm nền đất, nhấn F6. Mũi tên để đi, Shift để chạy, Space để nhảy, X để đánh."),
                t("The speeds in the script are measured from the finished Pip's feet, so they do not slide. If you changed the steps, change the numbers until they stick.", "Tốc độ trong script được đo từ bước chân của Pip mẫu, nên chân không bị trượt. Nếu bạn đã đổi bước chân, hãy chỉnh số cho tới khi chân bám đất.")),
        ],
        end: t("That is a game character, made by you from bare pictures. Now do it with one from Smock.", "Đó là một nhân vật game do chính bạn làm từ những tấm hình rời. Giờ hãy làm lại với nhân vật của bạn từ Smock."),
    },
];

/// The script of the last lesson. The speeds are filled in from Pip's own steps.
pub const SCRIPT: &str = include_str!("pip.gd");
