# Release gate

The first public-facing build is a development preview, not a claim of feature
parity with another editor. Every exposed control must perform its name. Keep
unimplemented capabilities out of menus, and distinguish limitations in README.

## Functional round trip

- From a clean user installation, open a real articulated sample and start a
  project. Rig, pose, edit timeline, scrub/play, edit interpolation, undo and redo.
  Save, quit, reopen and compare output. Verify invalid/corrupt inputs are
  rejected without altering the open project.
- From an installed Smock with multiple layers/groups, export to Ply; maintain
  original positions, alpha, stacking, stable IDs. Rig/keyframe, edit the source
  art, export/refresh again; check pose, rig and animation remain intact.
  Dimension changes require deliberate acceptance, not silent deformations.
- Export a portable runtime package and consume it in a real Godot project.
  Compare representative poses, attachment placement, playback timing and events
  against the editor. A successful JSON parse alone is not sufficient.

## Visual and interaction QA

Use the actual compiled application, never design mockups. Inspect the primary
workspace, inspector, tree, timeline, lightweight menus, dialogs, hover tooltips,
and empty/populated states in dark/light, English/Vietnamese at 1360x850,
1024x720 and the actual minimum window; check Large Controls/DPI and verify
overflows, spacing, labels, focus, contrast, no small stray artifacts.
Use a sample with actual artwork, not an empty canvas. Test playback, keyboard
shortcuts and pointer drag in actual GUI. Record screenshots with each build.
Respect reduced motion. Idle work must sleep when no animation/playback/inputs
require redraw; animation and dragging must remain responsive. Quantify core
evaluation/large rig performance and disclose actual hardware/software renderer.

## Packaging

Native Linux installer is per-user. It launches from the system menu, uses no
sudo, and uninstall never clears projects or preferences. Windows installer
is per-user; portable ZIP as fallback. Check clean install and uninstall in CI.
Release uses the exact tested main SHA, per-asset SHA-256 and immutable build
tag. Preview builds are marked prerelease; no signed/notarized claims.
The inactive workflow template is activated at `.github/workflows/build-release.yml`
only when a compilable source tree and locked dependencies have been integrated.
