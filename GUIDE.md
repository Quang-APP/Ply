# Ply

Ply is a native Rust 2D skeletal animation editor for game art, made to share
Smock's canvas-first interaction language and work with Godot. Version 0.4.0
is a **preview** of an original editor and runtime, not a clone of Spine and
not a claim of complete Spine Professional feature parity.

**[Download Ply for Linux or Windows](https://github.com/Quang-APP/Ply/releases)**

See the [10 native application showcases](SHOWCASE.md) for real screenshots and artwork credits.

## Run

Linux and Windows native binaries. On Linux install using the release package
and `./install.sh`; open Ply from the applications menu or terminal.
`ply --version` and `ply --help` work without opening a window.
English is the default on a clean install. The language button saves your
English/Vietnamese preference locally across app updates; `--en` and `--vi`
are optional overrides for a single launch.

```sh
ply
ply --vi --light
ply "/path/Nhân vật.ply-assets/manifest.json"
ply "/path/project.ply"
```

The built-in Clockwork Courier is an original, editable layered character:
three animations, a two-bone IK reach, a weighted scarf, skin and timeline
events. Open sample from File menu at any time. The project format embeds
images, and runtime export bundles the relative PNGs; linked Smock sources
are optional and retained only as explicit local refresh references.


## First animation

0. **From a drawing to your game, the short way.** In Smock press the scissors,
   draw a line around each part and name it, then press **Send to Ply**. Ply
   opens with every part in place and a skeleton made from the joints. Press
   **Animate**, make an animation and drag the arms and legs: each drag sets a
   key where the playhead is. Press **Send to Godot** and choose the folder of
   your game. Draw on in Smock and press Send to Ply again at any time: the open
   project takes the new pictures, new parts and moved joints, and keeps your
   bones, meshes, weights and animations.
1. Without Smock, drop PNG pictures onto the window, several at once if you
   like, or choose **From pictures** on the start page.
   Under a figure without bones a bar offers **Person** and **Four legs**: a
   whole skeleton, laid over the drawing where its outline shows the neck, the
   elbows, the knees and the tail. Drag any joint that is off (the bones that
   meet there come along), **Turn around** if the animal looks the other way, then
   **Tie the pictures**: each picture goes to the bone that lies on it, and one
   that holds several bones gets a mesh and bends. A single flat drawing works
   too; it bends best when arms and legs stand away from the body. The same is
   behind the plus of the Bones tab.
2. In **Setup** drag a joint to move it; the artwork and the animations stay
   where they are. Drag the tip of the selected bone to aim it, its shaft to move
   the whole bone. To draw one by hand use **Draw bone (B)**: select a parent
   bone, drag from its joint to the next joint, then select each picture and use
   **Bind to bone**. An arm drawn in one piece gets an elbow with a double-click on
   its bone: Ply lays a mesh over the picture and ties it to both bones. Reparenting that would introduce shear or invalidate
   authored keys is refused.
3. In **Animate** the Select tool turns what you drag about its joint; hold Ctrl
   for steps of 15 degrees, Shift to move instead. **Move (G)** and **Rotate (R)**
   do only that, and Properties takes exact numbers. Slots can be reordered, hidden, tinted,
   assigned alternate artwork and overridden by skins.
4. For a bendable part select the artwork or attachment and choose **Edit
   mesh (M)**. This focuses the attachment on the same canvas and collapses
   the inactive timeline. **Auto-fit mesh** encloses nontransparent texture
   pixels with a conservative refined contour and interior control points;
   **Outline (O)** draws a simple concave or convex boundary, Enter finishes,
   and **Create grid mesh** makes a regular grid. Use 1/2/3 to move/insert/
   remove vertices (insertion is inside a triangle). New vertices interpolate
   existing UVs, normalized weights and deform offsets; removing a vertex
   remaps all deform keys. Replacing a whole mesh with existing weights or
   deform keys requires confirmation, and Undo restores them.
   Select **Weights (W)** to inspect, paint or erase bone influence with
   normalized weights, a 0–100% heatmap, configurable radius/strength, a smoothing brush for
   creased bends, **Auto weight** from the bones that run through the mesh, slot
   binding, and exact selected-vertex values. The rest geometry does not jump when
   weights change. IK requires a tip-to-root two-bone chain and a separate
   target bone, created as a child of root or another independent branch.
   Add IK from the hierarchy's Rules tab; adjust mix and bend in Properties.
5. Switch to **Animate**, select/create a clip, scrub the timeline and move or
   rotate a bone. In Animate these edits insert transform keys at the playhead.
   **K** keys the selected bone's whole pose. Drag key diamonds to change time,
   select their interpolation in Properties, and use **Curve graph** to edit its
   Bezier handles. Shift-click multiple keys across tracks, then drag the
   selection as one group or delete it together; undo restores the group.
   Or pull a box over an empty part of the sheet; Shift adds to what was chosen.
   The button next to the animation's name renames it, duplicates it, and makes
   the whole animation slower or faster with every key and event in it. To retime
   only a part, choose its keys and pull an end of the bar above them in the
   ruler. The percentage beside the play buttons (10 to 200%) is how fast you
   watch it here; the animation and the game stay the same.
   **Ctrl+C** copies the chosen keys, or the whole pose under the playhead when none
   are chosen. **Ctrl+V** puts them at the playhead, in this clip or another one.
   **Ctrl+Shift+V** pastes with left and right swapped: copy the first step of a
   walk, go to the middle, paste swapped, and paste the plain pose at the end.
   **Paste, mirrored** turns the pose as a mirror does, for a figure that faces
   you. All of it is behind the copy button over the timeline and the right mouse
   button on the sheet. Ply finds the other side by name: Arm L and Arm R, left
   and right, near and far, front and back, the Vietnamese words, or Hand and
   Hand 2.
   Right-click between two keys to choose how the part travels: even, smooth, slow
   start, slow end or hold. **Home** and **End** jump to the ends of the clip, the
   left and right arrows go one frame.
   Drag an elbow or a knee and the bone above it turns; hold **Shift** to move a
   part instead.
   Select a slot in Animate and toggle visibility, change tint, switch
   attachment or move draw order to key those properties. The first edit
   after time zero automatically records the starting value; K records the
   selected slot state. Add events at the playhead. **Space** plays/pauses; clips can
   loop and onion skin shows neighboring frames while paused.
6. In Animate select a meshed attachment and use **Mesh vertices (M)**.
   Drag a vertex to key its attachment-local deform offset, including
   weighted meshes. K records the current mesh pose; Reset deform keys zero
   offsets without modifying the bind mesh. Select deform or tint keys in
   the dope sheet to edit their interpolation and easing in Properties.
7. For hair, a tail or a cape give the piece two or three joints (double-click its
   bone), select its first bone and press **Hair**, **Tail** or **Clothes** under
   **Sway** in Properties. It swings while you play the animation and when you press
   **Try it**; the keys you set stay as they are, and the swing is added to them.
   Softness, Bounce, Hang and Wind shape it. In Godot it also answers to the
   figure being moved, turned or flipped by your game.
8. Save a portable .ply project. Unsaved work is also kept aside every few
   seconds; if Ply or the computer stops, the start page offers it back.
9. **Send to Godot** (Ctrl+E) writes the figure to `res://ply/<name>/`, installs
   the addon and enables it, and makes a scene to drag into a level. Pressing it
   again updates the figure; a scene you changed is left alone. File > **Export
   runtime** still writes a separate folder with `rig.plyanim` and `textures/`.
   Export texture atlas writes one PNG and its regions.
10. **Save as GIF or sprite sheet** in the File menu turns an animation into
   pictures: a GIF to show, a folder of sprite sheets, or one PNG for each frame.
   The sheets come with `frames.tres`: drop the folder into a Godot project and give
   that file to an AnimatedSprite2D. What sways is in the pictures, and loops close.

Smock links are under Hierarchy > Images. While a project is open Ply watches
its drawing and takes a new version by itself, as one step you can undo. New
layers get their place in the order of the drawing, missing ones keep their old
picture, and a mesh whose drawing grew is laid again with its weights. **Edit in
Smock** opens the drawing; nothing runs as a server.

The File menu also provides **File path…** for explicit path entry when an OS
file picker is unavailable.

In a compact window drag the timeline divider to resize, or collapse the
timeline with its minus button (transport stays visible). All timeline
commands, including FPS, are available in the overflow menu. Properties and
hierarchy scroll independently; drag their divider to adjust the split.

## Implemented in the preview

- Hierarchical FK rig, local setup/pose transforms, stable IDs, parent/rebind
  operations with rest preservation, bone/slot/attachment editing.
- Textured GPU canvas, direct dragging of joints, bones and pictures, pan/zoom/grid, joint overlays,
  dedicated Mesh workspace, conservative alpha-fit, manual simple outline,
  regular grids, bounded topology editing and normalized per-vertex weight painting,
  smoothing and automatic weights along the bones, analytical two-bone IK.
- Named looping clips, absolute local scalar tracks, linear/step/Bezier
  interpolation, dope sheet, keyframe edits, graph handles, events, onion skin.
- Keyed slot visibility, interpolated RGBA tint, attachment switching,
  animated back-to-front draw order, skins and alternate attachments.
- Swaying bones with the same springs in the editor, in exported pictures and in Godot.
- Skeletons for a person and a four-legged animal that read their joints from the
  outline of the drawing, and pictures that find their bones.
- Box selection, copy and paste of keys and poses between clips, poses swapped or mirrored.
- Animated GIF and sprite sheet export with a Godot SpriteFrames file.
- Dense mesh deform tracks, including mixed weighted/unweighted vertices,
  linear/step/Bezier interpolation; visual vertex dragging.
- Shift-click multi-key selection across scalar and advanced tracks,
  collision-safe group retime and deletion; coalesced drag undo/redo.
- Versioned portable project save/load with conflict detection and recovery of
  unsaved work, a live line to Smock, a skeleton from its joints, sending into a
  Godot project, Godot-compatible own runtime format, texture atlas export
  and rendered PNG sequence export.

## Preview limitations / roadmap

This release does **not** implement Spine import/export or reuse its
proprietary runtime. Multi-contour/hole drawing, direct edge splitting, nested
clipping masks, general physics constraints, nonuniform
scale IK chains, advanced curve tangent modes,
sprite atlas trimming/rotation
and GPU texture compression are not implemented. The editor supports simple outline and grid-derived meshes with constrained
vertex insertion/removal; tint and deform easing
are edited in Properties rather than a multi-channel curve graph.
The Godot addon consumes Ply's independently documented v1, v2 and v3 contracts.
Projects without advanced tracks or v3 data continue to save/export as v1;
newer files require the compatible editor/addon. See [RUNTIME.md](RUNTIME.md). Verify against a real project before
relying on this preview in production.

## Development

Rust 1.95+; native Linux requires X11/Wayland/OpenGL desktop dependencies
and a file chooser portal (use File path if unavailable). On Windows use
MSVC or the repo build workflow.

```sh
cargo test --locked --no-default-features
cargo test --locked
cargo build --locked --release
cargo run --locked --no-default-features --example export_demo -- /path/new-fixture
cargo run --locked --no-default-features --example export_advanced -- /path/new-slot-fixture
cargo run --locked --no-default-features --example export_deform -- /path/new-deform-fixture
cargo run --locked --no-default-features --example advanced_demo -- /path/new-project.ply
cargo run --locked --no-default-features --example bench_mesh
```

Core model and I/O are independent of the desktop UI. GPU drawing resolves
slot/attachment IDs and skin mapping once per structural edit, reuses FK
pose/deformation buffers and caches texture uploads. Playback redraws on
demand; idle has no polling loop. The [design contract](DESIGN.md) constrains
layout, accessibility and visual QA. Third-party art/font notices in
[THIRD_PARTY.md](THIRD_PARTY.md); no application source license is granted.

## Integrated learning course

Press **F2** or choose **Learn animation**. The dock stays beside the real editor.
**Bring Pip to life** comes first: ten lessons around one little wizard. You give
him arm bones, then make him breathe, walk, run, jump and attack, and in the last
lesson he runs in your Godot project, with a script to copy. The shadow on the
canvas shows the pose to reach; **Do it for me** makes one step for you. Go on
with your own Pip, or start any lesson from a finished one.

**Single exercises for every tool** is folded below: two guided rig builds and 52
short exercises for the timeline, skins, rules, meshes, weights, the mixer,
Smock links and every export. [Course coverage and references](COURSE.md).

The course observes real document changes and the selected editor state. Study
lessons are labeled as observation; they do not prove artistic mastery. Old
progress is preserved as study history; new checks start fresh. No project is
overwritten without the usual save confirmation. Open a saved rig and choose
Continue current rig to resume. The course panel has short sequential cues,
actual control locators and optional official reference links.
The private artist pack retains the original noncommercial license notices;
public/commercial builds disable `private-course-art`. Klea is CC BY 4.0.

## Godot runtime setup

**Send to Godot** does all of this for you. By hand:

1. Copy the included `godot/addons/ply` folder into your project's `res://addons/ply`.
2. Enable Ply under Project Settings → Plugins. Copy the **whole** exported
   runtime folder, including `rig.plyanim` and `textures/`, into `res://`.
3. Add a **PlyPlayer** Node2D and assign the imported `.plyanim` asset to **Asset**.
   Set the animation and play the scene; check the loop, skin, clipping and mesh
   against the editor preview.
4. For playback API or events, see [Godot addon guide](godot/README.md) and
   [runtime format](RUNTIME.md). Godot is external to Ply; the Learn export
   check confirms the bundle was written, not that a Godot user ran their game.

For an allocation-aware CPU-only advanced playback benchmark (no GPU FPS):

```sh
cargo run --locked --no-default-features --profile fast --example bench_advanced
```

This warms the draw cache, then samples 2,000 frames with mixed weights and
keyed slot visibility, tint, attachment, draw order, and mesh deformation.
It asserts zero steady-state Rust heap allocation/reallocation and stable
deform buffer capacity for that fixture.


### Live constraints and clipping (v3)

The Setup Constraints hierarchy creates and edits bounded one-/two-bone IK
with optional stretch, independent transform links, animated cubic paths with
arc-length followers, and concave polygon clipping over a slot range. The
ordinary bone tracks animate targets and path anchors without baked follower
keys. Skin combinations can also be chosen dynamically per instance in Godot.
New Transform constraints start neutral: increase the relevant mix deliberately to avoid snapping attached artwork.
The same live rig exports to Godot using the independent documented
v3 format. Existing v1 and v2 projects stay compatible. Clipping overlap
uses the last matching window; nested masks and general physics are not claimed.
See [RUNTIME.md](RUNTIME.md).

### Animation mixer and modular skins (runtime v3)

In Animate, press **F3** (or Timeline options → Animation mixer) to create a saved mix. Add ordered clip layers, select Override/Additive, adjust weight, choose bone subtree masks, use layer timing for start/end/fades/rate/phase. 2D blend layers have a draggable direction pad and editable source points. Transport and scrubbing preview combined pose without rewriting source keys. Return to Animate to edit source keys. Colored time bars show spans/fades, events in status. Mix presets survive save/reopen and export PNG sequences or Godot runtime. In Setup → Skins, + offers a skin set. Add/reorder components, activate or make default. See RUNTIME.md for exact semantics and Godot API.

## Artist samples

Download the separate personal-study artist pack, extract its folder, then choose
**File → Open sample → Install artist pack…** and select the folder containing
the `.ply` projects. Open any installed sample from the same menu; it opens as
an editable copy in Animate. Save As keeps your edits separate. Installed samples
stay available after restarting or upgrading Ply; no launch download or account
is needed. Each project contains its artwork's original source and licence notice.

The v4 engine supports source-authored easing, inheritance and ordered IK used by
comparison-verified artist samples. This is not a general Spine/Rive importer.
Other animation libraries and unsupported features must be tested independently.
For the original examples, see [Spine Raptor](https://esotericsoftware.com/spine-examples-raptor)
and [Spine's shared sample projects](https://github.com/EsotericSoftware/spine-runtimes/tree/4.2/examples).
Noncommercial-only sample artwork remains separate from the app installer and
its licence is retained with portable projects and exports.
