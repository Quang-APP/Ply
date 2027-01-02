//! The chapters of the course. The first is Pip's own (pip_plan.rs); the ones here each bring a figure that is
//! ready but for the one thing the lesson is about.
use super::cast::Cast;
use super::pip_plan::{s, t, Ask::*, Bend, Chapter, Lesson, Show, LEGS, PIP, TOP};
use super::Text;
use ply::clips::Speed as How;

const fn show(cast: Cast, clip: &'static str, bend: Bend, good: Option<bool>, say: Text) -> Show { Show { cast, clip, bend, good, say, view: None } }
const fn near(cast: Cast, clip: &'static str, bend: Bend, good: Option<bool>, say: Text, view: [f32; 3]) -> Show { Show { cast, clip, bend, good, say, view: Some(view) } }
const YES: Option<bool> = Some(true);
const NO: Option<bool> = Some(false);
/// Close to Pip's face.
const CLOSE: [f32; 3] = [345., 390., 470.];
/// His head, with room for a hat that comes off.
const HAT: [f32; 3] = [335., 560., 480.];

pub const CHAPTERS: &[Chapter] = &[
    Chapter { name: t("Bring Pip to life", "Làm cho Pip sống dậy"), line: t("From bare pictures into your game", "Từ những tấm hình rời tới khi vào game"), face: show(Cast::Pip, "Run", Bend::No, None, t("Run", "Chạy")), lessons: PIP },
    Chapter { name: t("Give Pip a soul", "Cho Pip có hồn"), line: t("Blink, magic, pain and a bad day", "Chớp mắt, phép thuật, đau và một ngày buồn"), face: show(Cast::Moods, "Magic", Bend::No, None, t("Magic", "Phép thuật")), lessons: SOUL },
    Chapter { name: t("Soft as slime", "Mềm như slime"), line: t("One picture that squashes and stretches", "Một tấm hình biết nhún và giãn"), face: show(Cast::Slime, "Hop", Bend::No, None, t("Hop", "Nhảy")), lessons: SLIME },
    Chapter { name: t("Tricks of the trade", "Mẹo nhà nghề"), line: t("Work that Ply can do for you", "Những việc để Ply làm thay bạn"), face: show(Cast::Dragon, "Fly", Bend::No, None, t("Fly", "Bay")), lessons: TRICKS },
    Chapter { name: t("Two moves at once", "Hai động tác một lúc"), line: t("Mix the clips you already have", "Ghép những clip bạn đã có"), face: show(Cast::Mix, "Run and hit", Bend::No, None, t("Run and hit", "Vừa chạy vừa đánh")), lessons: MIX },
    Chapter { name: t("Your own drawings", "Hình bạn tự vẽ"), line: t("Cut, tie, fix and show around", "Cắt, gắn, sửa rồi đem khoe"), face: show(Cast::CatWalk, "Walk", Bend::No, None, t("Walk", "Đi")), lessons: OWN },
];

const SOUL: &[Lesson] = &[
    Lesson {
        id: "mood-blink", cast: Cast::Moods, name: t("He blinks", "Pip chớp mắt"),
        goal: t("One tenth of a second that makes him alive.", "Một phần mười giây làm cậu sống hẳn lên."),
        idea: t("Cover the right picture with your hand and look at the left one for a while. He stares. We forgive a face many things, but not open eyes that never close.",
            "Lấy tay che hình bên phải và nhìn hình bên trái một lúc. Cậu cứ trừng trừng. Một khuôn mặt vẽ đơn giản cỡ nào cũng được, nhưng mắt mở hoài không khép thì thấy ghê ngay."),
        shows: &[near(Cast::Moods, "Idle", Bend::Stare, NO, t("Staring", "Trừng trừng"), CLOSE), near(Cast::Moods, "Idle", Bend::No, YES, t("Blinking", "Có chớp mắt"), CLOSE)],
        steps: &[
            s(Swap("Idle", "Head", 1.4, "Eyes closed"), t("Close his eyes", "Nhắm mắt lại"), t("Go to 1.40 s. On the right open Slots and click Head. In the list next to the small picture choose Eyes closed.", "Tới giây 1,40. Bên phải mở tab Slot, bấm Head. Ở ô cạnh hình tấm ảnh nhỏ, chọn Eyes closed."),
                t("One slot can hold several pictures, and an animation can switch between them. Nothing turns or slides: from this frame on it is simply the other head.", "Một slot chứa được nhiều tấm hình, và hoạt ảnh đổi qua lại giữa chúng. Không có gì xoay hay trượt: từ khung này trở đi, đó là cái đầu khác.")),
            s(Swap("Idle", "Head", 1.5, "Head"), t("And open them again", "Rồi mở ra"), t("Go to 1.50 s, three frames later. Choose Head in the same list.", "Tới giây 1,50, tức là ba khung sau. Chọn Head trong ô đó."),
                t("Three or four frames is a blink. Ten is a tired man. You have just changed who he is with two numbers.", "Ba bốn khung là chớp mắt. Mười khung là người đang buồn ngủ. Chỉ hai con số là đổi cả tính cách.")),
            s(Play("Idle"), t("Look him in the eye", "Nhìn thẳng vào mắt Pip"), t("Press Space and wait for it.", "Nhấn Space và chờ."),
                t("Two heads are enough to start with. Draw a third one that laughs, and he can react to everything.", "Hai cái đầu là đủ để bắt đầu. Vẽ thêm cái thứ ba biết cười, là cậu phản ứng được với mọi chuyện.")),
        ],
        end: t("In Setup a new face is one button: click the slot Head, then Add alternate at the bottom of its panel.", "Muốn thêm mặt mới: ở Thiết lập, bấm slot Head, rồi bấm Thêm ảnh thay thế ở cuối bảng bên phải."),
    },
    Lesson {
        id: "mood-magic", cast: Cast::Moods, name: t("Light from the staff", "Ánh sáng từ cây gậy"),
        goal: t("A glow that grows, shines and fades away.", "Một quầng sáng lớn dần, rực lên rồi tan đi."),
        idea: t("An effect is a picture like any other. Two things bring it to life: how much of it you can see, and how big it is. Change both at the same time and a flat yellow spot becomes magic.",
            "Hiệu ứng cũng chỉ là một tấm hình như mọi tấm khác. Hai thứ làm nó sống: nhìn thấy nó rõ cỡ nào, và nó to cỡ nào. Đổi cả hai cùng lúc là một đốm vàng phẳng thành phép thuật."),
        shows: &[show(Cast::Moods, "Magic", Bend::NoLight, NO, t("He only waves", "Chỉ là giơ gậy"), ), show(Cast::Moods, "Magic", Bend::No, YES, t("He does magic", "Làm phép thật"))],
        steps: &[
            s(Fade("Magic", "Light", 0.4, 0.85, 1.), t("Let it shine", "Cho nó sáng lên"), t("Go to 0.40 s. In Slots click Light. Next to the small palette pull the bar all the way to the right.", "Tới giây 0,40. Trong tab Slot bấm Light. Ở hàng có hình bảng pha màu, kéo thanh trượt sang phải hết cỡ."),
                t("That bar is how solid the picture is. The light was there all along, only nobody could see it. Ply fades it in from 0.00 s by itself.", "Thanh đó là độ đậm nhạt của hình. Ánh sáng vốn đã ở đó, chỉ là không ai thấy. Từ giây 0,00 tới đây, Ply tự cho nó hiện dần.")),
            s(Fade("Magic", "Light", 0.9, 0., 0.1), t("Let it fade", "Cho nó tan đi"), t("Go to 0.90 s and pull the same bar all the way to the left.", "Tới giây 0,90 và kéo cũng thanh đó sang trái hết cỡ."),
                t("Coming is quick, going takes longer. Every flash, spark and explosion is built like this.", "Đến thì nhanh, đi thì chậm. Tia chớp, tia lửa, vụ nổ nào cũng làm theo kiểu này.")),
            s(Size("Magic", 0., "Light"), t("Start as a spark", "Bắt đầu từ một đốm"), t("Go to 0.00 s, open Bones and click Light. In the fields next to the scale icon type X 0.2 and Y 0.2.", "Về giây 0,00, mở tab Xương và bấm Light. Ở hai ô cạnh mũi tên chéo, gõ X 0.2 và Y 0.2."),
                t("1 is the size you drew. 0.2 is a fifth of it.", "1 là cỡ bạn đã vẽ. 0.2 là một phần năm.")),
            s(Size("Magic", 0.4, "Light"), t("And burst", "Rồi bừng lên"), t("Go to 0.40 s and type X 1.3 and Y 1.3.", "Tới giây 0,40, gõ X 1.3 và Y 1.3."),
                t("A little bigger than drawn. What pops should go over the top.", "Hơi to hơn lúc vẽ. Thứ gì bung ra thì phải quá tay một chút mới đã.")),
            s(Swap("Magic", "Head", 0.4, "Wow"), t("He is amazed himself", "Chính Pip cũng ngạc nhiên"), t("Still at 0.40 s, click the slot Head and choose Wow. You know this one.", "Vẫn ở giây 0,40, bấm slot Head và chọn Wow. Cái này bạn biết rồi."),
                t("The player looks at the face first, always. If the face does not care about the magic, neither will he.", "Người chơi luôn nhìn mặt trước. Nếu mặt Pip dửng dưng với phép thuật thì người chơi cũng vậy.")),
            s(Swap("Magic", "Head", 0.9, "Head"), t("Calm down", "Bình tĩnh lại"), t("At 0.90 s choose Head again.", "Ở giây 0,90 chọn lại Head."), t("The face changes back when the light is gone.", "Mặt trở lại như thường khi ánh sáng đã tắt.")),
            s(Play("Magic"), t("Cast it", "Làm phép nào"), t("Go to 0.00 s and press Space.", "Về giây 0,00 và nhấn Space."), t("Too weak? Make the light bigger for a single frame. Too slow? Move the fading closer.", "Thấy yếu? Cho ánh sáng to hơn trong đúng một khung. Thấy chậm? Kéo lúc tan đi lại gần.")),
        ],
        end: t("Smoke, sparks, a shield, a heart over his head: same two tricks, other picture.", "Khói, tia lửa, khiên chắn, trái tim trên đầu: vẫn hai mẹo này, chỉ khác tấm hình."),
    },
    Lesson {
        id: "mood-hurt", cast: Cast::Moods, name: t("Ouch!", "Trúng đòn!"),
        goal: t("A hit that the player can feel.", "Một cú trúng đòn mà người chơi cảm được."),
        idea: t("This clip is over in half a second, and it is the one the player learns from: that hurt, do not do it again. So the pain comes at once, without any windup, and only the way back is slow.",
            "Clip này chỉ nửa giây, nhưng người chơi học từ nó nhiều nhất: đau đấy, đừng làm vậy nữa. Nên cơn đau tới ngay lập tức, không lấy đà, chỉ có lúc gượng dậy là chậm."),
        shows: &[show(Cast::Moods, "Hurt", Bend::Lazy, NO, t("He sinks back", "Ngả ra từ từ")), show(Cast::Moods, "Hurt", Bend::No, YES, t("He is thrown back", "Bị hất ra"))],
        steps: &[
            s(Clip("Hurt", 0.6, false), t("Make the clip", "Tạo clip"), t("Press + next to the list of clips. Type Hurt, set the duration to 0.6 and press Create.", "Bấm + cạnh danh sách clip. Gõ Hurt, đặt thời lượng 0.6 rồi bấm Tạo."),
                t("He is hurt once, so this clip does not loop. Ply knows that from the name.", "Mỗi lần trúng chỉ đau một lần, nên clip không lặp. Ply nhìn tên là biết.")),
            s(Place("Hurt", 0.1, "Hips"), t("Knock him back", "Hất lùi ra sau"), t("Go to 0.10 s. Hold Shift and drag the hips to the left and a little down, onto the shadow.", "Tới giây 0,10. Giữ Shift và kéo hông sang trái, hơi xuống, cho khớp bóng."),
                t("0.10 s is three frames after nothing happened. That is why it hurts.", "0,10 giây là ba khung sau khi chưa có gì xảy ra. Vì vậy mới thấy đau.")),
            s(Pose("Hurt", 0.1, LEGS), t("Knees give way", "Khuỵu gối"), t("Near leg forward, both knees soft.", "Chân gần đưa ra trước, hai gối chùng xuống."),
                t("The feet cannot run away as fast as the chest is hit, so they stay in front of him.", "Ngực bị hất đi quá nhanh, chân chưa kịp theo nên còn ở phía trước.")),
            s(Pose("Hurt", 0.1, TOP), t("Everything else flies", "Phần còn lại bay theo"), t("Chest far back, chin down, both arms thrown forward.", "Ngực ngả hẳn ra sau, cằm gập xuống, hai tay văng ra trước."),
                t("Chest and arms go opposite ways. That line from the hands over the back to the feet is what reads as a blow.", "Ngực đi một đường, tay đi một nẻo. Đường cong từ tay qua lưng tới chân là thứ làm người ta thấy ngay một cú đòn.")),
            s(Paste("Hurt", 0., 0.6, false), t("Get up again", "Đứng dậy"), t("Ctrl+C at 0.00 s, then Ctrl+V at 0.60 s.", "Ctrl+C ở giây 0,00, rồi Ctrl+V ở giây 0,60."),
                t("Three frames to fall, fifteen to recover.", "Ngã trong ba khung, gượng dậy trong mười lăm khung.")),
            s(Swap("Hurt", "Head", 0., "Ouch"), t("The face first", "Mặt nhăn ngay"), t("Go to 0.00 s, click the slot Head and choose Ouch.", "Về giây 0,00, bấm slot Head và chọn Ouch."),
                t("The face changes on the very first frame, before the body has moved at all.", "Mặt đổi ngay khung đầu tiên, trước cả khi người kịp nhúc nhích.")),
            s(Swap("Hurt", "Head", 0.4, "Head"), t("He pulls himself together", "Lấy lại tinh thần"), t("At 0.40 s choose Head.", "Ở giây 0,40 chọn Head."), t("A little before he stands again. The eyes are always ahead of the body.", "Sớm hơn lúc đứng thẳng một chút. Mắt luôn đi trước người.")),
            s(Play("Hurt"), t("Hit him a few times", "Đánh thử vài lần"), t("Go to 0.00 s and press Space.", "Về giây 0,00 và nhấn Space."), t("In the game, add a tiny shake of the camera at the same moment. That is half of the punch.", "Trong game, rung nhẹ camera đúng lúc này. Một nửa cú đau nằm ở đó.")),
        ],
        end: t("Idle, walk, run, jump, attack, hurt: with these six an enemy is complete too.", "Đứng, đi, chạy, nhảy, đánh, trúng đòn: đủ sáu clip này là làm được cả kẻ địch."),
    },
    Lesson {
        id: "mood-sad", cast: Cast::Moods, name: t("The same walk, a bad day", "Vẫn dáng đi đó, một ngày buồn"),
        goal: t("Make a second walk in two minutes, out of the first.", "Làm dáng đi thứ hai trong hai phút, từ dáng đi đầu."),
        idea: t("You do not start from nothing for every mood. Take the walk you have, slow it down, let the head hang. The legs do the same as before, and still it is another person who walks there.",
            "Không cần làm lại từ đầu cho mỗi tâm trạng. Lấy dáng đi đã có, cho chậm lại, cho đầu gục xuống. Chân vẫn bước y như cũ, mà nhìn như một người khác."),
        shows: &[show(Cast::Moods, "Walk", Bend::No, None, t("A good day", "Ngày vui")), show(Cast::Moods, "Sad", Bend::No, None, t("A bad day", "Ngày buồn"))],
        steps: &[
            s(Copy("Walk", "Sad"), t("Copy the walk", "Chép dáng đi"), t("Next to the name Walk press the button with the sliders, then Duplicate this animation. Press the same button again and type Sad as its name.", "Cạnh tên Walk, bấm nút có hình thanh trượt, chọn Nhân bản hoạt ảnh này. Bấm lại nút đó và gõ tên Sad."),
                t("The old walk stays as it is. Whatever you do now happens to the copy.", "Dáng đi cũ vẫn còn nguyên. Từ giờ bạn chỉ sửa trên bản sao.")),
            s(Long("Sad", 1.2), t("Slow it down", "Cho chậm lại"), t("In the same little window, under Speed of the whole animation, set the length to 1.2 s.", "Cũng trong cửa sổ nhỏ đó, ở mục Tốc độ của cả hoạt ảnh, đặt độ dài 1.2 giây."),
                t("All keys move apart evenly. In the game he has to go slower too, or his feet slide.", "Mọi key giãn ra đều nhau. Trong game cũng phải cho Pip đi chậm lại, không thì chân bị trượt.")),
            s(Bow("Sad"), t("Let him hang", "Cho gục xuống"), t("In the list of keys drag a box around all diamonds in the rows Chest and Head, and press Delete. Then, at 0.00 s, drag the chest and the head forward and down.", "Trong bảng key, kéo một khung quanh mọi viên kim cương ở hàng Chest và Head, nhấn Delete. Rồi ở giây 0,00 kéo ngực và đầu cúi về trước."),
                t("The happy walk nods with every step. Someone who is sad does not: one pose, held all the way.", "Dáng đi vui thì đầu gật theo từng bước. Người buồn thì không: chỉ một dáng, giữ nguyên suốt.")),
            s(Swap("Sad", "Head", 0., "Sad"), t("And the face", "Và khuôn mặt"), t("Still at 0.00 s, click the slot Head and choose Sad.", "Vẫn ở giây 0,00, bấm slot Head và chọn Sad."), t("The body has told the story already. The face only signs it.", "Cơ thể đã kể xong câu chuyện. Khuôn mặt chỉ ký tên vào.")),
            s(Play("Sad"), t("Poor Pip", "Tội nghiệp Pip"), t("Press Space.", "Nhấn Space."), t("Lean the chest back and speed it up instead, and he is proud. Same legs again.", "Nếu ngả ngực ra sau và cho nhanh lên, cậu thành kiêu hãnh. Vẫn đôi chân đó.")),
        ],
        end: t("Tired, sneaking, proud, scared: every one of them is a copy, a speed and one pose.", "Mệt, rón rén, kiêu hãnh, sợ hãi: mỗi kiểu chỉ là một bản sao, một tốc độ và một dáng."),
    },
];

const SLIME: &[Lesson] = &[
    Lesson {
        id: "slime-hop", cast: Cast::SlimeStiff, name: t("A hop with weight", "Cú nhảy có sức nặng"),
        goal: t("One picture, one bone, and it is alive.", "Một tấm hình, một khúc xương, và nó sống."),
        idea: t("Squash and stretch is the oldest trick of animation. Low and wide when it lands, tall and thin when it flies. It must stay the same amount of slime: when it gets lower, it gets wider.",
            "Nhún và giãn (squash and stretch) là mẹo lâu đời nhất của hoạt hình. Chạm đất thì bẹt và rộng, bay lên thì cao và ốm. Lượng slime phải giữ nguyên: đã thấp đi thì phải rộng ra."),
        shows: &[show(Cast::Slime, "Hop", Bend::Stone, NO, t("A stone", "Như cục đá")), show(Cast::Slime, "Hop", Bend::No, YES, t("A slime", "Như slime"))],
        steps: &[
            s(Clip("Hop", 1., true), t("Make the clip", "Tạo clip"), t("Press Animate at the top. Type Hop, set the duration to 1 and press Create.", "Bấm Hoạt ảnh ở thanh trên. Gõ Hop, đặt thời lượng 1 rồi bấm Tạo."), t("It starts and ends at rest, so it can hop forever.", "Bắt đầu và kết thúc đều ở dáng nghỉ, nên nó nhảy hoài được.")),
            s(Size("Hop", 0.2, "Slime"), t("Crouch", "Nhún xuống"), t("Go to 0.20 s and click the bone Slime. In the fields next to the scale icon type X 0.72 and Y 1.25.", "Tới giây 0,20 và bấm xương Slime. Ở hai ô cạnh mũi tên chéo, gõ X 0.72 và Y 1.25."),
                t("X runs along the bone, and this bone stands upright: X is how tall it is, Y how wide.", "X là chiều dọc theo xương, mà khúc xương này dựng đứng: X là bề cao, Y là bề rộng.")),
            s(Place("Hop", 0.45, "Slime"), t("Up it goes", "Bay lên"), t("Go to 0.45 s. Hold Shift and drag the slime up to the shadow.", "Tới giây 0,45. Giữ Shift và kéo slime lên cho khớp bóng."), t("Shift moves a part instead of turning it.", "Giữ Shift thì phần đó di chuyển thay vì xoay.")),
            s(Size("Hop", 0.45, "Slime"), t("Long in the air", "Dài ra trên không"), t("Still at 0.45 s type X 1.18 and Y 0.86.", "Vẫn ở giây 0,45, gõ X 1.18 và Y 0.86."), t("Look at the shadow: it is as if the slime was pulled upwards out of its puddle.", "Nhìn cái bóng: như thể slime bị kéo lên khỏi vũng của nó.")),
            s(Paste("Hop", 0.2, 0.7, false), t("Splat", "Bẹp xuống"), t("Ctrl+C at 0.20 s, then Ctrl+V at 0.70 s.", "Ctrl+C ở giây 0,20, rồi Ctrl+V ở giây 0,70."), t("Landing looks like the crouch. One pose, used twice.", "Lúc đáp xuống giống hệt lúc nhún. Một dáng dùng hai lần.")),
            s(Paste("Hop", 0., 1., false), t("Back to rest", "Về dáng nghỉ"), t("Ctrl+C at 0.00 s, then Ctrl+V at 1.00 s.", "Ctrl+C ở giây 0,00, rồi Ctrl+V ở giây 1,00."), t("The same pose at both ends closes the loop.", "Hai đầu cùng một dáng thì vòng lặp mới khép.")),
            s(Speed("Hop", Some(0.2), How::SlowEnd), t("Shoot up, then float", "Vọt lên rồi lơ lửng"), t("Go to 0.20 s. Click the button with the two diamonds above the keys and choose Slow end.", "Tới giây 0,20. Bấm nút có hai viên kim cương phía trên bảng key, chọn Chậm lúc cuối."), t("Fast off the ground, slower and slower towards the top.", "Rời đất thật nhanh, càng lên cao càng chậm.")),
            s(Speed("Hop", Some(0.45), How::SlowStart), t("And fall", "Rồi rơi"), t("Go to 0.45 s and choose Slow start.", "Tới giây 0,45 và chọn Chậm lúc đầu."), t("Falling starts gently and gets faster. Without these two keys the slime rides an elevator.", "Rơi thì bắt đầu nhẹ rồi nhanh dần. Thiếu hai key này, slime như đi thang máy.")),
            s(Play("Hop"), t("Hop, hop", "Nhảy, nhảy"), t("Press Space.", "Nhấn Space."), t("Try 0.5 and 1.6 for the crouch. Too much is often just right for a slime.", "Thử 0.5 và 1.6 cho dáng nhún xem. Với slime, hơi quá tay lại hay vừa đẹp.")),
        ],
        end: t("A ball, a coin, a frog, a button in your menu: everything gets better with a little squash.", "Quả bóng, đồng xu, con ếch, cả cái nút trong menu: thứ gì cũng hay hơn khi biết nhún một chút."),
    },
    Lesson {
        id: "slime-net", cast: Cast::SlimeStiff, name: t("A picture that bends", "Tấm hình biết cong"),
        goal: t("Lay a net over the slime, so several bones can pull at it.", "Phủ một tấm lưới lên slime, để nhiều xương cùng kéo được nó."),
        idea: t("A plain picture is a card: it can turn and grow, but it never bends. With a net over it, it becomes rubber. Each crossing of the net follows the bones close to it, and the drawing in between is pulled along.",
            "Một tấm hình thường giống miếng bìa: xoay được, to nhỏ được, nhưng không cong. Phủ lưới lên thì nó thành cao su. Mỗi mắt lưới đi theo những khúc xương ở gần, phần hình ở giữa bị kéo theo."),
        shows: &[show(Cast::SlimeStiff, "Wobble", Bend::No, NO, t("A card", "Miếng bìa")), show(Cast::Slime, "Wobble", Bend::No, YES, t("Rubber", "Cao su"))],
        steps: &[
            s(Net("Slime"), t("Lay the net", "Phủ lưới"), t("Press Setup at the top. In Slots click Slime, press M, then Auto-fit mesh on the right.", "Bấm Thiết lập ở thanh trên. Trong tab Slot bấm Slime, nhấn M, rồi bấm Khớp lưới tự động ở bên phải."), t("Ply follows the outline of your drawing and fills it with small triangles. More triangles bend softer, fewer run faster.", "Ply đi theo đường viền hình vẽ và lấp đầy bằng những tam giác nhỏ. Nhiều tam giác thì cong mềm hơn, ít thì chạy nhẹ hơn.")),
            s(Soft("Slime"), t("Hand it to the bones", "Giao cho các xương"), t("Press Weights on the right, then the icon with the little weight: Auto weight.", "Bấm Trọng số ở bên phải, rồi bấm biểu tượng quả cân nhỏ: Tự gán trọng số."), t("Every point now knows how much each of the three bones may pull at it. The colours show it for the bone chosen above.", "Giờ mỗi điểm đều biết từng khúc trong ba xương được kéo nó bao nhiêu. Màu trên hình cho thấy điều đó với khúc xương đang chọn.")),
            s(Play("Wobble"), t("Shake it", "Lắc thử"), t("Press Animate, choose Wobble in the list of clips, then Space.", "Bấm Hoạt ảnh, chọn Wobble trong danh sách clip, rồi nhấn Space."), t("These keys were there before, and nothing moved: the bones swung, but the card did not care.", "Mấy key này vốn đã có sẵn mà trước đó chẳng có gì động đậy: xương đung đưa, nhưng miếng bìa không quan tâm.")),
            s(Sway("Middle"), t("Let it jiggle", "Cho nó núng nính"), t("Click the bone Middle. Further down, under Sway, press Hair.", "Bấm xương Middle. Kéo xuống mục Đung đưa, bấm Tóc."), t("Together, net and sway make jelly. Every hop from the last lesson now wobbles on for a moment.", "Lưới cộng với đung đưa là ra thạch rau câu. Cú nhảy ở bài trước giờ đáp xuống rồi còn rung thêm một lúc.")),
            s(Play("Hop"), t("Hop again", "Nhảy lại"), t("Press Animate, choose Hop and press Space.", "Bấm Hoạt ảnh, chọn Hop rồi nhấn Space."), t("You have not keyed any of that wobble.", "Cái rung đó bạn không hề đặt key nào.")),
        ],
        end: t("Capes, tails, grass, flags, a belly: one picture, a net, two or three bones.", "Áo choàng, đuôi, cỏ, lá cờ, cái bụng: một tấm hình, một tấm lưới, hai ba khúc xương."),
    },
    Lesson {
        id: "slime-face", cast: Cast::SlimeMelt, name: t("Keep the face in shape", "Giữ cho mặt không méo"),
        goal: t("Paint which bone holds the face.", "Tô cho một khúc xương giữ lấy khuôn mặt."),
        idea: t("Auto weight does not know what a face is. It spreads the eyes and the mouth over two bones, and when they bend apart the smile is pulled crooked. Soft body, firm face: that is what we want.",
            "Ply tự chia điểm cho xương nhưng không biết đâu là khuôn mặt. Mắt và miệng bị chia cho hai xương, khi hai xương lệch nhau thì nụ cười méo đi. Thân mềm, mặt chắc: đó là điều ta muốn."),
        shows: &[show(Cast::SlimeMelt, "Wobble", Bend::No, NO, t("The smile slips", "Nụ cười bị méo")), show(Cast::Slime, "Wobble", Bend::No, YES, t("The smile stays", "Nụ cười giữ nguyên"))],
        steps: &[
            s(Scrub("Wobble", 0.24, 0.36), t("Look closely", "Nhìn thật kỹ"), t("Choose Wobble and drag along the numbers to 0.30 s. Compare the two eyes.", "Chọn Wobble và kéo trên hàng số tới giây 0,30. So hai con mắt với nhau."), t("The upper eye leans more than the lower one. Small, but it makes him look drunk.", "Con mắt nằm cao hơn bị nghiêng nhiều hơn con kia. Chỉ chút xíu thôi mà trông như say rượu.")),
            s(Face("Slime"), t("Paint the face", "Tô khuôn mặt"), t("Press Setup, click the slot Slime, press M, then Weights. Choose the bone Middle and the brush, set Radius to 60 and Strength to 1, and paint inside the dashed line.", "Bấm Thiết lập, bấm slot Slime, nhấn M, rồi Trọng số. Chọn xương Middle và cây cọ, đặt Bán kính 60, Cường độ 1, rồi tô bên trong đường đứt nét."),
                t("Yellow belongs to this bone completely, blue not at all. The eraser takes away, the waves make a hard edge soft again.", "Vàng là hoàn toàn thuộc về xương này, xanh là không hề. Cục tẩy để bớt đi, ba đường lượn sóng để làm mềm chỗ gấp.")),
            s(Play("Wobble"), t("He is sober again", "Tỉnh táo rồi"), t("Press Animate, choose Wobble, press Space.", "Bấm Hoạt ảnh, chọn Wobble, nhấn Space."), t("The body bends around the face, and the face only leans.", "Thân cong quanh khuôn mặt, còn mặt chỉ nghiêng theo.")),
        ],
        end: t("The same for a badge on a shirt, a knee plate, a belt: what is hard belongs to one bone.", "Huy hiệu trên áo, miếng giáp gối, thắt lưng cũng vậy: thứ gì cứng thì giao hẳn cho một xương."),
    },
    Lesson {
        id: "slime-spikes", cast: Cast::Slime, name: t("Out come the spikes", "Gai chĩa ra"),
        goal: t("Move single points of the net, without any bone.", "Dời từng điểm của lưới, không cần xương nào."),
        idea: t("Sometimes a shape has to change in a way no bone can do: spikes shoot out, a cheek bulges, a wave rolls through water. For that an animation can grab the points of the net themselves.",
            "Có lúc hình phải đổi theo kiểu mà không xương nào làm được: gai chĩa ra, má phồng lên, sóng chạy trên mặt nước. Khi đó hoạt ảnh nắm thẳng vào các điểm của lưới."),
        shows: &[show(Cast::Slime, "Spikes", Bend::Bones, NO, t("Only a bump", "Chỉ nhún một cái")), show(Cast::Slime, "Spikes", Bend::No, YES, t("Do not touch", "Đừng có đụng vào"))],
        steps: &[
            s(Dent("Spikes", 0.3, true), t("Pull three spikes", "Kéo ba cái gai"), t("Choose Spikes and go to 0.30 s. Click the slime, press M, and drag the three points of the rim out to 1, 2 and 3.", "Chọn Spikes và tới giây 0,30. Bấm vào slime, nhấn M, rồi kéo ba điểm trên viền ra tới 1, 2 và 3."),
                t("In Animate the net can be pulled without any harm: the slime in Setup stays round. Take the point that lies closest to each number.", "Ở Hoạt ảnh, cứ kéo lưới thoải mái: slime trong Thiết lập vẫn tròn. Với mỗi số, nắm điểm nằm gần nó nhất.")),
            s(Dent("Spikes", 0.15, false), t("Make them shoot", "Cho gai bật ra"), t("Go to 0.15 s. On the right press the round arrow: Reset deform.", "Tới giây 0,15. Bên phải bấm mũi tên vòng tròn: Đặt lại biến dạng."),
                t("Until 0.15 s nothing, and at 0.30 s all of it. Without this key they would grow slowly from the start, like hair.", "Tới giây 0,15 chưa có gì, tới 0,30 là ra hết. Thiếu key này, gai sẽ mọc từ từ ngay từ đầu, như tóc.")),
            s(Dent("Spikes", 0.8, false), t("Pull them in", "Rút gai vào"), t("Go to 0.80 s and press Reset deform once more.", "Tới giây 0,80 và bấm Đặt lại biến dạng lần nữa."), t("The slime is round again when the clip ends, so every other clip can follow it.", "Hết clip thì slime lại tròn, nên clip nào nối theo sau cũng được.")),
            s(Play("Spikes"), t("Scare someone", "Dọa ai đó đi"), t("Go to 0.00 s and press Space.", "Về giây 0,00 và nhấn Space."), t("The crouch before it is done with the bone. Bones for the big movement, points for the shape: they add up.", "Cái nhún trước đó là do xương. Xương lo chuyển động lớn, điểm lưới lo hình dáng, hai thứ cộng lại với nhau.")),
        ],
        end: t("This costs more than bones in the game, so keep it for moments like this one.", "Cách này nặng hơn xương khi chạy trong game, nên để dành cho những lúc như thế này."),
    },
];

const TRICKS: &[Lesson] = &[
    Lesson {
        id: "trick-feet", cast: Cast::FeetLoose, name: t("Feet that stay on the ground", "Bàn chân dính đất"),
        goal: t("Move the hips, and let the legs work out the rest.", "Bạn chỉ dời hông, chân tự lo phần còn lại."),
        idea: t("Until now you turned the thigh, then the shin, then the foot. For a foot that stands, think the other way round: the foot is where it is, and the leg has to reach it. This is called IK, and the knee finds its own place.",
            "Từ trước tới giờ bạn xoay đùi, rồi cẳng chân, rồi bàn chân. Với bàn chân đang đứng thì nghĩ ngược lại: bàn chân ở yên đó, chân phải tự với tới. Cách này gọi là IK, đầu gối tự tìm chỗ của nó."),
        shows: &[show(Cast::FeetLoose, "Bounce", Bend::No, NO, t("Through the floor", "Lún xuống đất")), show(Cast::Feet, "Bounce", Bend::No, YES, t("The knees bend", "Gối tự cong"))],
        steps: &[
            s(Under("Foot near", "Root"), t("Put the foot on the ground", "Đặt bàn chân xuống đất"), t("Press Setup and click the bone Foot near. Next to the small chain choose Root instead of Lower leg near.", "Bấm Thiết lập và bấm xương Foot near. Cạnh biểu tượng móc xích, đổi Lower leg near thành Root."),
                t("Root is the ground he stands on. The foot no longer hangs on the leg.", "Root là mặt đất Pip đứng. Từ giờ bàn chân không treo vào cẳng chân nữa.")),
            s(Reach("Upper leg near", "Lower leg near", "Foot near"), t("Let the leg reach for it", "Cho chân với tới nó"), t("Open Rules, press + and Two-bone IK. Upper: Upper leg near. Lower: Lower leg near. Target: Foot near. Press Create IK.", "Mở tab Luật, bấm + rồi IK hai xương. Xương trên: Upper leg near. Xương dưới: Lower leg near. Mục tiêu: Foot near. Bấm Tạo IK."),
                t("If the knee jumps to the wrong side, use Bend − and Bend + below. You only decide this once.", "Nếu đầu gối nhảy sang phía sai, dùng hai nút Gập − và Gập + bên dưới. Chỉ phải chọn một lần.")),
            s(Under("Foot far", "Root"), t("The other foot", "Bàn chân kia"), t("The bone Foot far, next to the chain: Root.", "Xương Foot far, cạnh móc xích: Root."), t("The same again. Ply keeps the picture where it was.", "Làm y như vậy. Ply giữ nguyên chỗ của hình.")),
            s(Reach("Upper leg far", "Lower leg far", "Foot far"), t("The other leg", "Chân kia"), t("Rules, +, Two-bone IK: Upper leg far, Lower leg far, Foot far.", "Tab Luật, +, IK hai xương: Upper leg far, Lower leg far, Foot far."), t("Two rules, and the legs are off your list for good.", "Hai luật, và từ nay bạn khỏi lo đôi chân.")),
            s(Play("Bounce"), t("Bend your knees", "Nhún gối"), t("Press Animate and then Space.", "Bấm Hoạt ảnh rồi nhấn Space."), t("In this clip only the hips have keys. Grab them and drag: the feet do not care.", "Trong clip này chỉ có hông là có key. Thử nắm hông mà kéo: bàn chân chẳng hề nhúc nhích.")),
        ],
        end: t("Good for crouching, landing, pushing a crate. For a walk, both ways work: take the one you like.", "Hợp cho lúc ngồi xổm, đáp đất, đẩy thùng hàng. Còn dáng đi thì cách nào cũng được, thích cách nào dùng cách đó."),
    },
    Lesson {
        id: "trick-clothes", cast: Cast::Clothes, name: t("New clothes, same moves", "Áo mới, động tác cũ"),
        goal: t("Dress him as a fire wizard without touching a single key.", "Cho Pip thành pháp sư lửa mà không đụng tới key nào."),
        idea: t("A skin is a list: in this slot, wear that picture. Bones and animations stay the same. Draw one enemy in three colours, and you have three enemies who can all do everything.",
            "Skin là một danh sách: ở slot này, mặc tấm hình kia. Xương và hoạt ảnh giữ nguyên. Vẽ một kẻ địch với ba bộ màu là có ba kẻ địch, con nào cũng làm được mọi động tác."),
        shows: &[show(Cast::Clothes, "Run", Bend::No, None, t("Water", "Pháp sư nước")), show(Cast::Fire, "Run", Bend::No, None, t("Fire", "Pháp sư lửa"))],
        steps: &[
            s(On("Fire"), t("Look at the half-done skin", "Xem bộ đồ còn dở"), t("Press Setup, open Skins and click Fire.", "Bấm Thiết lập, mở tab Skin và bấm Fire."), t("Sleeves and trousers are on already. Hat and shirt are still blue.", "Tay áo và quần đã xong. Mũ và áo thì còn xanh.")),
            s(Wear("Fire", "Hat", "Red hat"), t("The hat", "Cái mũ"), t("In the list on the right find Hat and choose Red hat instead of Use base attachment.", "Trong danh sách bên phải, tìm Hat và đổi Dùng ảnh gắn gốc thành Red hat."), t("The new picture has the same size as the old one, so it sits where the old one sat.", "Hình mới có cùng kích thước với hình cũ, nên nó nằm đúng chỗ hình cũ.")),
            s(Wear("Fire", "Hat tip", "Red hat tip"), t("Its tip", "Chóp mũ"), t("The same for Hat tip: Red hat tip.", "Làm vậy với Hat tip: Red hat tip."), t("The tip still swings. Sway belongs to the bone, not to the picture.", "Chóp mũ vẫn đung đưa. Đung đưa là của xương, không phải của hình.")),
            s(Wear("Fire", "Body", "Orange shirt"), t("The shirt", "Cái áo"), t("And for Body: Orange shirt.", "Và Body: Orange shirt."), t("In Smock this is quick work: copy the file, paint the parts in another colour.", "Trong Smock việc này rất nhanh: chép file ra, tô lại các phần bằng màu khác.")),
            s(Play("Run"), t("Run in red", "Chạy trong bộ đồ đỏ"), t("Press Animate, choose Run and press Space.", "Bấm Hoạt ảnh, chọn Run rồi nhấn Space."), t("You have never animated this wizard.", "Cậu pháp sư này bạn chưa từng làm hoạt ảnh bao giờ.")),
        ],
        end: t("In Godot one line changes his clothes in the middle of a run: $Pip.set_skin(\"Fire\")", "Trong Godot, một dòng là thay đồ ngay giữa lúc đang chạy: $Pip.set_skin(\"Fire\")"),
    },
    Lesson {
        id: "trick-fireflies", cast: Cast::Orbit, name: t("Fireflies around him", "Đom đóm bay quanh"),
        goal: t("Three fireflies, one ring, two keys.", "Ba con đom đóm, một cái vòng, hai key."),
        idea: t("To key three things on a circle by hand is punishment. Draw the way once as a path, put the fireflies on it like beads on a string, and pull the string.",
            "Tự đặt key cho ba thứ bay vòng tròn là cực hình. Hãy vẽ đường bay một lần, xâu đom đóm vào như hạt cườm trên sợi dây, rồi kéo sợi dây."),
        shows: &[show(Cast::Orbit, "Idle", Bend::No, None, t("Two keys do all of this", "Chỉ hai key là được vậy"))],
        steps: &[
            s(Follow("Firefly 2", 0.33), t("Thread the second one", "Xâu con thứ hai"), t("Press Setup, open Rules and click Ring. Far down on the right press Add follower. Ply picks Firefly 2 by itself. Set its Path position to 0.33.", "Bấm Thiết lập, mở tab Luật và bấm Ring. Kéo xuống cuối cột bên phải, bấm Thêm xương: Ply tự chọn Firefly 2. Đặt Vị trí trên đường là 0.33."),
                t("0 is where the ring begins, 1 is once around. A third of the way is 0.33.", "0 là đầu vòng, 1 là hết một vòng. Một phần ba vòng là 0.33.")),
            s(Follow("Firefly 3", 0.67), t("And the third", "Và con thứ ba"), t("Press Add follower again: Firefly 3, at 0.67.", "Bấm Thêm xương lần nữa: Firefly 3, vị trí 0.67."), t("Evenly spread, they never bump into each other.", "Chia đều thì chúng không bao giờ đụng nhau.")),
            s(Drive("Ring"), t("A handle for the string", "Tay nắm của sợi dây"), t("Further up, under Position driver, choose the bone Ring.", "Kéo lên trên, ở mục xương điều khiển vị trí, chọn xương Ring."), t("This bone carries no picture. It is a number you can animate: how far the string is pulled.", "Xương này không mang hình nào. Nó là một con số để bạn làm hoạt ảnh: sợi dây được kéo tới đâu.")),
            s(Value("Idle", 2., "Ring"), t("Pull once around", "Kéo đúng một vòng"), t("Press Animate and go to 2.00 s. Click the bone Ring and type X 1.", "Bấm Hoạt ảnh và tới giây 2,00. Bấm xương Ring và gõ X 1."), t("From 0 to 1 is exactly one round, so the end meets the beginning. Type 2 and they fly twice as fast.", "Từ 0 tới 1 là đúng một vòng, nên cuối nối liền đầu. Gõ 2 là chúng bay nhanh gấp đôi.")),
            s(Play("Idle"), t("Turn the lights off", "Tắt đèn đi"), t("Press Space.", "Nhấn Space."), t("Drag the points of the ring in Setup, and all three learn the new way at once.", "Vào Thiết lập kéo các điểm của vòng, cả ba con học đường bay mới ngay lập tức.")),
        ],
        end: t("A moving platform, a train, arrows on a belt, a planet: everything that follows a way.", "Bục di chuyển, đoàn tàu, mũi tên trên băng chuyền, hành tinh: thứ gì đi theo một đường đều làm được."),
    },
    Lesson {
        id: "trick-dragon", cast: Cast::Dragon, name: t("A paper dragon", "Con rồng giấy"),
        goal: t("Ten pieces that move like one animal.", "Mười mảnh mà cử động như một con vật."),
        idea: t("This dragon has ten pieces and no joints between them. They all ride on one curved line, and the line has three handles. You move three things, the dragon moves like a snake.",
            "Con rồng này có mười mảnh và không khớp nào nối chúng. Tất cả nằm trên một đường cong, và đường cong có ba tay nắm. Bạn dời ba chỗ, con rồng uốn như rắn."),
        shows: &[show(Cast::Dragon, "Fly", Bend::No, None, t("Three handles, one curve", "Ba tay nắm, một đường cong"))],
        steps: &[
            s(Place("Fly", 0., "Pull 2"), t("The belly down", "Bụng xuống"), t("The first handle swings already. At 0.00 s click the bone Pull 2, hold Shift and drag it down until the dragon fits the shadow.", "Tay nắm đầu tiên đã đung đưa sẵn. Ở giây 0,00 bấm xương Pull 2, giữ Shift và kéo xuống tới khi rồng khớp bóng."), t("Not one piece has a key of its own, and still they all know where to go.", "Không mảnh nào có key riêng, vậy mà mảnh nào cũng biết phải đi đâu.")),
            s(Place("Fly", 0.8, "Pull 2"), t("The belly up", "Bụng lên"), t("Go to 0.80 s and drag Pull 2 up to the shadow.", "Tới giây 0,80 và kéo Pull 2 lên cho khớp bóng."), t("Half of the clip, the opposite side.", "Nửa clip, phía ngược lại.")),
            s(Place("Fly", 0.4, "Pull 3"), t("The head follows late", "Đầu theo sau"), t("Go to 0.40 s. Drag Pull 3, the handle at the head, down.", "Tới giây 0,40. Kéo Pull 3, tay nắm ở đầu, xuống."), t("Each handle does the same as the one before, a quarter of the clip later. That delay is what the eye sees as a wave.", "Mỗi tay nắm làm giống tay nắm trước nó, chậm hơn một phần tư clip. Chính độ trễ đó làm mắt thấy một làn sóng.")),
            s(Place("Fly", 1.2, "Pull 3"), t("And up again", "Rồi lên lại"), t("Go to 1.20 s and drag Pull 3 up.", "Tới giây 1,20 và kéo Pull 3 lên."), t("Now all three go up and down in turn.", "Giờ cả ba lần lượt lên rồi xuống.")),
            s(Paste("Fly", 0., 1.6, false), t("Close the loop", "Khép vòng lặp"), t("Ctrl+C at 0.00 s, then Ctrl+V at 1.60 s.", "Ctrl+C ở giây 0,00, rồi Ctrl+V ở giây 1,60."), t("The old trick, here as well.", "Vẫn mẹo cũ, ở đây cũng dùng được.")),
            s(Speed("Fly", None, How::Smooth), t("Water instead of stairs", "Như nước, không như bậc thang"), t("Ctrl+A, the button with the two diamonds, Smooth.", "Ctrl+A, bấm nút có hai viên kim cương, chọn Mượt hai đầu."), t("A wave has no corners.", "Sóng thì không có góc nhọn.")),
            s(Play("Fly"), t("Let it fly", "Cho rồng bay"), t("Press Space.", "Nhấn Space."), t("Make the swing of Pull 1 smaller and the one of Pull 3 bigger, and it gets angry.", "Cho Pull 1 đung đưa ít lại và Pull 3 nhiều hơn, con rồng sẽ nổi giận.")),
        ],
        end: t("Snakes, tentacles, a whip, a rope bridge: a row of pieces on one curve.", "Rắn, xúc tu, roi da, cầu dây: một hàng mảnh trên một đường cong."),
    },
    Lesson {
        id: "trick-portal", cast: Cast::PortalOpen, name: t("Through the portal", "Bước ra từ cổng"),
        goal: t("He comes out of thin air.", "Pip xuất hiện từ hư không."),
        idea: t("Magicians hide things behind other things, and so do you. A window tells Ply: show these pictures only in here. Put its edge in the middle of the portal, and he steps out of nowhere.",
            "Ảo thuật gia giấu đồ sau một thứ khác, bạn cũng vậy. Khung cắt nói với Ply: mấy tấm hình này chỉ được hiện ở trong đây. Đặt mép khung ngay giữa cổng, và cậu bước ra từ chỗ không có gì."),
        shows: &[show(Cast::PortalOpen, "Arrive", Bend::No, NO, t("He walks past it", "Đi ngang qua cổng")), show(Cast::Portal, "Arrive", Bend::No, YES, t("He comes out of it", "Từ trong cổng bước ra"))],
        steps: &[
            s(Place("Arrive", 0., "Hips"), t("Start behind the portal", "Bắt đầu phía sau cổng"), t("He walks on the spot. At 0.00 s hold Shift and drag the hips to the left, onto the shadow.", "Pip đang đi tại chỗ. Ở giây 0,00 giữ Shift và kéo hông sang trái, khớp vào bóng."), t("Everything hangs on the hips, so he moves as a whole.", "Mọi thứ đều treo vào hông, nên cả người đi theo.")),
            s(Place("Arrive", 1.6, "Hips"), t("Arrive", "Đến nơi"), t("Go to 1.60 s and drag the hips back to the right, onto the shadow.", "Tới giây 1,60 và kéo hông về bên phải, khớp vào bóng."), t("One straight move while the legs walk. That is how far four steps take him.", "Một đường thẳng trong lúc chân vẫn bước. Bốn bước chân đi được chừng đó.")),
            s(Window("Root", "Scarf end", "Upper arm near"), t("Cut a window", "Đặt khung cắt"), t("Press Setup, open Rules, press + and Clipping window. Mask bone: Root. First slot: Scarf end. Last slot: Upper arm near. Press Create.", "Bấm Thiết lập, mở tab Luật, bấm + rồi Khung cắt. Xương khung cắt: Root. Slot đầu: Scarf end. Slot cuối: Upper arm near. Bấm Tạo."),
                t("All of Pip lies between these two slots. The portal lies behind them, so it stays whole.", "Cả người Pip nằm giữa hai slot này. Cái cổng nằm sau chúng nên không bị cắt.")),
            s(Frame, t("Pull it over him", "Kéo khung trùm lên Pip"), t("Pip is gone, as he should be. A small square appeared where his feet were. Drag its four corners to 1, 2, 3 and 4.", "Pip biến mất, vậy là đúng. Chỗ chân Pip có một ô vuông nhỏ. Kéo bốn góc của nó tới 1, 2, 3 và 4."), t("The left edge runs through the middle of the portal. Left of it he does not exist.", "Mép trái đi qua chính giữa cổng. Bên trái mép đó, Pip không tồn tại.")),
            s(Play("Arrive"), t("Ta-da!", "Tèn ten!"), t("Press Animate, go to 0.00 s and press Space.", "Bấm Hoạt ảnh, về giây 0,00 và nhấn Space."), t("Add the light from the staff lesson, and the scene is ready for your game.", "Thêm ánh sáng ở bài cây gậy nữa là có một cảnh sẵn sàng cho game.")),
        ],
        end: t("A mole out of its hole, a fish in a bowl, a sword drawn from its sheath: always the same window.", "Chuột chũi chui lên khỏi hang, cá trong bể, kiếm rút ra khỏi vỏ: vẫn là cái khung đó."),
    },
];

const MIX: &[Lesson] = &[
    Lesson {
        id: "mix-fade", cast: Cast::Mix, name: t("From run to jump without a jerk", "Từ chạy sang nhảy không giật"),
        goal: t("Let one clip melt into the next.", "Cho clip này hòa dần vào clip kia."),
        idea: t("In the game he can jump at any moment of his run. If the game simply changes the clip, legs and arms leap to new places in one frame. A short fade hides the seam. Here you try out how long it should be.",
            "Trong game, Pip có thể nhảy vào bất cứ lúc nào khi đang chạy. Nếu game đổi clip cái rụp, tay chân nhảy sang chỗ khác chỉ trong một khung. Một đoạn hòa ngắn giấu được mối nối. Ở đây bạn thử xem nên dài bao nhiêu."),
        shows: &[show(Cast::Mix, "Cut", Bend::No, NO, t("A cut", "Đổi cái rụp")), show(Cast::Mix, "Run and jump", Bend::No, YES, t("A fade", "Hòa dần"))],
        steps: &[
            s(NewMix(2.4), t("Open the mixer", "Mở bộ phối"), t("Press F3, then + to make a new mix. Set its Duration to 2.4 s.", "Nhấn F3, rồi bấm + để tạo bản phối mới. Đặt Thời lượng 2.4 giây."), t("The mixer plays clips on top of each other. Your clips themselves are never changed here.", "Bộ phối chạy các clip chồng lên nhau. Bản thân các clip không bao giờ bị sửa ở đây.")),
            s(Layer(0, "Run"), t("Run below", "Chạy ở dưới"), t("In layer 01 choose Run as the clip.", "Ở lớp 01, chọn clip Run."), t("The first layer is the ground everything else lies on.", "Lớp đầu là nền, mọi thứ khác nằm đè lên.")),
            s(Layer(1, "Jump"), t("Jump above", "Nhảy ở trên"), t("Press Add layer, the icon next to the loop. In layer 02 choose Jump.", "Bấm Thêm lớp, biểu tượng cạnh nút lặp. Ở lớp 02, chọn Jump."), t("What lies above covers what lies below.", "Lớp trên che lớp dưới.")),
            s(When(1, 1.2, 2.2), t("Jump in the middle", "Nhảy ở giữa"), t("In layer 02 open the gear. Set Start to 1.2 s and End to 2.2 s.", "Ở lớp 02, mở bánh răng. Đặt Bắt đầu 1.2 giây và Kết thúc 2.2 giây."), t("He runs, jumps for one second, and runs on.", "Pip chạy, nhảy một giây, rồi chạy tiếp.")),
            s(Soften(1, 0.2), t("Melt the seams", "Làm mềm mối nối"), t("In the same window set Fade in to 0.2 s and Fade out to 0.2 s.", "Cũng trong cửa sổ đó, đặt Tăng dần 0.2 giây và Giảm dần 0.2 giây."), t("The slanted edges of the green bar are the fades. For these six frames he does a little of both.", "Hai cạnh xiên của thanh xanh là hai đoạn hòa. Trong sáu khung đó, Pip làm mỗi thứ một chút.")),
            s(PlayMix, t("Watch the seam", "Nhìn mối nối"), t("Press Space and watch his legs at the start of the jump.", "Nhấn Space và nhìn đôi chân lúc bắt đầu nhảy."), t("Under 0.1 s it still jerks, over 0.4 s he becomes sluggish.", "Dưới 0,1 giây thì vẫn giật, trên 0,4 giây thì thành lờ đờ.")),
        ],
        end: t("In Godot the last number is the fade: $Pip.play(\"Jump\", false, 0.2)", "Trong Godot, số cuối cùng là đoạn hòa: $Pip.play(\"Jump\", false, 0.2)"),
    },
    Lesson {
        id: "mix-mask", cast: Cast::Mix, name: t("Hit while running", "Vừa chạy vừa đánh"),
        goal: t("Legs from one clip, arms from another.", "Chân lấy từ clip này, tay lấy từ clip kia."),
        idea: t("You have a run and an attack. Must you now draw an attack while running, one while walking, one in the air? No. Let the attack only have the upper half, and the legs go on with whatever they were doing.",
            "Bạn đã có chạy và đánh. Giờ phải làm thêm đánh lúc chạy, đánh lúc đi, đánh trên không sao? Không cần. Chỉ cho cú đánh dùng nửa thân trên, còn chân cứ tiếp tục việc đang làm."),
        shows: &[show(Cast::Mix, "Whole body", Bend::No, NO, t("He stops to hit", "Khựng lại để đánh")), show(Cast::Mix, "Run and hit", Bend::No, YES, t("He hits and runs on", "Đánh mà vẫn chạy"))],
        steps: &[
            s(Layer(1, "Attack"), t("Lay the attack on top", "Đặt cú đánh lên trên"), t("Press F3. There is a mix with Run in it. Press Add layer, and in layer 02 choose Attack.", "Nhấn F3. Đã có sẵn một bản phối chứa Run. Bấm Thêm lớp, và ở lớp 02 chọn Attack."), t("For now it covers his whole body.", "Lúc này nó đang đè lên cả người.")),
            s(When(1, 0.6, 1.4), t("One hit", "Một cú đánh"), t("Gear of layer 02: Start 0.6 s, End 1.4 s.", "Bánh răng của lớp 02: Bắt đầu 0.6 giây, Kết thúc 1.4 giây."), t("That is exactly as long as the attack takes.", "Vừa đúng thời lượng của cú đánh.")),
            s(PlayMix, t("See what is wrong", "Xem sai ở đâu"), t("Press Space.", "Nhấn Space."), t("When he hits, his legs stop dead. In the game he would slide over the ground like that.", "Lúc đánh, chân đứng khựng lại. Trong game, cậu sẽ trượt trên mặt đất như vậy.")),
            s(Mask(1, "Chest"), t("Only from the chest up", "Chỉ từ ngực trở lên"), t("In layer 02 press the small bone: Bone mask. Click Chest, nothing else.", "Ở lớp 02, bấm khúc xương nhỏ: Mặt nạ xương. Chỉ bấm Chest, không bấm gì thêm."), t("Head and arms hang on the chest, so they come along. Hips and legs belong to the run again.", "Đầu và tay treo vào ngực nên đi theo. Hông và chân trở về với clip chạy.")),
            s(Soften(1, 0.1), t("Soft edges", "Mềm hai đầu"), t("Gear of layer 02: Fade in 0.1 s and Fade out 0.1 s.", "Bánh răng của lớp 02: Tăng dần 0.1 giây và Giảm dần 0.1 giây."), t("A hit should come quickly, so the fade is shorter than for the jump.", "Cú đánh phải tới nhanh, nên đoạn hòa ngắn hơn lúc nhảy.")),
            s(PlayMix, t("Hit and run", "Đánh rồi chạy"), t("Press Space again.", "Nhấn Space lần nữa."), t("The same attack now works while standing, walking, running and in the air. Four clips you do not have to make.", "Cú đánh đó giờ dùng được cả khi đứng, đi, chạy và trên không. Bạn khỏi phải làm bốn clip.")),
        ],
        end: t("In Godot: $Pip.play_mix(\"Run and hit\"). Waving, drinking, reloading work the same way.", "Trong Godot: $Pip.play_mix(\"Run and hit\"). Vẫy tay, uống bình máu, nạp đạn cũng làm y vậy."),
    },
    Lesson {
        id: "mix-aim", cast: Cast::Mix, name: t("Aim anywhere", "Ngắm hướng nào cũng được"),
        goal: t("Three poses that cover every angle between them.", "Ba dáng, đủ cho mọi góc ở giữa."),
        idea: t("He should point the staff where the mouse is. You cannot draw every angle, and you do not have to: make him aim up, ahead and down. Ply blends whatever lies between.",
            "Pip phải chĩa gậy theo con chuột. Không thể làm từng góc một, mà cũng không cần: chỉ làm ngắm lên, ngắm thẳng, ngắm xuống. Mọi góc ở giữa để Ply trộn."),
        shows: &[show(Cast::Mix, "High", Bend::No, None, t("Up", "Lên")), show(Cast::Mix, "Aim", Bend::No, None, t("Ahead", "Thẳng")), show(Cast::Mix, "Low", Bend::No, None, t("Down", "Xuống"))],
        steps: &[
            s(Steer(1, true), t("Aim up", "Ngắm lên"), t("Press F3. Layer 02 is a 2D blend with a little field under it. Drag the dot in the field to the top.", "Nhấn F3. Lớp 02 là Phối 2D, bên dưới có một ô vuông nhỏ. Kéo chấm tròn trong ô lên trên cùng."), t("The field is the direction. Up in the field is up for him.", "Ô đó là hướng ngắm. Trên trong ô là lên trên với Pip.")),
            s(Steer(1, false), t("Aim down", "Ngắm xuống"), t("Now drag it to the bottom, slowly.", "Giờ kéo chậm xuống dưới cùng."), t("Two poses, and already a hundred angles. His legs run on, because this layer has a mask at the chest.", "Mới hai dáng mà đã có cả trăm góc. Chân vẫn chạy, vì lớp này có mặt nạ ở ngực.")),
            s(Between(1, "Aim ahead"), t("Your own middle", "Dáng giữa của riêng bạn"), t("Press Add blend point. Choose Aim ahead for it, with X 0 and Y 0.", "Bấm Thêm điểm phối. Chọn Aim ahead cho nó, với X 0 và Y 0."), t("Without it the middle is a mixture of up and down. With it, straight ahead looks exactly the way you posed it.", "Thiếu nó, dáng giữa chỉ là lên và xuống trộn lại. Có nó, ngắm thẳng trông đúng y như bạn đã tạo dáng.")),
            s(PlayMix, t("Run and aim", "Vừa chạy vừa ngắm"), t("Press Space, and drag the dot while he runs.", "Nhấn Space, và kéo chấm tròn trong lúc Pip chạy."), t("In the game it is not your hand that drags the dot, but the mouse of the player.", "Trong game, thứ kéo chấm tròn không phải tay bạn mà là chuột của người chơi.")),
        ],
        end: t("In Godot, every frame: $Pip.set_mix_direction(1, Vector2(0, how_high)), from −1 to 1.", "Trong Godot, mỗi khung hình: $Pip.set_mix_direction(1, Vector2(0, do_cao)), từ −1 tới 1."),
    },
];

/// The legs of the kitten; what lies nearest is L.
pub const PAWS: &[&str] = &["Upper front leg L", "Lower front leg L", "Upper front leg R", "Lower front leg R", "Upper back leg L", "Lower back leg L", "Upper back leg R", "Lower back leg R"];
const OWN: &[Lesson] = &[
    Lesson {
        id: "own-cut", cast: Cast::Cut, name: t("Where to cut a drawing", "Cắt hình ở đâu"),
        goal: t("What is under the hat?", "Dưới cái mũ có gì?"),
        idea: t("The commonest mistake with your own figures happens before Ply: a part is cut off exactly where it disappears behind another one. At rest it looks perfect. Then Pip takes off his hat.",
            "Lỗi hay gặp nhất với hình tự vẽ xảy ra từ trước khi vào Ply: cắt một phần đúng ngay chỗ nó khuất sau phần khác. Đứng yên thì hoàn hảo. Cho tới lúc Pip bỏ mũ ra."),
        shows: &[near(Cast::Cut, "Hats off", Bend::No, NO, t("Cut at the hat", "Cắt ngay mép mũ"), HAT), near(Cast::CutRound, "Hats off", Bend::No, YES, t("Goes on underneath", "Vẽ tiếp bên dưới"), HAT)],
        steps: &[
            s(Scrub("Hats off", 0.45, 1.15), t("Lift the hat", "Nhấc mũ lên"), t("Drag along the numbers to about 0.80 s.", "Kéo trên hàng số tới khoảng giây 0,80."), t("Poor Pip. You have animated him through a whole course and never noticed, because the hat always sat on it.", "Tội Pip chưa. Bạn đã làm hoạt ảnh cho cậu suốt cả khóa mà không hề hay biết, vì cái mũ luôn che mất.")),
            s(Look("Head", "Goes on under the hat"), t("Give him a whole head", "Cho Pip một cái đầu đủ"), t("Press Setup. In Slots click Head, and next to the small picture choose Goes on under the hat.", "Bấm Thiết lập. Trong tab Slot bấm Head, và ở ô cạnh tấm ảnh nhỏ chọn Goes on under the hat."),
                t("Draw every part as if nothing lay in front of it. Most of all at joints: shoulder, elbow, hip and knee should end round under their neighbour, because a round end looks the same however it turns.", "Hãy vẽ mỗi phần như thể không có gì nằm trước nó. Nhất là ở khớp: vai, khuỷu tay, hông, đầu gối nên kết thúc bằng đầu tròn nằm dưới phần bên cạnh, vì đầu tròn thì xoay kiểu gì cũng như nhau.")),
            s(Play("Hats off"), t("Good day!", "Xin chào!"), t("Press Animate and Space.", "Bấm Hoạt ảnh rồi nhấn Space."), t("As long as the hat stays on, nobody sees the extra hair. That is the point.", "Khi mũ còn trên đầu thì không ai thấy phần tóc vẽ thêm. Và vậy mới đúng.")),
        ],
        end: t("In Smock the scissors do this for you: they let the cut run on under the neighbour and fill the hole. Look the joints over once before you send a figure to Ply.", "Trong Smock, cây kéo lo việc này cho bạn: nó cho vết cắt ăn vào dưới phần bên cạnh và vá chỗ trống. Xem lại các khớp một lượt trước khi gửi nhân vật sang Ply."),
    },
    Lesson {
        id: "own-kitten", cast: Cast::Cat, name: t("One picture, one kitten", "Một tấm hình, một mèo con"),
        goal: t("From a single uncut picture to a breathing animal.", "Từ một tấm hình chưa cắt tới con vật biết thở."),
        idea: t("You do not always have to cut. For something that stands and breathes, one picture is enough: lay a ready skeleton into it, and Ply makes the net and the weights by itself.",
            "Không phải lúc nào cũng cần cắt. Với thứ chỉ đứng và thở, một tấm hình là đủ: đặt bộ xương có sẵn vào, Ply tự làm lưới và tự chia điểm cho xương."),
        shows: &[show(Cast::Cat, "Idle", Bend::No, None, t("Not cut anywhere", "Không hề cắt chỗ nào"))],
        steps: &[
            s(Legs, t("Lay the skeleton in", "Đặt bộ xương vào"), t("In Bones press + and choose Skeleton with four legs.", "Trong tab Xương bấm + và chọn Bộ xương bốn chân."), t("Ply looks at the shape and guesses where the joints are. Drag any that are off. With your own drawings this is the step to take time for.", "Ply nhìn hình và đoán khớp nằm đâu. Khớp nào lệch thì kéo lại. Với hình của bạn, đây là bước nên làm kỹ.")),
            s(Tied, t("Tie the picture", "Gắn hình vào xương"), t("Press + again and choose Tie loose pictures to bones.", "Bấm + lần nữa và chọn Gắn các ảnh còn rời vào xương."), t("A net, and every point of it given to its bones, in one go. This was two whole steps with the slime.", "Vừa tạo lưới, vừa chia từng điểm cho xương, làm một lượt. Với slime, việc này mất hai bước.")),
            s(Wag, t("A tail that waves", "Cái đuôi ve vẩy"), t("Click the bone of the tail. Under Sway press Tail.", "Bấm xương cái đuôi. Ở mục Đung đưa, bấm Đuôi."), t("Cats without moving tails are stuffed cats.", "Mèo mà đuôi không động đậy là mèo nhồi bông.")),
            s(Clip("Idle", 2., true), t("Make the clip", "Tạo clip"), t("Press Animate, click Idle, then Create.", "Bấm Hoạt ảnh, bấm Idle rồi Tạo."), t("Two seconds, as with Pip.", "Hai giây, như với Pip.")),
            s(Any("Idle", 1.), t("Look up", "Ngẩng đầu"), t("Go to 1.00 s and drag the head up a little.", "Tới giây 1,00 và kéo đầu lên một chút."), t("The neck bends like rubber, because the net there belongs to two bones.", "Cổ cong như cao su, vì lưới ở đó thuộc về hai khúc xương.")),
            s(Paste("Idle", 0., 2., false), t("Close the loop", "Khép vòng lặp"), t("Ctrl+C at 0.00 s, then Ctrl+V at 2.00 s.", "Ctrl+C ở giây 0,00, rồi Ctrl+V ở giây 2,00."), t("You could do this in your sleep by now.", "Tới giờ chắc nhắm mắt bạn cũng làm được.")),
            s(Play("Idle"), t("Hello, kitten", "Chào mèo con"), t("Press Space.", "Nhấn Space."), t("Now try to lift one front leg far. Where the legs touch, the picture tears like chewing gum. That is the limit of one picture, and the next lesson.", "Giờ thử nhấc hẳn một chân trước lên. Chỗ các chân dính nhau bị kéo dãn như kẹo cao su. Đó là giới hạn của một tấm hình, và là bài sau.")),
        ],
        end: t("Take a picture of your own and do the same: the three lines at the top left, then Import image. For people there is a skeleton too.", "Lấy một tấm hình của bạn và làm y vậy: bấm ba gạch ở góc trên bên trái, chọn Nhập ảnh. Với hình người cũng có bộ xương sẵn."),
    },
    Lesson {
        id: "own-walk", cast: Cast::CatWalk, name: t("The kitten walks", "Mèo con biết đi"),
        goal: t("Four legs are two times two legs.", "Bốn chân là hai lần hai chân."),
        idea: t("This kitten has its legs on layers of their own, so they can pass each other. And four legs are not harder than two: in a trot the near front leg goes with the far back leg, always the corners together.",
            "Mèo này có chân nằm trên layer riêng, nên chúng lướt qua nhau được. Và bốn chân không khó hơn hai chân: khi chạy nước kiệu, chân trước bên gần đi cùng chân sau bên xa, luôn là hai chân chéo góc."),
        shows: &[show(Cast::CatWalk, "Walk", Bend::Skate, NO, t("Feet never lift", "Chân không nhấc lên")), show(Cast::CatWalk, "Walk", Bend::No, YES, t("A trot", "Nước kiệu"))],
        steps: &[
            s(Clip("Walk", 0.8, true), t("Make the clip", "Tạo clip"), t("Press Animate, click Walk, then Create.", "Bấm Hoạt ảnh, bấm Walk rồi Tạo."), t("Small animals take quick steps. An elephant would need twice as long.", "Con vật nhỏ bước nhanh. Con voi thì phải dài gấp đôi.")),
            s(Pose("Walk", 0., PAWS), t("The corners apart", "Hai cặp chéo góc"), t("At 0.00 s: near front leg and far back leg forward, the other two back. Fit the shadow.", "Ở giây 0,00: chân trước bên gần và chân sau bên xa đưa tới, hai chân kia ra sau. Khớp vào bóng."), t("The contact pose, as with Pip, only there are two pairs of it.", "Vẫn là dáng contact như của Pip, chỉ là có hai cặp.")),
            s(Paste("Walk", 0., 0.4, true), t("The other corners, for free", "Cặp còn lại, khỏi làm"), t("Ctrl+C at 0.00 s, then Ctrl+Shift+V at 0.40 s.", "Ctrl+C ở giây 0,00, rồi Ctrl+Shift+V ở giây 0,40."), t("The names end in L and R, so Ply knows the pairs here too.", "Tên xương kết thúc bằng L và R, nên ở đây Ply cũng biết cặp nào với cặp nào.")),
            s(Pose("Walk", 0.2, PAWS), t("Legs pass", "Chân lướt qua"), t("Go to 0.20 s. Two legs stand straight, the other two lift with a bent knee.", "Tới giây 0,20. Hai chân đứng thẳng, hai chân kia co gối nhấc lên."), t("Without it the paws slide over the ground. Look at the left kitten above.", "Thiếu nó, chân mèo cứ trượt trên đất. Nhìn mèo con bên trái ở trên.")),
            s(Paste("Walk", 0.2, 0.6, true), t("Swapped once more", "Đổi bên lần nữa"), t("Ctrl+C at 0.20 s, then Ctrl+Shift+V at 0.60 s.", "Ctrl+C ở giây 0,20, rồi Ctrl+Shift+V ở giây 0,60."), t("Two poses by you, two by Ply.", "Bạn làm hai dáng, Ply làm hai dáng.")),
            s(Paste("Walk", 0., 0.8, false), t("Close the loop", "Khép vòng lặp"), t("Ctrl+C at 0.00 s, then Ctrl+V at 0.80 s.", "Ctrl+C ở giây 0,00, rồi Ctrl+V ở giây 0,80."), t("And round again.", "Rồi quay lại từ đầu.")),
            s(Play("Walk"), t("Off it goes", "Đi thôi"), t("Press Space.", "Nhấn Space."), t("The tail does what it wants. You only gave it a bone and a number for how soft it is.", "Cái đuôi muốn làm gì thì làm. Bạn chỉ cho nó một khúc xương và một con số nói nó mềm cỡ nào.")),
        ],
        end: t("Dog, horse, wolf, pig: the same poses. Long legs and a slow clip make a horse, short legs and a quick clip a dachshund.", "Chó, ngựa, sói, heo: vẫn mấy dáng này. Chân dài và clip chậm là ngựa, chân ngắn và clip nhanh là chó lạp xưởng."),
    },
    Lesson {
        id: "own-smock", cast: Cast::Fire, name: t("Repaint without starting over", "Sửa hình mà không phải làm lại"),
        goal: t("Change a drawing in Smock, and keep every bone and key.", "Sửa hình trong Smock mà giữ nguyên xương và key."),
        idea: t("After the tenth animation you will notice that the hat should be red. Ply remembers which drawing each picture came from. Repaint it in Smock, fetch it, and ten animations wear the new hat.",
            "Làm tới hoạt ảnh thứ mười, bạn mới thấy cái mũ nên màu đỏ. Ply nhớ từng tấm hình lấy từ bản vẽ nào. Cứ tô lại trong Smock, lấy về, là cả mười hoạt ảnh đội mũ mới."),
        shows: &[show(Cast::Clothes, "Walk", Bend::No, None, t("Before", "Trước")), show(Cast::Fire, "Walk", Bend::No, None, t("After a repaint", "Sau khi tô lại"))],
        steps: &[
            s(Drawn, t("Bring a drawing over", "Đem bản vẽ sang"), t("Open any drawing with parts in Smock and press Send to Ply. Or press the three lines at the top left here, then Open project or Smock manifest.", "Mở một bản vẽ đã tách phần trong Smock và bấm Gửi sang Ply. Hoặc ở đây bấm ba gạch ở góc trên bên trái, chọn Mở dự án hoặc manifest Smock."), t("Every layer arrives as a picture of its own, in its place. If you set joints in Smock, the bones come along too.", "Mỗi layer sang thành một tấm hình riêng, nằm đúng chỗ. Nếu bạn đã đặt khớp trong Smock thì xương cũng sang theo.")),
            s(Newest, t("Fetch the newest version", "Lấy bản mới nhất"), t("Change something in Smock and press Send to Ply again. Or open Images here and press the round arrows under Smock links.", "Sửa gì đó trong Smock rồi bấm Gửi sang Ply lần nữa. Hoặc ở đây mở tab Ảnh và bấm hai mũi tên vòng tròn ở mục Liên kết Smock."), t("Ply tells parts apart by their layer, not by their looks. Repaint freely, but do not delete a layer and draw a new one for it.", "Ply nhận ra từng phần theo layer, không theo hình dáng. Cứ tô lại thoải mái, nhưng đừng xóa layer rồi vẽ layer mới thay vào.")),
        ],
        end: t("So you can animate early, with rough drawings, and make them beautiful later.", "Nhờ vậy bạn có thể làm hoạt ảnh sớm với hình phác, rồi vẽ đẹp lại sau."),
    },
    Lesson {
        id: "own-film", cast: Cast::Pip, name: t("Show him around", "Đem đi khoe"),
        goal: t("A GIF for your friends, a sprite sheet for any game.", "Một GIF cho bạn bè, một sprite sheet cho game nào cũng dùng được."),
        idea: t("Not everything needs bones in the game. A GIF goes into any chat. A sprite sheet is one big picture with all frames side by side: small enemies and effects are often simpler that way.",
            "Không phải thứ gì vào game cũng cần xương. GIF thì gửi vào khung chat nào cũng được. Sprite sheet là một tấm hình lớn chứa mọi khung nằm cạnh nhau: quái nhỏ và hiệu ứng làm kiểu này thường gọn hơn."),
        shows: &[show(Cast::Pip, "Run", Bend::No, None, t("This is your GIF", "GIF của bạn đây"))],
        steps: &[
            s(Film(0), t("Make a GIF", "Làm một GIF"), t("Choose Run under the canvas. Press the three lines at the top left, then Save as GIF or sprite sheet. Press GIF, then Save GIF.", "Chọn Run dưới vùng vẽ. Bấm ba gạch ở góc trên bên trái, chọn Lưu thành GIF hoặc sprite sheet. Bấm GIF, rồi Lưu GIF."), t("A clip that loops makes a GIF without a seam. Put it into your group chat tonight.", "Clip lặp được thì GIF cũng lặp không thấy mối nối. Tối nay gửi vào nhóm chat đi.")),
            s(Film(1), t("Make a sprite sheet", "Làm một sprite sheet"), t("Open the same window, press Sprite sheet, and choose a folder.", "Mở lại cửa sổ đó, bấm Sprite sheet, rồi chọn thư mục."), t("If the folder is inside a Godot project, there is a .tres file with it: drop it on an AnimatedSprite2D, and all clips are there.", "Nếu thư mục nằm trong dự án Godot thì có kèm một file .tres: thả nó vào AnimatedSprite2D là có đủ mọi clip.")),
        ],
        end: t("Bones for the hero, sheets for the crowd. You know both ways now.", "Xương cho nhân vật chính, sprite sheet cho đám đông. Giờ bạn biết cả hai cách."),
    },
];
