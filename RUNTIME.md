# Ply runtime format 1 (.plyanim)

This is Ply's own original runtime contract, not Spine JSON or a Spine runtime.
The editor exports a new directory containing `rig.plyanim` (UTF-8 JSON) and
relative PNG textures under `textures/`. No absolute paths or traversal are
allowed in runtime texture references. Inspect `assets/sample` and
`cargo run --no-default-features --example export_demo -- <new-folder>` for an
actual exported fixture.

## Document

`schema: "ply.runtime"`, `version: 1`, `canvas: {width,height}` (positive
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
