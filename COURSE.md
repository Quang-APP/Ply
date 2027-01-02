# Learn: practical editor curriculum

Learn (F2) has 31 lessons in six chapters. The first one is **Bring Pip to life**:
one character, ten lessons, one
project that the learner keeps.

| Lesson | What is made | What it teaches |
|---|---|---|
| pip-meet | nothing yet | Setup and Animate, moving around the view |
| pip-bones | the arm bones | a joint is where a bone starts; parent and child |
| pip-idle | Idle, 2 s loop | breathing, late head, a loop without a jump |
| pip-sway | hat and scarf | things that hang come late, and by themselves |
| pip-walk | Walk, contact poses | arms against legs, mirrored half, low when the foot lands |
| pip-walk2 | Walk, passing poses | tall on one leg, the knee that bends |
| pip-run | Run | both feet off the ground, lean, landing on a bent knee |
| pip-jump | Jump | down before up, one long line, tuck, soft landing |
| pip-attack | Attack | wind up, hold, strike in few frames, follow through, the "hit" event |
| pip-godot | a playable Pip | sending to Godot and a short script that picks the clip |

Each step shows the pose to reach as a shadow on the canvas, looks at the real
project to see that it is done, and notices when it is undone. Every lesson
starts with two small moving figures, one wrong and one right. **Do it for me**
makes a single step. A lesson can start from the learner's own Pip or from one
where the lessons before are finished. Progress is kept per lesson.

The texts are in `src/ui/course/pip_plan.rs`, what counts as done in
`src/ui/course/pip.rs`. `assets/course/Pip.ply` is built by
`cargo run --example make_pip`. Pip is original art made for this course.

## The other chapters

Each lesson brings its own figure, finished or half finished, as a practice file.

| Lesson | What is made | What it teaches |
|---|---|---|
| mood-blink | eyes that close for a tenth of a second | swapping a picture at a time |
| mood-magic | a glow at the staff | fading a slot, growing a bone, one clip with a beginning and an end |
| mood-hurt | a hit | back, hold, slow return; face and flash on the same frame |
| mood-sad | a second walk out of the first | duplicate, rename, slow down, change one pose |
| slime-hop | a hop | squash and stretch, the same amount of slime, time in the air |
| slime-net | a body that bends | mesh, auto weights, sway |
| slime-face | a face that stays in shape | painting weights |
| slime-spikes | spikes | moving mesh points over time |
| trick-feet | feet on the ground | two-bone IK |
| trick-clothes | a fire wizard | skins |
| trick-fireflies | three lights on a ring | path constraint, position driver, opacity |
| trick-dragon | a paper dragon | handles on a path, moves that come one after another |
| trick-portal | stepping out of a portal | clipping window |
| mix-fade | run into jump | mixer, fades |
| mix-mask | hit while running | bone mask |
| mix-aim | aim anywhere | directional blend |
| own-cut | a head under a hat | where to cut a drawing and what to paint on |
| own-kitten | a kitten from one picture | skeleton template, tying the picture to it |
| own-walk | a walk on four legs | diagonal pairs, mirrored paste |
| own-smock | a repainted figure | fetching a new drawing, keys stay |
| own-film | a GIF and a sprite sheet | exports outside Godot |

The texts are in `src/ui/course/more_plan.rs`, the figures in
`src/ui/course/cast.rs`. The kittens are built by `cargo run --example make_kitten`.
Tests walk through every lesson in the real editor: each opens with its first
step to do, each step can be done, and a step that is undone opens again.

## What went away in 0.7

Until 0.6 there were two guided rig builds and 52 short exercises, one for each
tool, on borrowed figures. Most repeated what the Pip lessons teach (bones, keys,
curves, loops, events, sending to Godot) or only asked for a look at a finished
rig. What they covered beyond that is now part of the lessons above: pictures
that swap and skins, meshes, weights and deformation, IK, paths and clipping, the
mixer, Smock links and exports. Progress in the Pip lessons is kept.

## Sources and design decisions

- [Adobe Illustrator Quick Skill Guide](https://helpx.adobe.com/illustrator/desktop/get-started/learn-the-basics/learn-skills-quick-skill-guide.html): find the named editor control, work on exercise files, confirm actions.
- [Spine First Steps](https://esotericsoftware.com/spine-first-steps): prepare artwork, parent bones, attach images, pose and refine. Use the exact Ply controls in the lesson; linked Spine guides are conceptual references.
- [Figma Design for beginners](https://help.figma.com/hc/en-us/articles/30848209492887-Course-overview-Figma-Design-for-beginners-2025) and [Godot first 2D game](https://docs.godotengine.org/en/stable/getting_started/first_2d_game/index.html): carry one working project through progressive checkpoints, plus a separate finished reference.
- [Unity editor tutorial framework](https://docs.unity3d.com/Packages/com.unity.learn.iet-framework@4.0/manual/index.html): guided tasks in real workspace, contextual feedback and control focus.
- [Rive bones](https://rive.app/docs/editor/manipulating-shapes/bones), [keys](https://rive.app/docs/editor/animate-mode/keys), [interpolation](https://rive.app/docs/editor/animate-mode/interpolation-easing), [graph editor](https://rive.app/docs/editor/animate-mode/graph-editor): separate setup and animation, meaningful pose keys and easing.
