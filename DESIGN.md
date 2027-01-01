# Ply interface design language

Ply is the skeletal animation member of the same canvas-first game-art tools
as Smock. The work is the character and its movement. The interface must not
turn into a dashboard or a separate AI-designed kit.

## Shared visual language

Use Smock's exact Bricolage 400/600 fonts and dark/light neutral surfaces.
Source of truth: `src/ui/theme.rs`, `sheets.rs`, `icons.rs`, `motion.rs` and
`widgets.rs`. Canvas and panels stay neutral, so the artwork is judged without a
tint; colour lives in the icons, in what is chosen, in bones and on the
timeline, and always says what a thing is about:

| About | Front / back sheet, dark theme |
| --- | --- |
| Bones and joints, the main action | `#3ec9b0` / `#1c7f86` |
| Cutting, meshes, weights, removing | `#ff7f6a` / `#b5405f` |
| Keyframes, playback, the playhead | `#ffc64d` / `#d9772e` |
| Motion: constraints, sway, mixing | `#b79bff` / `#6a55cf` |
| Pictures, slots, files | `#6db8ff` / `#3767c4` |
| Selecting and general | `#f5f1e8` / `#8f8a80` |

The light theme has deeper colours of its own in `Family::colours`; a test keeps
both at a readable contrast on the panel and on a chosen tile.

The icons are ours: two sheets of paper on one another, the front one bright, the
one behind darker, a gap of the ground between them. Filled shapes, no thin
outlines. They are drawn in `tools/sheets.py`, which both apps share; run it after
a change and look at every icon at 20 px in both themes and chosen before keeping
it. Text is 12–13 logical points, 13–15 bold for controls and 17–19 for dialog
heads. Standard icon targets are 24–36 pt; primary actions 32 pt; 6–9 pt radii;
6 pt spacing. The tabs of the hierarchy carry their names.

The centered canvas owns the available space. A compact left tool rail,
fixed-height title/options bar, right Properties/Hierarchy sidebar (264 pt
logical; independently scrollable), and bottom timeline share a single native
window. Resize dividers change only adjacent regions; changing selection
replaces Properties content, never moves the hierarchy or footer.

## Interaction and motion

- One action, one name/icon/shortcut. Tooltips expose implemented shortcuts,
  purposeful controls are visible and precise numeric values editable. Do not
  show an inactive or placeholder toggle to advertise a future feature.
- All menus, dropdowns and popovers are floating overlays anchored to their
  control, constrained to the viewport and dismissible by outside click or
  Escape. Opening/closing them must not reflow, resize, or move neighboring
  controls or the dialog. Menus show the real current selected state.
- No transient blank, flash, recreated window, intermediate layout shift,
  unnecessary animation or animation freeze. Switch Setup/Animate, selected
  objects and panels within the same established window. Short restrained 120 ms ease-out hover, press and toggle feedback occurs
  inside fixed hit targets; glyphs remain pixel-snapped and cached at the
  same physical size. Mixed-width transport controls reserve the complete
  row height from the first item, with common optical glyph size and baseline;
  button hit widths are independent of visual size. What is chosen sits on a tile of its own colour. The File menu's Reduce motion preference persists and
  makes interface transitions immediate. Animation playback and file operations must not spin
  a background loop when idle. On-demand workers keep the editor visible.
- Preserve all rig and animation state across a view change. Undo coalesces
  pointer drags, no unrelated side effect. Confirm destructive project
  changes and preserve source artwork on linked refresh. A drawing that comes
  back from Smock in another size keeps every pose, mesh and weight.
- Export or save through explicit user actions. Never silently overwrite a
  changed project or existing export folder. Show useful operational status,
  not decorative progress or repeated guidance.

## Release checklist

Use the actual built native app, not mockups. Compare 1360×850, 1024×720,
820×560, light/dark and English/Vietnamese. Inspect canvas, properties,
hierarchy, timeline, popups and tooltips; confirm no unnatural layout shift,
clipping, overlapping controls or flash. Compare screenshots before, while
open, and after dismissing a dropdown; verify adjacent control geometry
stays identical. Capture multiple frames through selection/Setup/Animate
switches and playback, no blank intermediate frame. Verify Escape, outside
click, keyboard focus and real keyboard shortcuts, not only visual controls.

Perform an animator workflow from actual Smock assets: stable crop and layer
order, create parented bones with pivots, rebind/reparent preserving rest
geometry, pose and IK, mesh weights and normalization, dope sheet keys and
ease graph, events and repeated playback, undo/redo, save/reopen, runtime
export compared to Godot. Verify linked refresh preserves existing bone
transforms, slot order, keys and mesh geometry; warn on missing, resized
or crop-origin-changed art. Check measured rig evaluation throughput and
idle redraw; do not claim tablet or OS-specific tests that did not run.

## Rig overlay contrast

Bones and joints use a dark contour plus a restrained bright inner stroke in screen points, independent of artwork luminance and application theme. Bones are two teal sheets, one bright and one dark. Selected bones have a thicker warm-paper contour and a compact backed label; IK targets are violet crosshairs. Whatever is under the pointer grows a little and shows its name before it is pressed. Check over pale and dark pixels, zoomed out and in both themes. Never let an overlay disappear into a similarly coloured sprite.


## Advanced animation interactions

Slot visibility, tint, attachment, and draw order are edited in Setup or
keyed in Animate. A first keyed change at nonzero time seeds a zero-time
baseline; absent tracks preserve setup. Use semantic glyphs and a single
current-state inspector. Discrete keys use hollow diamonds; interpolated
keys are filled. Dope sheet rows show target and property with sampled value,
and use virtualized rows and bounded visible key ranges. Shift-click adds or
removes keys from the selection; dragging any selected key retimes the group
without changing spacing or replacing conflicting keys. Delete and undo
operate on the whole group. Mesh deform uses the actual weighted mesh handles,
does not modify bind geometry, and uses a copy-on-write dense offset key.
An expanded timeline must leave the entire tool rail usable, including after
window resize. In the compact 820×560 editor keep the canvas and full pose
transform visible, elide titles with full-title hover, show duration and
frame/time in the toolbar, and place lower-priority commands in the same
native overflow menu. The timeline divider resizes vertically and the
collapse button preserves transport controls. Properties and hierarchy have
independent scrolling and a draggable split. A selected mesh vertex defaults
to its strongest existing influence and actual normalized weight; selecting
another influence shows that influence's current value before applying an
edit. Native keyboard shortcuts work with a focused key; text edits retain
their local keyboard handling.



## Contextual Learn dock

The canvas remains the only primary composition. Learn is a compact,
resizable utility region (230 pt default), visually aligned with the
Properties panel. The outline is a simple numbered list grouped by topic,
with a single completion count and quiet completed marks. During practice
the outline is hidden, accessible by one native back icon. Returning to the
current lesson maintains its observation and checklist. No progress bars,
intro cards, duplicate resume controls or decorative preview blocks.

A lesson opens directly to one actionable cue in the actual editor. The
header has the lesson position and native options/close icons. The body
contains its title, current instruction, and the one required action when
a project must be chosen. Other project choices are in the native options
menu. Details and optional interactive illustrations are explicit, reversible
disclosures, never a separate concept screen or a prerequisite. Real
numbered canvas marks indicate exact joint placement, and the next cue follows
observed user actions. On success, a technical observation and a human
review question remain distinct. The footer keeps Next stable; progression
never modifies the rig, camera, selection or playhead. Copy replacement
always uses the normal unsaved-changes check. Cancel does not clear evidence.

Hidden Learn schedules no repaint, runs no observation, and pauses demos.
Progress persists only on explicit navigation/completion. QA both 1360×850
and 820×560, dark/light, EN/VI: outline, live cue, real canvas targets,
incorrect and correct technical gates, optional details, unsaved cancel,
timeline, hide/resume and unchanged editor state.

## Design review: avoid generated-interface clutter

Before implementing any surface, identify its task, native reference
screen, visual focal point, and exactly which information/actions need to
appear now. Keep the rest available on demand. Evaluate the rendered app,
not the implementation or an idealized mock-up.

- **One composition.** The user's actual artwork, document or timeline is
  the focal point. Supporting controls should not become a competing
  dashboard. Check at the smallest supported window and the usual desktop.
- **Remove duplication.** Every title, label, status, icon and progress
  indicator must answer a distinct question. If two say the same thing,
  remove one. Hide secondary controls behind a familiar contextual menu.
- **Useful density.** Space belongs to the work; large low-information
  containers, unnecessary padding, repeated pill buttons, and ornamental
  preview boxes waste attention. Use the native outline, flat text and
  separators. Radius and shadow belong to interactions, not every group.
- **Hierarchy and color.** Use the app's type scale, tokens and icon geometry.
  Only one main action at a time. Semantic colors signal actual state;
  neutral chrome must not compete with artwork. Match both themes, and
  verify longer localized text without relying on tiny sizes.
- **Motion and state.** No unrequested walkthrough, transition that changes
  the layout during work, forced illustration, or moving hover targets.
  Keep docks, headers, and action positions stable. Help should be accessible
  when needed and dismissible without losing the user's work.
- **Proof.** Inspect native before/after screenshots and perform actual
  workflows, including negative cases, cancel, resize and accessibility.
  Simplification must not hide required functions or manufacture completion.

These criteria draw on NN/g's research on [generic AI prototyping layouts](https://www.nngroup.com/articles/vague-prototyping/)
and [contextual help](https://www.nngroup.com/articles/onboarding-tutorials/),
and OpenAI's guidance on [deliberate frontend composition and verification](https://developers.openai.com/blog/designing-delightful-frontends-with-gpt-5-4).
They are applied here to a native canvas-first editor, not to a generic
web page.

## Mesh workspace (Setup)

M / Edit mesh is a contextual same-canvas mode. If nothing is selected,
prompt for artwork rather than showing an inactive tool. Focus the selected
attachment and dim other artwork, reveal its asset row, and compress the
inactive timeline into a footer; restore the original canvas camera and
timeline when leaving. The compact Edit / Weights tabs and floating tool
bar are independent of the main header. Display only actionable creation
tools until a mesh exists. The larger compact property region shows brush
settings without scrolling; context-specific scrolling avoids inherited
offsets when leaving. Tooltip shortcuts describe actual input. Escape first
dismisses any popup, then cancels an outline, then exits the mesh context.

Auto-fit uses a conservative alpha-support hull, staggered interior control
points and constrained local Delaunay refinement. Reject degenerate,
self-crossing and nonmanifold edits; fall back to a clearly reported regular
grid if triangle quality is poor. Manual outline supports simple concave
boundaries. Insert inside a triangle and interpolate UV, position, influence
weights and each deform key; remove a vertex and remap indices/offsets.
Move preserves UV mapping, refuses local face folds, validates the resulting
boundary on release. Whole-mesh replacement confirms loss of existing
topology/weights/deform keys before mutation. Weight brush binds normalized
influences without moving setup artwork. Selected influence has a 0–100%
heatmap; explicit inspect mode does not paint. Setup topology tools never
appear in Animate (deform offsets only).

Cache wire edges and incident triangles, selected preview geometry and
one-bit alpha masks for accurate transparent artwork selection. Painting
does not rebuild the rig or allocate mesh geometry every dab; position
preserving normalized weight changes rebuild only at stroke completion.
Triangulation is done only in explicit create/edit operations, never
playback or idle. Check actual mesh quality on original sample silhouettes,
small/dense edit timing, hover tips, keyboard undo/redo, popup Escape,
compact dark/light VI, and key-array preservation after save/reopen.

## Language

English is the default on a clean install, independent of OS locale. Use
short, precise English-first terminology throughout the editor, course,
export operations and tooltips; Vietnamese is an optional translation, not
a different interaction or layout. Explicit language choices persist locally
across restarts and installer updates; launch flags override one session.
Keep the English view the first native visual QA pass, then check Vietnamese
for longer labels, clipping, and equivalent actions. Never translate project
asset names or identifiers; they belong to the user's document. The English
path performs no translation-map initialization and no preference polling.


### Constraint authoring

Use the existing hierarchy Constraints tab and native + menu instead of a
second editor shell. Properties scroll independently for each selected
constraint; the hierarchy reveals the selected row. Show only the selected
path/window control geometry in the canvas: high-contrast fixed-size handles,
quiet green contours, selected amber handle. Setup drags are one undo gesture.
Use existing numeric fields, scroll and responsive sizing; no permanent side
cards, no overlay blocking the timeline. Animate driver/target bones in the
normal timeline and keep constraints live. Avoid per-frame path-table rebuilds
when world-space anchors are unchanged.

### Mixer workspace

F3 uses the existing timeline area, not a modal/window. Clip and blend mode dropdowns, mask and timing are anchored overlays; adjacent controls do not move. Actual layer span/fade bars and playhead when width permits. At small sizes scroll within timeline; canvas and hierarchy remain accessible. Preview is read-only for source keys with live pose values, not disabled fake edit fields. Selection, transport and skin preview remain functional.

### Dope sheet (0.1.9)
- A fixed Summary row aggregates exact-time bone and advanced channel keys throughout the clip, independent of filters. Events stay on their separate row. Click an exact pose to select, Shift-click to add/remove, drag in Animate to retime atomically; collisions leave every selected key untouched and one drag is one undo.
- Bone rows collapse to pose summaries; expand to show existing Position X/Y, Rotation, Scale X/Y channels. A star pins a bone; pinned bones remain above unpinned bones and visible during selection focus. The channel toolbar exposes search, pinned-only and selection focus. The splitter changes only label width while dragging.
- Frame-number ruler follows FPS. Shift-drag a preview loop or set endpoints through the channel popup. The preview range is clip-scoped, non-destructive and used only while Loop is enabled; exported clip length is unchanged. The graph toggle keeps time and key selection.
- Blue translation, green rotation, violet scale, and amber advanced/event keys have separate dark/light contrast palettes. Hollow Step keys hold without a connector; interpolation segments use a subdued line. Dense overlapping timestamps are visibly clustered rather than accidentally retimed as unrelated poses. Click a cluster for an anchored, virtualized exact-item chooser (including simultaneous events); drag only an explicitly selected key or pose, or zoom in. Visible rows and key ranges are virtualized; cached indexes rebuild only for source changes or an accepted retime.

### Settings
Appearance, language, motion and editor display preferences live in one centered in-window Settings modal, opened from the File menu or Ctrl+,. Changes apply live and use the same durable preference store; the app never opens a second window or changes workspace geometry. Existing quick theme/language controls point to the same values. Escape or the close button dismisses preferences.

The Properties/Hierarchy divider is draggable horizontally from the pane edge and double-click resets it. It stays within 202–540 pt with the remaining workspace clamped to a usable canvas width; a narrow viewport never overwrites the stored requested width. Channel and Properties widths persist independently.
