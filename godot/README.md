# Ply for Godot 4

An original, independent 2D skeletal animation importer and player for Ply's own
`ply.runtime` v1, v2 and v3 formats (v1 projects remain supported). No Spine, DragonBones or other proprietary runtime.
No GDExtension compilation or third-party engine dependency is required.
Tested on Godot **4.8 stable** (Linux, headless and OpenGL Compatibility).
Earlier Godot 4 releases and Windows/macOS were not exercised here.

## Quick start

1. Copy the folder `addons/ply` into your game's `res://addons/ply`.
2. In **Project → Project Settings → Plugins**, enable **Ply**.
3. In Ply, export a **runtime** bundle. Copy the whole exported directory
   (usually `rig.plyanim` with `textures/`) under your Godot project's
   `res://`. Keep the relative layout.
4. Godot imports the `.plyanim` into a cached binary Resource with native
   texture dependencies. Add a **PlyPlayer** node (built-in Node2D via the
   registered script class), or attach `addons/ply/runtime/ply_player.gd` to
   a Node2D. Assign the imported `.plyanim` to the **Asset** property.
5. Enter an animation ID or its display name in **Autoplay**, or call
   `play()` from code. The editor shows the rest pose without running animation.
   For texture filtering, use the standard CanvasItem Texture Filter setting.

To see it working first: open this folder as a Godot project and press **F6**
on `demo/demo.tscn` or **F5**. It contains an original courier with three clips,
live two-bone IK, skin switching, events and a weighted scarf. Press **1/2/3** to
change clips, **Space** to pause/resume and **S** to switch skins.

## Game API

```gdscript
extends Node2D
@onready var character: PlyPlayer = $Character

func _ready() -> void:
    character.animation_event.connect(_on_animation_event)
    character.animation_finished.connect(_on_animation_finished)
    character.play("Idle")                         # uses clip's default loop
    character.set_skin("Violet")                   # optional, if the rig has this skin

func attack() -> void:
    character.play("Attack", false, 0.12)           # one-shot, blend from current pose

func _on_animation_event(_clip: String, event_name: String, value: String, _time: float) -> void:
    if event_name == "hit":
        print("Hit event: ", value)                # use event value in your game code

func _on_animation_finished(clip: String) -> void:
    print("Finished: ", clip)
    character.play("Idle", true, 0.12)
```

Prefer stable IDs where several clips/skins have the same display name.
`play(id_or_name, loop_override = null, blend_seconds = 0.0)` returns false for a
missing clip. Crossfade blends the current authored pose toward one incoming
clip (not simultaneous animation layers), applying live IK once after blending.
Authored rotation tracks use scalar interpolation and support full turns. In v2, the incoming clip’s slot/deform channels sample immediately; pose crossfade still blends bones only.

- `pause()`, `resume()`, `stop(reset_pose = true)`, `is_playing()`
- `seek(seconds, emit_events = false)` samples the exact endpoint and defaults
  to silent scrubbing; optional forward-event emission only.
- `position_seconds()`, `duration_seconds()`, `current_animation()`
- `update_mode` Idle, Physics, Manual; `speed_scale` from 0 to 32.
  In Manual, call `advance(delta_seconds)`; no frame callbacks are scheduled.
- `set_skin(id_or_name)` (empty string restores base slot attachments);
  `set_attachment(slot_id, attachment_id)` (empty attachment hides the slot);
  `clear_attachment_override(slot_id)`; `set_slot_visible`, `set_slot_color`,
  `clear_slot_visibility_override`, `clear_slot_color_override`. Manual overrides
  take priority over animated channels and skin/base values until cleared.
  `slot_attachment`, `slot_visible`, `slot_color` and `draw_order()` expose the
  evaluated state. These affect the instance, never the shared resource.
- Bones that sway swing by themselves, also when your game moves, turns or flips
  the node. `sway = false` shows the animation alone. `wind` (-1 to 1) is a breeze on
  top of the figure's own; change it while the game runs. `push_sway(Vector2(0, -400))`
  gives one jolt in pixels a second, for a hit or a landing. `reset_sway()` lets
  everything hang still; call it after you put the figure somewhere else.
- `bone_transform(id)` is in skeleton coordinates; `global_bone_transform(id)`
  provides a Godot world-space socket transform. `attachment_points(id)`
  returns transformed quad corners or deformed mesh vertices in skeleton space.
- Signals: `animation_started(id)`, `animation_finished(id)`,
  `animation_looped(id, count)`, `animation_event(id, event_name, value, time)`.
  Forward crossings emit ordered events once; time-zero markers emit on loop
  wrap, not a newly started clip. `events_skipped(id,count)` reports excess
  events when a very large advance crosses more than 4096 markers.
- Local tools can call `load_source("res://…/rig.plyanim")` to compile an explicit
  raw file once. For exported games use the imported Resource, not raw JSON.

## Compatibility and safety

The versioned runtime contract is specified in [RUNTIME.md](RUNTIME.md).
This implementation supports hierarchical FK, ordered textured slots, skins,
linear/step/cubic Bezier keys, live two-bone IK, weighted and mixed
weighted/unweighted vertices, events and pose crossfades. Runtime v2 adds
animated slot visibility, color, attachment swaps (including hide), full draw
order and per-vertex mesh-local deformation. It does **not** support Spine JSON,
general physics constraints, nested clipping masks, arbitrary mesh editing in
Godot. V3 adds live flexible IK, transform links, cubic paths, polygon
clipping, masked and additive animation mixing, and modular skin sets.
V4 preserves imported-rig inheritance, ordered offset-aware soft IK and
source-compatible curve evaluation. The addon still reads native v1–v3 exports.
This is Ply runtime data, not a direct Spine JSON importer.

JSON is validated during import with limits on file size, object counts, keyframes,
mesh vertices/influences, dimensions and aggregate decoded texture pixels.
The source JSON and each PNG are capped at 64 MiB; unique loaded textures have a 64-million-pixel aggregate budget. Only relative PNG paths within the asset directory are accepted; traversal,
absolute/network paths and symbolic links are refused. Advanced key data has shared 500,000-key, 2-million draw-order index, and 3.2-million deform offset-pair budgets. Godot's regular resource
pipeline imports textures before the rig; it stores external texture references
in the compiled asset. The runtime does not execute data from the JSON.
A malformed or unknown version asset is rejected with an import error.

## Runtime performance

- ResourceLoader caches the compiled rig and imported Texture2D resources.
- IDs, hierarchy and key data are compiled once; playback uses dense packed pose
  buffers and binary-search keyframes. Native curves use 16-step inversion;
  v4 imported curves use ten source-compatible parametric intervals.
- One Node2D per character; no separate scene-tree node per bone or per slot.
- Rigid slots use native textured rectangles in evaluated draw order. Meshes
  submit indexed triangles with cached UV/index arrays; CPU skinning reuses
  vertex buffers. V2 deform data stays packed/shared; bind-space conversions
  are precompiled and mesh offsets are interpolated only for drawn/queried
  attachments. Texture filtering is handled by Godot.
- No ticking when paused/stopped, speed is zero or manual mode is selected.
  No JSON parsing, file reads or texture downloads during playback.
- The included headless update-only benchmark evaluates 80 rigs × 120 ticks.
  On the Linux test machine it took roughly 3 ms per simulated frame for all
  80 rigs combined, excluding GPU drawing. The separate `tests/advanced_bench.gd`
  compares identical three-bone v1 and v2 rigs (80 × 120 update-only samples);
  measured medians of 0.545 ms and 1.029 ms per simulated frame, respectively.
  Actual mesh draw cost, textures, and hardware are project dependent.

## Verification

Run from this folder:

```sh
GODOT_BIN=godot bash tests/verify.sh
```

The script creates a disposable copy, performs the actual editor import, runs
the native runtime smoke suite, imports a genuine Rust exporter fixture and
compares its reference pose matrices and attachment vertices. It also tests the
actual v2 importer using independent affine/easing golden data and real Rust
exported advanced slot and mixed-weight deformation fixtures, then launches
the actual demo scene headlessly. A nonzero exit or Godot script/import error
fails verification. The references live under `tests/fixtures/core_export`, `advanced`, `core_slots_v2`, and `core_deform_v2`;
tests require no network and no user assets.

The parity test compares 15 Rust-sampled poses (1,530 world-matrix components
and 1,320 attachment vertices), with 1e-4 matrix basis / 0.01-pixel geometric
tolerance. The measured maximal vertex discrepancy was 0.007741 pixel at a
near-straight IK joint (f32 Rust versus Godot intermediate floating arithmetic).

The v2 suite checks animated slot state, exact key boundaries and loops, explicit
null attachments, independent instance overrides, malformed input rejection,
and mixed weighted/unweighted deformation with independent affine reference values.
Actual Rust-export parity covers 13 slot samples (maximum color error 0.00000006)
and 11 mesh samples/99 vertices (maximum geometric error 0.000004 pixel).
On a real rendering backend (desktop or Xvfb), run:

```sh
GODOT_BIN=godot PLY_PIXEL_QA=1 bash tests/verify.sh
```

This adds CanvasItem pixel checks for native draw order, attachment changes,
tint, null hiding and deformed mesh silhouettes, including reference pixels
from both actual Rust-exported v2 fixtures. The measured 10,348 checks passed
on Godot 4.8/OpenGL Compatibility with llvmpipe. Not a headless renderer mock.

For the real editor-export visual reference (windowed Godot, not headless):

```sh
godot --path . --script res://tests/core_visual.gd
```

See [NOTICE.md](NOTICE.md) for original-work provenance and third-party notices.


### V3 constraints, runtime input, and polygon windows

Native Rust exports and Godot 4 share the live IK, transform link, path and
clipping semantics in [RUNTIME.md](RUNTIME.md). For pointer-driven targets,
use `player.set_bone_position(target_id, local_position)`; set one authored
channel with `set_bone_component`. These are per-instance overrides applied
before FK/constraints each sample, and cleared with `clear_bone_override`.
No hidden process runs on unplayed, manually updated rigs. Original Lumen,
Kelp, linkage and concave-gradient fixtures check live pose/vertex and rendered
pixel parity using the genuine importer. Run `tests/verify.sh`, and
`PLY_PIXEL_QA=1 tests/verify.sh` on a display for real GPU pixel readback.


For cosmetic randomization in your game, call
`player.set_skin_components(PackedStringArray(["body-red","hat-blue"]))`.
The IDs are authored individual skins, selected in any order at runtime; no
prebaked combination or shared-resource mutation is needed. Empty IDs restore
the authored default. See RUNTIME.md for validation and override priority.
