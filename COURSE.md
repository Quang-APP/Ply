# Learn: practical editor curriculum

Learn (F2) opens with **Bring Pip to life**: one character, ten lessons, one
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

Below it, folded away, are two guided rig builds and 52 short exercises, one for
each tool. They kept their identifiers, so progress made earlier is still there.
The exercises check what was done in the editor; whether a motion looks good is
still for the eye.

## Sources and design decisions

- [Adobe Illustrator Quick Skill Guide](https://helpx.adobe.com/illustrator/desktop/get-started/learn-the-basics/learn-skills-quick-skill-guide.html): find the named editor control, work on exercise files, confirm actions.
- [Spine First Steps](https://esotericsoftware.com/spine-first-steps): prepare artwork, parent bones, attach images, pose and refine. Use the exact Ply controls in the lesson; linked Spine guides are conceptual references.
- [Figma Design for beginners](https://help.figma.com/hc/en-us/articles/30848209492887-Course-overview-Figma-Design-for-beginners-2025) and [Godot first 2D game](https://docs.godotengine.org/en/stable/getting_started/first_2d_game/index.html): carry one working project through progressive checkpoints, plus a separate finished reference.
- [Unity editor tutorial framework](https://docs.unity3d.com/Packages/com.unity.learn.iet-framework@4.0/manual/index.html): guided tasks in real workspace, contextual feedback and control focus.
- [Rive bones](https://rive.app/docs/editor/manipulating-shapes/bones), [keys](https://rive.app/docs/editor/animate-mode/keys), [interpolation](https://rive.app/docs/editor/animate-mode/interpolation-easing), [graph editor](https://rive.app/docs/editor/animate-mode/graph-editor): separate setup and animation, meaningful pose keys and easing.

## Skill-lab audit

| Existing ID | Real operation / outcome | Previous risk addressed or limitation |
|---|---|---|
| view | Pan, fit, animate, return Setup | Sequential real view changes, not reading a diagram |
| parts | Hide and restore front-thigh | Actual named layer visibility |
| smock | Open linked manifest and Images | Requires real external Smock project |
| pivot | Draw joint from marked endpoints | Validate parent and geometry |
| parent | Draw second joint under existing parent | Reject wrong hierarchy/pivot |
| bind | Bind Upper arm plate and Forearm plate | Exact named slots and bones; preserve position |
| skin | Activate named skin | Verify actual rendered skin mapping; checked wrong target and restore |
| fk | Rotate target joint | Exact artist bone not unrelated change |
| ik | Move hand target to solve | Verify actual solved endpoint |
| walk | Inspect authored support poses | Study, not authored walk |
| mesh | Split real mesh triangle | Validate new vertex/topology and weight |
| weights | Edit normalized vertex influence | Require changed weight and normalized sum |
| deform | Author middle deviation; inspect neutral endpoints | Target mesh and sparse keys |
| keys | Create named Arm study; 0/1/2s poses | Phase advances only when required key exists |
| curve | Change key interpolation, then inspect graph | Actual Bézier and graph |
| timing | Retime middle pose | Same values and endpoint keys |
| idle | Create Tail idle, change middle, match endpoints | Real loop; not just scrub |
| flight | Inspect authored action stages | Study, not authored flight |
| event | Add named event at contact | Target clip/time/name |
| reuse | Observe real repeated texture | Study, not proof of authoring reuse |
| swap | Author attachment changes at required times | Validate sequence |
| transition | Adjust fade, inspect mixed result | Explicit real layer settings |
| layer | Set bone mask and weight | Verify mask, weight, output |
| additive | Set additive layer and driver | Verify active mix settings |
| skinset | Activate specified outfit | Verify active set |
| path | Change path point, preview followers | Real constraint edit and motion |
| closedpath | Key driver at both loop endpoints | Preserve spacing and loop |
| clip | Set correct clipping scope, inspect gaze | Verify scope and pupil geometry |
| transform | Set rotation inheritance | Real target constraint and preview |
| export | Write runtime bundle | Actual successful export |
| finish | Export current rig/clip successfully | No checklist checkbox pretending artistic mastery |

Per-lesson links open official documentation; content was written for Ply's controls rather than copied from those guides.

## Coverage map: practical editor workshops

The new fifteen workshops complement the original 31 labs. They mark actual
editor state or successful file operations; optional controls below remain
explicit practice/reference, not independently graded skills. Use a practice
copy for experiments and Undo before a destructive edit.

| Feature family | Hands-on lesson / check | Additional exact controls to try |
|---|---|---|
| Workspace, appearance | workspace-preferences; view | Ctrl+, theme/language/reduce motion, show grid/bones, fps/snap, drag properties and timeline splitters; F1 shortcuts, F11 fullscreen |
| Files and artwork | image-import; two guided rigs; smock-refresh | file open/new/save-as; PNG/JPG; select slot and Import alternate; A attachment move, rest transform; Images → Look for a newer drawing, Relink, Edit in Smock, unlink; missing layers retained |
| Bone editing | pivot, parent, bind, fk, rig-edit | G/R, X/Y/scale/length numeric control, Parent, safe Delete, Undo/Redo |
| Slots and skins | parts, slot-motion, swap, skin, skinset, skin-create | Setup slot eye and Tint; base attachment; alternate image; skin overrides, set component order, activate/default, delete unused skin |
| Mesh topology | mesh-create, mesh-outline, mesh | M, Auto-fit mesh, O manual outline, Enter, Create grid mesh, 1 Move, 2 Insert, 3 Remove, confirm topology replacement |
| Weight/deform | weights, weight-paint, deform | W Inspect/Paint/Erase, choose bone, strength/radius, Auto weight, Smooth weights, Bind to slot, Set normalized weight; Animate M drag a vertex, K key mesh, Reset deform |
| Constraints | constraint-create, ik, path-clip-create, path, closedpath, clip, transform | Rules + Two-bone IK / Flexible IK (one or two bones), bend, mix, stretch, target; Transform translate/rotate/scale mix and offset; Path points/weights/followers/closed/driver X; clipping polygon and first/last slots |
| Animation and transport | keys, timing, idle, walk/flight (study), sheet-edit, event | new clip/duration, removal, Space preview, snap/fps, timeline first/previous/next/last keys, onion skin, separate event row, grouped Shift-click / drag / Delete / Undo, preview range Shift-drag |
| Dope Sheet and curves | sheet-focus, curve, timing, sheet-edit | bone expansion, search (EN/VI), pinned-only, filter selected, zoom/footer/scroll, resize channel width, Summary all poses vs individual property, Curve graph, Bézier control handles; crowded key chooser |
| Mixer | mix-create, transition, layer, additive, reuse | F3 create/select/remove preset, ordered layers, Override/Additive, masks and weights; start/end/fade-in/out/rate/phase; directional points and XY pad; use actual authored demos to inspect, no dense pose bake |
| Output | export, finish, outputs | portable .ply save, runtime rig+textures+notice, PNG sequence+manifest, atlas PNG+regions; external [Godot setup](GUIDE.md#godot-runtime-setup) (ungraded) |

The guided Owl and Klea are rigid cutout examples; the advanced source-authored
artist files teach flexible weighted deformation, skins and complex blends.

### Artist motion studies (optional sample pack)

Install the **Artist Samples** pack from the Learn sidebar or File → Open sample.
These six advanced labs launch an unsaved copy of an exact artist-authored rig;
the installed original and its notices remain intact. They supplement rather
than replace the beginner rig-building projects. Save your edited copy as a
separate .ply; revisit its lesson and Continue saved practice to check it again.

- [Raptor](https://esotericsoftware.com/spine-examples-raptor): retime the tail
  and inspect the original rider hand IK in Setup.
- [Spineboy](https://esotericsoftware.com/spine-examples-spineboy): compare a
  running torso's Bézier and linear segment without adding keys.
- [Alien](https://esotericsoftware.com/spine-examples-alien): adjust one head
  stretch key within the authored jump.
- [Goblins](https://github.com/EsotericSoftware/spine-runtimes/tree/0cc0803ea7003a51a1939b87262c8bedb4986494/examples/goblins): retime the
  selected Goblin Girl skin's eye attachment while preserving the cyclic walk.
- [Spinosaurus](https://github.com/EsotericSoftware/spine-runtimes/tree/0cc0803ea7003a51a1939b87262c8bedb4986494/examples/spinosaurus):
  retime paired Scale X/Y keys in its menu animation.

The motion gates check specific edited channels or constraint settings; opening
a source project alone does not pass the lab. Source art is noncommercial and
separately installed. Labs can be skipped without losing existing progress.
