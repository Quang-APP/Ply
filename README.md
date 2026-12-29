# Ply

Ply is a native Rust 2D skeletal animation editor for game art, made to share
Smock's canvas-first interaction language and work with Godot. Version 0.1.2
is a **preview** of an original editor and runtime, not a clone of Spine and
not a claim of complete Spine Professional feature parity.

**[Download Ply for Linux or Windows](https://github.com/Quang-APP/Ply/releases)**

## Actual application showcases

![Alien rig open in the real Ply Learn editor, source artist study](docs/showcase/artist-alien-learn.jpg)

*Artist-authored Alien in a completed real Learn exercise. Copyright Esoteric
Software LLC; private noncommercial study, [original license](assets/course/private-art/Alien-LICENSE.txt).
No proprietary Spine runtime is incorporated.*

Ten verified feature groups, captured from the running native app. The
screenshots are evidence of the corresponding demonstration, not mockups
or a claim of complete interoperability with another format.

| 01 · Reusable textures | 02 · Frame-based attachment animation |
| --- | --- |
| [![Texture reuse](docs/showcase/01-texture-reuse.jpg)](docs/showcase/01-texture-reuse.jpg) | [![Frame swap](docs/showcase/02-frame-swap.jpg)](docs/showcase/02-frame-swap.jpg) |
| Peasant: 16 shared textures, 3 artist clips; measured runtime vs lossless frames on this specific project. | Owl: actual eyelid attachment keys at 0, 0.5 and 0.7 seconds, reusing the source artist’s closed-eye image. |
| **03 · Transitions and layering** | **04 · Weighted mesh deformation** |
| [![Layer transitions](docs/showcase/03-transitions-layering.jpg)](docs/showcase/03-transitions-layering.jpg) | [![Weighted mesh](docs/showcase/04-weighted-mesh.jpg)](docs/showcase/04-weighted-mesh.jpg) |
| Timed transitions, weights and bone masks in the native Mixer. | Artist Elfina's original topology and weights; imported source IK/physics clips are baked, not live simulation. |
| **05 · Modular skins** | **06 · Inverse kinematics** |
| [![Skin components](docs/showcase/05-modular-skins.jpg)](docs/showcase/05-modular-skins.jpg) | [![Live IK](docs/showcase/06-inverse-kinematics.jpg)](docs/showcase/06-inverse-kinematics.jpg) |
| Combine independent cosmetic components with shared motion. | Native live target solving and controlled one/two-bone chains. |
| **07 · Additive and directional blending** | **08 · Path constraints** |
| [![Live directional mixer](docs/showcase/07-direction-blend.jpg)](docs/showcase/07-direction-blend.jpg) | [![Weighted open paths](docs/showcase/08-open-path.jpg)](docs/showcase/08-open-path.jpg) |
| Owl: actual additive XY pose control over original idle and blink, verified Learn exercise. | Open cubic paths drive weighted blades; [closed-path followers](docs/showcase/08-closed-path.jpg) maintain spacing and wrap. |
| **09 · Polygon clipping** | **10 · Transform constraints** |
| [![Clipping](docs/showcase/09-clipping.jpg)](docs/showcase/09-clipping.jpg) | [![Transform constraints](docs/showcase/10-transform-constraint.jpg)](docs/showcase/10-transform-constraint.jpg) |
| Moving waveform stays visible only within its authored aperture. | Drive related geometry from a target transform and independent rotation/translation/scale mix. |

The private learning course also uses real artist Owl meshes, with
editable vertices and weights, attachment swaps, and live directional
mixing over its source idle/blink clips.

| Actual Owl mesh workspace | Compact Vietnamese Learn |
| --- | --- |
| [![Owl mesh lesson](docs/showcase/artist-owl-mesh.jpg)](docs/showcase/artist-owl-mesh.jpg) | [![Compact Vietnamese Learn](docs/showcase/artist-owl-compact.jpg)](docs/showcase/artist-owl-compact.jpg) |

[Showcase attribution, source links and licenses](docs/showcase/ATTRIBUTION.md).
Peasant by ruberboy (CC0), Elfina by dmzzangetsu (CC BY 4.0). Alien and Owl
private study screenshots are noncommercial only. Other samples use Ply's
original technical artwork.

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

1. In Smock export **Rig assets for Ply**, or open a v1 manifest directly.
   With no Smock project yet, start Ply and inspect the sample.
2. In **Setup**, use **Draw bone (B)**: select a parent bone, drag from its
   joint/pivot to the next joint. Select each artwork slot and use **Bind to
   bone**; rebind preserves the bind-pose appearance. Reparent before animating;
   reparenting that would introduce shear or invalidate authored keys is refused.
3. Select a bone and use **Move (G)** or **Rotate (R)**, or set numeric rest
   transforms in Properties. Slots can be reordered, hidden, tinted,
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
   normalized weights, a 0–100% heatmap, configurable radius/strength, nearest
   two-bone or slot binding, and exact selected-vertex values. The rest geometry does not jump when
   weights change. IK requires a tip-to-root two-bone chain and a separate
   target bone, created as a child of root or another independent branch.
   Add IK from the hierarchy's IK tab; adjust mix and bend in Properties.
5. Switch to **Animate**, select/create a clip, scrub the timeline and move or
   rotate a bone. In Animate these edits insert transform keys at the playhead.
   **K** keys the selected bone's whole pose. Drag key diamonds to change time,
   select their interpolation in Properties, and use **Curve graph** to edit its
   Bezier handles. Shift-click multiple keys across tracks, then drag the
   selection as one group or delete it together; undo restores the group.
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
7. Save a portable .ply project. File > **Export runtime** exports a new
   directory containing `rig.plyanim` and `textures/`. Add the included
   `godot/addons/ply` addon to a Godot project and use its importer/player.
   Export texture atlas (PNG + region JSON) or animation sequence (PNG + frame
   manifest) for workflows that don't need a live skeletal runtime.

Smock links are under Hierarchy > Assets. **Refresh textures** reads the linked
manifest explicitly. Existing rig, mesh weights, keyframes, slot draw order
and artwork anchor remain intact. New layers are appended; missing layers
keep their old texture. Same-size updates replace pixels without moving the
rig; crop-origin changes are reported, not silently applied. Resized images
are skipped until you explicitly accept; accepting replaces the pixels but
keeps the existing attachment dimensions and UV geometry, so the new art is
stretched to the original rig geometry. **Edit in Smock** launches the linked
local source if Smock is installed; it never runs a server.

The File menu also provides **File path…** for explicit path entry when an OS
file picker is unavailable.

In a compact window drag the timeline divider to resize, or collapse the
timeline with its minus button (transport stays visible). All timeline
commands, including FPS, are available in the overflow menu. Properties and
hierarchy scroll independently; drag their divider to adjust the split.

## Implemented in the preview

- Hierarchical FK rig, local setup/pose transforms, stable IDs, parent/rebind
  operations with rest preservation, bone/slot/attachment editing.
- Textured GPU canvas, cached image/icon geometry, pan/zoom/grid, joint overlays,
  dedicated Mesh workspace, conservative alpha-fit, manual simple outline,
  regular grids, bounded topology editing and normalized per-vertex weight painting and
  nearest-bone binding, analytical two-bone IK.
- Named looping clips, absolute local scalar tracks, linear/step/Bezier
  interpolation, dope sheet, keyframe edits, graph handles, events, onion skin.
- Keyed slot visibility, interpolated RGBA tint, attachment switching,
  animated back-to-front draw order, skins and alternate attachments.
- Dense mesh deform tracks, including mixed weighted/unweighted vertices,
  linear/step/Bezier interpolation; visual vertex dragging.
- Shift-click multi-key selection across scalar and advanced tracks,
  collision-safe group retime and deletion; coalesced drag undo/redo.
- Versioned portable project save/load with conflict detection, linked Smock
  import/refresh, Godot-compatible own runtime format, texture atlas export
  and rendered PNG sequence export.

## Preview limitations / roadmap

This release does **not** implement Spine import/export or reuse its
proprietary runtime. Multi-contour/hole drawing, direct edge splitting, nested
clipping masks, general physics constraints, nonuniform
scale IK chains, advanced curve tangent modes,
sprite atlas trimming/rotation, marquee selection, batch copy/paste,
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

Open **Learn animation** from the File menu or press **F2**. A resizable
lesson dock appears alongside the actual canvas, hierarchy, Properties and
timeline. Hide it with F2 or the dock's close button; reopening resumes
the same lesson. The 31 bilingual lessons in nine stages cover artwork
preparation and Smock manifest import; mechanical-arm pivots, parenting and
FK; humanoid IK and artist-authored walk; real character mesh editing and
weights; keys, easing and retiming; owl tail idle, Alien jump timing and
gameplay cues; reusable textures,
discrete image swaps, timed transitions, masked override and directional additive
blending, combined skins; open and closed paths, polygon clipping and linked
transform constraints; Godot runtime export and review. Lumen and Kelp are
original editable technical rigs. The export reference is Klea by Skadii,
CC BY 4.0 (source and attribution in THIRD_PARTY.md).

The private-use default build includes two artist-authored study rigs,
Alien and Owl (Esoteric Software LLC), integrated into 12 of the 31
lessons. Klea also replaces the previous generic walk example. Practice
variants retain the original high-resolution artwork, while the course
asks you to edit the real mesh, weights, timeline, wink attachment keys
and live additive XY mix rather than a diagram. Original transform
constraints and authored shear are sampled into local keys; Ply's mix
is evaluated live. These licensed studies are strictly noncommercial,
with original license notices in `assets/course/private-art/`.
Future public/commercial builds must disable `private-course-art` and
omit those assets and screenshot references; the same 31 lesson IDs
and alternate fixtures remain. See [THIRD_PARTY.md](THIRD_PARTY.md).

Choose a lesson and work directly in the editor while one contextual cue
stays visible. The outline, rationale and interactive illustration are
optional disclosures. Advanced lessons teach the actual editor features, not
a secondary illustration. Use your current project where appropriate, or
explicitly open a practice/reference copy through
the ordinary unsaved-changes confirmation. No existing files are overwritten.
The dock observes relevant actual edits, selections, playhead positions or
successful exports; a result checklist distinguishes technical observations
from artistic judgment. Completing a lesson advances the dock without
modifying the open rig, selection, playhead or camera. Progress persists under
the Ply configuration directory on explicit lesson transitions. The course is
lazy: hiding it stops observation and demo playback, with no background timer.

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
The same live rig exports to Godot using the independent documented
v3 format. Existing v1 and v2 projects stay compatible. Clipping overlap
uses the last matching window; nested masks and general physics are not claimed.
See [RUNTIME.md](RUNTIME.md).

### Animation mixer and modular skins (runtime v3)

In Animate, press **F3** (or Timeline options → Animation mixer) to create a saved mix. Add ordered clip layers, select Override/Additive, adjust weight, choose bone subtree masks, use layer timing for start/end/fades/rate/phase. 2D blend layers have a draggable direction pad and editable source points. Transport and scrubbing preview combined pose without rewriting source keys. Return to Animate to edit source keys. Colored time bars show spans/fades, events in status. Mix presets survive save/reopen and export PNG sequences or Godot runtime. In Setup → Skins, + offers a skin set. Add/reorder components, activate or make default. See RUNTIME.md for exact semantics and Godot API.
