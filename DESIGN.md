# Ply interface design language

Ply is the skeletal animation member of the same canvas-first game-art tools
as Smock. The work is the character and its movement. The interface must not
turn into a dashboard or a separate AI-designed kit.

## Shared visual language

Use Smock's exact Bricolage 400/600 fonts, dark/light neutral surfaces and
monoline icon geometry. Source of truth: `src/ui/theme.rs`, `icons.rs`,
`motion.rs` and `widgets.rs`. Keep selected controls paper white/dark; do not
invent a brand accent for decorative chrome. Teal rig lines, amber IK/events,
and semantic status colors represent actual editor state. Text is 12–13
logical points, 13–15 bold for controls and 17–19 for dialog heads. Standard
icon targets are 24–36 pt; primary actions 32 pt; 6–9 pt radii; 6 pt spacing.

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
  objects and panels within the same established window. Short restrained
  state transitions (120–200 ms at most) only when intentional; static cached
  icons are preferred. Animation playback and file operations must not spin
  a background loop when idle. On-demand workers keep the editor visible.
- Preserve all rig and animation state across a view change. Undo coalesces
  pointer drags, no unrelated side effect. Confirm destructive project
  changes, preserve source artwork on linked refresh, and describe exactly
  what a resized texture changes before accepting it.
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

Bones and joints use a dark contour plus a restrained bright inner stroke in screen points, independent of artwork luminance and application theme. Selected bones have a thicker warm-paper stroke and a compact backed label; IK targets are amber crosshairs. Check over pale and dark pixels, zoomed out and in both themes. Never let an overlay disappear into a similarly coloured sprite.
