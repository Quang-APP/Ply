# Ply runtime formats 1–4 (.plyanim)

This is Ply's own original runtime contract, not Spine JSON or a Spine runtime.
The editor exports a new directory containing `rig.plyanim` (UTF-8 JSON) and
relative PNG textures under `textures/`. No absolute paths or traversal are
allowed in runtime texture references. Inspect `assets/sample` and
`cargo run --no-default-features --example export_demo -- <new-folder>` for an
actual exported fixture.

## Document

`schema: "ply.runtime"`, `version: 1`, `2`, `3` or `4`, `canvas: {width,height}` (positive
integer pixels). All IDs are stable nonempty strings, unique within each
collection. Arrays are ordered. Coordinate system: canvas origin top-left,
positive X right, positive Y down; rotation radians, positive clockwise on
screen. Transform `{x,y,rotation,scale_x,scale_y}` defaults to `0,0,0,1,1`.
Local matrix is T · R · S. World = parent world × local. Scale values are
signed; the editor prevents singular scales (absolute value below 0.0001).

- `bones: [{id,name,parent:null|string,rest:Transform,length:number}]`.
  Topological order, parents before children, root parent null. Bone tip is
  its world transform applied to (length,0).
- `slots: [{id,name,bone,attachment:null|string,visible:bool,color:[r,g,b,a]}]`.
  Back-to-front draw order; visible defaults true, colour defaults [1,1,1,1].
  Colour components are in [0,1], multiply texture RGBA.
- `attachments: [{id,name,slot,texture,width,height,transform,mesh:null|Mesh}]`.
  The attachment belongs to its named slot, texture is relative PNG; width
  and height are the unscaled visual geometry in pixels. Quad local origin
  is top-left, corners (0,0),(w,0),(w,h),(0,h). Transform is local to slot bone.
- `skins: [{id,name,slots:{slotId:attachmentId}}]` and
  `default_skin:null|string`. A selected skin overrides only named slots;
  otherwise use slot.attachment. Null attachment hides a slot.
- Mesh: `{vertices:[{x,y,u,v,weights:[{bone,weight,x,y}]}],triangles:[u32]}`.
  UVs are normalized [0,1], top-left origin. Triangle indices are zero-based,
  triples. Vertices with no weights use slot-bone world × attachment transform.
  Weighted vertices use sum of each bone-world-applied weight-local (x,y)
  multiplied by weight. Per-vertex weights are nonnegative, normalized to one
  within 0.002, max 16 influences, no duplicate bone. Mixed weighted/unweighted
  vertices are allowed. Texture coordinates do not deform.

## Animation

`animations:[{id,name,duration,loop,tracks:[{bone,property,keys:[{time,value,
interpolation,curve?}]}],events:[{time,name,value}]}]`.

Duration/time in seconds. Positive duration 0.01–3600. `loop` defaults true.
Property one of `x`, `y`, `rotation`, `scale_x`, `scale_y`. Tracks for each
bone/property unique, keys sorted strictly by time. A missing or empty track
uses rest. Before first key hold first; after last hold last. Key value is
absolute local scalar, not rest offset. Rotation interpolates scalar radians
(full authored turns), not shortest arc. For scale, sampling values near zero
clamps magnitude to 0.0001 preserving sign (zero becomes positive).

Left key controls the segment: `linear`, `step` (hold until right key), or
`bezier`. Curve array [x1,y1,x2,y2], all in [0,1], default
[0.25,0.1,0.25,1]. Solve cubic x with 16 bisection iterations on [0,1],
evaluate cubic y; interpolate left to right value by y. Endpoints exact.
Loop playback wraps by positive modulo duration. A scrub / explicit sample
clamps to [0,duration], including exact endpoint.

Events have nonempty name and string value (default empty). Normal forward
playback emits events whose time is > previous and <= current time, ordered
by time. On a loop crossing, emit events after previous time up to duration,
then events from zero through current time. Scrubbing doesn't emit events.

## Two-bone IK

`constraints:[{id,name,upper,lower,target,mix,bend}]` optional ordered list.
Lower parent must equal upper; target must be independent of the upper
subtree. Mix [0,1], bend ±1. FK first, then constraints in array order;
recompute FK after each applied constraint.

Work in upper-parent coordinates. Let P = world matrix of upper's parent
(or identity), target = P^-1 × target world origin, delta = target −
(upper.x,upper.y). Require upper sx≈sy>0, lower sx>0, lower local x≈upper.length
and y≈0, positive bone lengths and nonsingular P. Relative near tolerance:
abs(a-b) <= max(0.0001, 0.0001 × max(abs(a),abs(b))).
l1 = upper.length × upper.sx, l2 = lower.length × upper.sx × lower.sx.
Clamp d=|delta| between abs(l1-l2)+0.0001 and max(min,l1+l2−0.0001).
Elbow = acos(clamp((d²−l1²−l2²)/(2·l1·l2),−1,1)) × bend.
Upper goal = atan2(delta.y,delta.x) − atan2(l2·sin(elbow),l1+l2·cos(elbow)).
Lower goal = elbow. Mix rotations using shortest-angle difference:
r + (((goal-r+π) mod 2π)−π) × mix. Invalid animated chain is skipped
safely. Parent nonuniform transform is handled in parent coordinates.
Runtime export carries live constraints; it does not bake them into tracks.

## Limits

Version 1 intentionally supports scalar transform tracks, static slot order,
static visibility/color, skin attachment overrides, mesh vertices/weights and
two-bone IK. It does not claim Spine format compatibility or its proprietary
runtime. Animated draw order, deform tracks, path constraints, blending
between multiple simultaneously playing clips and physics constraints are
not part of this format version.


## Runtime version 2: optional advanced animation channels

The entire v1 document, transform tracks, events, skins and IK contract stays
valid. Version 2 is emitted only for animations with advanced data. It adds these
**optional animation object fields**; absent or empty channel arrays use base/skin
state, but an individual track must contain at least one key. A v1 document containing nonempty v2 data is
rejected rather than silently dropping it. Importers must sample exact keys
and hold the first/last values before/after their range.

- `visibility_tracks:[{slot,keys:[{time,value:bool}]}]`: discrete visibility.
- `color_tracks:[{slot,keys:[{time,value:[r,g,b,a],interpolation,curve?}]}]`:
  components 0–1; outgoing linear/step/Bezier same as scalar bone tracks.
- `attachment_tracks:[{slot,keys:[{time,value:attachmentId|null}]}]`: discrete
  attachment replacement; ID must belong to the keyed slot, explicit null hides.
  An animation override takes precedence over the current skin/base attachment.
- `draw_order_keys:[{time,value:[slot IDs]}]`: the entire back-to-front slot
  permutation, with each slot exactly once. It is a discrete channel. New editor
  slots append to existing keys and removed slots are removed from all keys.
- `deform_tracks:[{attachment,keys:[{time,value:[[dx,dy],...],interpolation,curve?}]}]`:
  dense per-vertex offsets in original mesh-local pixels, exactly one pair per
  original vertex, finite numbers. Quad attachments cannot have deform tracks.
  Offsets interpolate by component with the outgoing easing.

Track targets must be unique per channel within a clip; times are finite,
strictly increasing, in [0,duration]. Appearance is independent per player.
Manual Godot slot visibility/color/attachment overrides remain highest priority
until explicitly cleared. `play()` pose crossfades blend bones and apply IK
once; slot state, draw order and deform sample the incoming animation rather
than blending two simultaneous clips. `stop(false)` retains the evaluated pose
and appearance, while `stop(true)` restores defaults (and persistent manual
instance overrides). Scrub and loop event behavior are identical to v1.

### Mesh deformation and weights

For an unweighted vertex with original position `p` and sampled mesh-local
offset `d`, output `current_slot_world × attachment_local × (p+d)`.
For a weighted vertex with stored local bind positions `q_i`, influence weights
`w_i` and bones `i`, precompute bind-basis conversion
`B_i = basis(inverse(rest_world[i]) × rest_slot_world × attachment_local)`
from **rest FK**, without IK. Then sample
`sum_i w_i × current_world[i] × (q_i+B_i×d)`. The offset is a vector, so only
the basis acts on it (translation is excluded). This preserves nonuniform and
rotated bind transforms and mixed weighted/unweighted geometry. UVs and triangle
indices do not deform. Invalid/singular reference rest transforms fail import.

Godot compiles track IDs to dense indices, key data and offsets to packed
shared arrays, and bind conversions once. Per-player deformation segment
indices/mixes are reused; offsets are interpolated only for a drawn or queried
mesh. The aggregate import budget covers 500,000 keys, 2,000,000 draw-order
indices and 3,200,000 deform offset pairs, in addition to v1 file/mesh/texture
limits. Unknown versions remain rejected.

## Version 3: live constraints and clipping

The following fields are optional arrays at the runtime document root.
Files without any v3 fields continue to use v1 or v2; a v1/v2 importer
must refuse v3 instead of silently ignoring its constraints.

- `live_ik:[{id,name,upper,lower:null|string,target,mix,bend,stretch,max_stretch}]`.
  Upper is the only driven bone if lower is null. Target must be independent
  of the upper subtree; a two-bone chain requires a connected direct child.
  Mix [0,1], bend ±1, stretch defaults false, max_stretch [1,4] defaults 1.5.
  Single-bone IK rotates toward the target in parent space and, optionally,
  extends positive local X scale up to the bounded factor. Two-bone IK uses
  the v1 analytic solve; if stretching is enabled and target distance exceeds
  total length, multiply upper X and Y scales uniformly by
  `1+(clamp(distance/(l1+l2),1,max_stretch)-1)*mix`, then solve with extended
  segment lengths. Authored pose is restored each sample so stretch never
  compounds. Invalid posed chains skip safely. Near-straight chain tolerance
  remains 0.0001 parent-space units.
- `transform_constraints:[{id,name,bone,target,translate_mix,rotate_mix,scale_mix,offset:Transform}]`.
  The independent target may be an ancestor, but not the driven bone or its
  descendant. Goal = inverse(driven parent's world) × target world × offset.
  Translation mixes independently; rotation uses shortest-angle mix toward
  goal's X axis; signed scale goal is [length(X),determinant/length(X)].
  This projection deliberately does not write shear into local TRS. All
  mixes default to 1 except scale_mix, which defaults to 0.
- `path_constraints:[{id,name,closed,points:[{bone,x,y,weights?:[{bone,x,y,weight}]}],followers:[{bone,position,rotation_offset}],driver:null|string,position,translate_mix,rotate_mix}]`.
  Cubic Bézier controls are bone-local pixels, sequential 3n+1 with shared
  endpoints. Closed path repeats the first point exactly (same anchor and
  coordinates and influence arrays). Each control may use a single anchor or
  optional normalized 1–16 bone influences. A weighted control is the sum
  of each bone-world-applied local (x,y) × weight; unweighted controls use
  their base anchor. Weights are positive, unique bone IDs, sum to 1 within
  0.002. No input bone (including weighted influences) may depend on a
  driven follower. Ordinary bone tracks move the anchors independently;
  the weighted control continuously follows their combined pose. Existing
  unweighted v3 imports and cached resources remain compatible.
  Sampled path points are world-space and cumulative length
  uses 32 uniform subdivisions per cubic; inverse arc lookup interpolates t
  and evaluates the true cubic and its analytic tangent. Static world
  controls reuse cached arc tables. Followers are independent of path inputs
  and each other (no ancestor/descendant follower pair). Fraction =
  constraint.position + optional driver's authored local X + follower.position.
  Closed wraps positive modulo one, open clamps to [0,1]. Follower translation
  and tangent angle are converted through its parent inverse, rotate offset
  is radians in parent coordinates, both mixes [0,1] default 1.
  Degenerate animated paths skip safely. Limits: 4096 total controls and 4096
  total followers; constraints (including IK) share 4096 IDs.
- `clipping:[{id,name,bone,polygon:[[x,y],...],start_slot,end_slot}]`.
  Simple, non-self-intersecting polygon of 3–64 vertices, bone-local pixels.
  Concave polygons are triangulated; geometry is clipped with interpolated
  original texture coordinates, preserving weighted/deformed mesh geometry
  and tint. Start/end slots are inclusive in current back-to-front draw order,
  even if no attachment is visible at the range endpoints; reversed range
  is inactive. If multiple windows match one slot, the last declared wins
  (no nested/intersected masks). Max 64 windows and conservative worst-case
  clipping geometry budget of 1.2 million output vertices over the whole
  document; oversized files are rejected before playback. A singular animated
  window hides affected geometry safely instead of drawing unmasked content.

Order: sample authored animation/layers and manual local overrides, compute
FK, apply legacy IK in order, v3 live IK in order, transform constraints in
order, path constraints in order. Recompute FK after each applied constraint.
The Rust editor, PNG sequence rasterizer and Godot renderer all use the
same geometry semantics. In Godot, `set_bone_position(id,Vector2)` and
`set_bone_component(id,"x"|"y"|"rotation"|"scale_x"|"scale_y",value)`
persist per-instance overrides through animation updates (no asset mutation),
`clear_bone_override(id)` restores clip/rest. Call only when controls change;
manual-update rigs do no background processing.

Authoring: Setup → Constraints hierarchy → + to create IK, Transform,
Path or Clipping. Select a path or clipping window to edit its points by
dragging the overlaid controls directly in Setup with Select/Move, or use
numeric properties. Path influences can bind multiple anchors while preserving
the setup curve and normalizing the other weights. Direct weighted control
drag changes all influence-local points consistently. Change anchor bones,
followers, position, mixes, slot
range and offsets with the same native property editor. Undo restores the
whole committed gesture. In Animate, animate the ordinary anchor/target/
driver bone tracks; live constraint solving remains active.

## Runtime v3 — animation mixes and modular skin sets

Version 3 is selected when composition is present (other v3 features may also require it). Old v1/v2 JSON and the single-clip evaluation path remain compatible. A mix is an ordered composition of existing clips, not rewritten/baked keys. It can preview, save/reopen, export runtime JSON and PNG sequences.

```json
{"mixes":[{"id":"walk-aim","name":"Walk + aim","duration":2,"loop":true,"layers":[{"source":{"type":"clip","animation":"walk"},"mode":"override","weight":1,"mask":null,"start":0,"end":null,"fade_in":0,"fade_out":0,"rate":1,"phase":0},{"source":{"type":"directional","points":[{"animation":"aim-low","x":-1,"y":0},{"animation":"aim-high","x":1,"y":0}],"x":0,"y":0},"mode":"additive","weight":0.6,"mask":["spine"],"start":0.2,"end":null,"fade_in":0.3,"fade_out":0,"rate":1,"phase":0}]}],"skin_sets":[{"id":"outfit","name":"Outfit","skins":["helmet","jacket","boots"]}],"default_skin_set":"outfit"}
```

- Evaluation starts from setup; layers blend only authored bone scalar properties, slot tint and mesh deformation. Missing tracks leave lower layers intact. Override = lower × (1 − gain × authored weight) + weighted samples × gain; additive = lower + (weighted sample − setup × authored weight) × gain. Rotations remain scalar radians (authored turns); scale is clamped away from zero. Colors clamp to [0,1]. Deform offsets use attachment-local v2 coordinates; additive reference zero.
- Null mask covers every bone. An empty list covers none. Named roots include descendants; slots/attachments inherit their owning bone's mask. Draw-order keys apply only on unmasked override layers.
- Active range is start through end (null means duration); gain = weight × minimum of linear fade-in/out ramps. Phase = (time − start) × rate / mix.duration + phase_offset; individual clip seconds = phase × clip.duration. Loop clips wrap, nonloop clips clamp. At a scrubbed exact mix endpoint, positive integer phase holds clip endpoint.
- 2D points have x/y in [−1,1], unique positions. Exact sample point gives weight one; otherwise normalized inverse squared distances. Continuous control plane, not a proprietary blend tree. All sources share normalized phase.
- Override discrete visibility/attachment/order uses the greatest authored point weight (first wins ties); switch at gain ≥ 0.5. Additive never changes identity/order. Constraints run after composition, not per-layer.
- Each active playing layer emits crossed markers. Directional source emits only its dominant point's events, avoiding duplicate footsteps. Seek silent unless explicitly requested forward. Godot emits `mix_event(mix_id,layer,animation_id,event_name,value,event_time)` and bounds event advances. Legacy clip events remain compatible.
- A single legacy skin retains old behavior. A skin set starts with default single skin (if present) then each component in declared order; later mappings win. Missing mappings preserve earlier/default/base attach. Default set takes priority initially. Duplicate component IDs and dangling refs rejected. Setting a single skin clears set selection.
- Limits: 256 mixes, 16 ordered layers/mix, 2–8 directional points, 16 skin components/set. Stable bone IDs validated. Per-player controls and state; source resource shared/immutable-by-convention.

Godot 4 runtime: `play_mix(id_or_name, loop_override=null, blend_seconds=0)`, `set_mix_direction(layer_index, Vector2(x,y))`, `set_mix_layer_weight(index,w)`, `select_skin_set(id_or_name)`. Existing play/pause/resume/stop/seek/advance, clip play and getters work with mixes. `play`/`play_mix` blend duration starts from current displayed channel state, including interrupted transition. Live transition bone rotations use shortest arc (authored turns remain scalar); colors and deforms blend linearly; attachment/order/visibility switch halfway. Manual slot overrides retain priority. No daemon.

Reproduce Rust-origin fixtures with `cargo run --no-default-features --example export_mix -- <new-folder>`. Godot tests compare 24 Rust poses and skin/mesh/order/tint, event delivery, instance-local direction and live transition interruption.

### Live runtime parameter overrides

Godot exposes instance-local, validated controls without mutating the
shared imported resource or starting playback:

- `set_transform_constraint_mix(id,translation,rotation,scale)`, each [0,1].
- `set_transform_constraint_offset(id,position:Vector2,rotation,scale:Vector2=Vector2.ONE)`, target-local TRS, radians.
- `set_path_constraint_position(id,position)`; normalized turns plus any driver.
- `set_path_constraint_mix(id,translation,rotation)`, [0,1].
- `set_ik_constraint_mix(id,mix,bend=1)`, [0,1], bend ±1, legacy/flexible IK.
- `set_live_ik_stretch(id,stretch,max_stretch=1.5)`, maximum [1,4], flexible IK only.
- `clear_constraint_override(id)` restores original asset values.

Each successful call reevaluates once, so a paused/manual instance responds
immediately. Overrides persist across clip/mix switches; a new asset clears
them. Invalid input/unknown IDs return false with no mutation.


The runtime can also combine arbitrary component skin IDs on an instance:
`set_skin_components(PackedStringArray(["body-red","hat-blue"]))` composes the
default single skin plus the listed skins, in order, with last mapping winning.
Use an empty array to restore the project's default skin/set. Unknown IDs,
duplicates and lists over 16 reject without changing the active mapping.
`set_skin` or `select_skin_set` clears the explicit component list; existing
animation attachment keys and per-slot manual overrides retain priority.
The component mapping is built only when set; no per-frame composition or
background processing is required.

## Runtime version 4: imported-rig compatibility

`imported_rig: {inherit: {boneId: mode}, ik: [{id,upper,lower,target,bend,softness,stretch,mix}]}`
is optional and requires version 4 when present. Earlier readers must reject
v4 rather than silently drop a constraint or interpret curves differently.
Projects without this field use the unchanged native semantics.

Inheritance modes: `normal` (parent world times local), `only_translation`
(parent-transformed position with local linear axes), `no_scale` (normalize
the parent's transformed local rotation direction, then restore authored local
scale and parent handedness), and `no_rotation_or_reflection` (remove the
parent's rotation and reflection from its linear basis before applying local
axes). Bind-space deform conversions use these same world transforms.

Imported curves retain the authored control values, with x coordinates in
[-0.02, 1.02] and y in [-10000, 10000]. Interpolate linearly between ten
uniformly parameterized cubic samples; do not clamp away overshoot. Before
the first imported key, preserve the setup value (or previous mixer layer);
this applies to transform, color, visibility, attachment, order and deform
tracks. All ordinary v1–v3 key semantics remain unchanged.

After legacy IK and before ordinary v3 live constraints, process imported IK
in list order. Each IK solves a two-link triangle using the lower bone's actual
authored pivot offset, not a nominal upper-bone length. Softness uses a
continuous quadratic over the last part of the reach, before stretching.
Apply authored mix and bend, and recompute hierarchy between constraints.
The analytic solve requires a normally inherited, uniformly scaled upper
chain (positive local upper/lower x scale); unsupported geometry or singular
evaluated chains skip rather than distorting or emitting non-finite coordinates; `skipped_imported_ik` exposes a per-evaluation count. Per-instance
`set_ik_constraint_mix` can override mix and bend without mutating the asset.
No Spine player or runtime code is required.
