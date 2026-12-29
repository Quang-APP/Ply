# Ply for Godot 4

An original, independent 2D skeletal animation importer and player for Ply's own
`ply.runtime` v1 format. No Spine, DragonBones or other proprietary runtime.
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
Authored rotation tracks use scalar interpolation and support full turns.

- `pause()`, `resume()`, `stop(reset_pose = true)`, `is_playing()`
- `seek(seconds, emit_events = false)` samples the exact endpoint and defaults
  to silent scrubbing; optional forward-event emission only.
- `position_seconds()`, `duration_seconds()`, `current_animation()`
- `update_mode` Idle, Physics, Manual; `speed_scale` from 0 to 32.
  In Manual, call `advance(delta_seconds)`; no frame callbacks are scheduled.
- `set_skin(id_or_name)` (empty string restores base slot attachments);
  `set_attachment(slot_id, attachment_id)` (empty attachment hides the slot);
  `clear_attachment_override(slot_id)`; `set_slot_visible`, `set_slot_color`.
  These affect the instance, never the shared resource.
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
This implementation supports hierarchical FK, static ordered textured slots,
static visibility/color (with per-instance overrides), skins, linear/step/cubic
Bezier keys, live two-bone IK, weighted and mixed weighted/unweighted vertices,
events and transition crossfades. It does **not** support Spine JSON, animated
draw order or attachment/visibility/color timelines, per-vertex deform tracks,
path/physics constraints, arbitrary mesh editing in Godot, or multiple layered
simultaneously running animation clips. Those are outside v1's format.

JSON is validated during import with limits on file size, object counts, keyframes,
mesh vertices/influences, dimensions and aggregate decoded texture pixels.
The source JSON and each PNG are capped at 64 MiB; unique loaded textures have a 64-million-pixel aggregate budget. Only relative PNG paths within the asset directory are accepted; traversal,
absolute/network paths and symbolic links are refused. Godot's regular resource
pipeline imports textures before the rig; it stores external texture references
in the compiled asset. The runtime does not execute data from the JSON.
A malformed or unknown version asset is rejected with an import error.

## Runtime performance

- ResourceLoader caches the compiled rig and imported Texture2D resources.
- IDs, hierarchy and key data are compiled once; playback uses dense packed pose
  buffers, binary-search keyframes and the specified 16-step Bezier inversion.
- One Node2D per character; no separate scene-tree node per bone or per slot.
- Rigid slots use native textured rectangles in original draw order. Meshes
  submit indexed triangles with cached UV/index arrays; CPU skinning reuses
  vertex buffers. Texture filtering is handled by Godot.
- No ticking when paused/stopped, speed is zero or manual mode is selected.
  No JSON parsing, file reads or texture downloads during playback.
- The included headless update-only benchmark evaluates 80 rigs × 120 ticks.
  On the Linux test machine it took roughly 3 ms per simulated frame for all
  80 rigs combined, excluding GPU drawing. This is not a universal FPS promise.

## Verification

Run from this folder:

```sh
GODOT_BIN=godot bash tests/verify.sh
```

The script creates a disposable copy, performs the actual editor import, runs
the native runtime smoke suite, imports a genuine Rust exporter fixture and
compares its reference pose matrices and attachment vertices, then launches
the actual demo scene headlessly. A nonzero exit or Godot script/import error
fails verification. The reference fixture lives under `tests/fixtures/core_export`;
tests require no network and no user assets.

The parity test compares 15 Rust-sampled poses (1,530 world-matrix components
and 1,320 attachment vertices), with 1e-4 matrix basis / 0.01-pixel geometric
tolerance. The measured maximal vertex discrepancy was 0.007741 pixel at a
near-straight IK joint (f32 Rust versus Godot intermediate floating arithmetic).

For the real editor-export visual reference (windowed Godot, not headless):

```sh
godot --path . --script res://tests/core_visual.gd
```

See [NOTICE.md](NOTICE.md) for original-work provenance and third-party notices.
