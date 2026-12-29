# Ply

Ply is a native Rust 2D skeletal animation editor for game art, made to share
Smock's canvas-first interaction language and work with Godot. Version 0.1.0
is a **preview** of an original editor and runtime, not a clone of Spine and
not a claim of complete Spine Professional feature parity.

## Run

Linux and Windows native binaries. On Linux install using the release package
and `./install.sh`; open Ply from the applications menu or terminal.
`ply --version` and `ply --help` work without opening a window.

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
4. For a bendable part select its attachment, **Create grid mesh**, then
   bind to a bone, automatically bind the nearest two bones, or choose a
   vertex and set normalized weights. The rest geometry does not jump when
   weights change. IK requires a tip-to-root two-bone chain and a separate
   target bone, created as a child of root or another independent branch.
   Add IK from the hierarchy's IK tab; adjust mix and bend in Properties.
5. Switch to **Animate**, select/create a clip, scrub the timeline and move or
   rotate a bone. In Animate these edits insert transform keys at the playhead.
   **K** keys the selected bone's whole pose. Drag key diamonds to change time,
   select their interpolation in Properties, and use **Curve graph** to edit its
   Bezier handles. Add events at the playhead. **Space** plays/pauses; clips can
   loop and onion skin shows neighboring frames while paused.
6. Save a portable .ply project. File > **Export runtime** exports a new
   directory containing `rig.plyanim` and `textures/`. Add the included
   `godot/addons/ply_runtime` addon to a Godot project and use its importer/player.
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

## Implemented in the preview

- Hierarchical FK rig, local setup/pose transforms, stable IDs, parent/rebind
  operations with rest preservation, bone/slot/attachment editing.
- Textured GPU canvas, cached image/icon geometry, pan/zoom/grid, joint overlays,
  editable regular mesh vertices, normalized per-vertex bone weights and
  nearest-bone binding, analytical two-bone IK.
- Named looping clips, absolute local scalar tracks, linear/step/Bezier
  interpolation, dope sheet, keyframe edits, graph handles, events, onion skin.
- Static back-to-front slot order, slot visibility/tint, skins and alternate
  attachments; coalesced drag undo/redo.
- Versioned portable project save/load with conflict detection, linked Smock
  import/refresh, Godot-compatible own runtime format, texture atlas export
  and rendered PNG sequence export.

## Preview limitations / roadmap

This release does **not** implement Spine import/export or reuse its
proprietary runtime. Animated slot colour/attachment switching or draw-order
tracks, deform animation tracks, arbitrary mesh topology editing, clipping
masks, path/spline constraints, transform/physics constraints, nonuniform
scale IK chains, animation layers/mixing, advanced curve tangent modes,
sprite atlas trimming/rotation, professional multi-selection/multi-key batch
editing and GPU texture compression are not implemented. The editor currently
uses regular generated mesh grids with editable vertices; key edits are
single-key operations. Godot runtime consumes Ply's independently documented
v1 contract. See [RUNTIME.md](RUNTIME.md). Verify against a real project before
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
```

Core model and I/O are independent of the desktop UI. GPU drawing resolves
slot/attachment IDs and skin mapping once per structural edit, reuses FK
pose/deformation buffers and caches texture uploads. Playback redraws on
demand; idle has no polling loop. The [design contract](DESIGN.md) constrains
layout, accessibility and visual QA. Third-party art/font notices in
[THIRD_PARTY.md](THIRD_PARTY.md); no application source license is granted.
