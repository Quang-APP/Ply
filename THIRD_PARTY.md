# Third-party notices

Ply is a private project; no application source license is offered by this
notice. Klea is the licensed default sample; the legacy original technical puppet remains for regression fixtures.

- Bricolage Grotesque typefaces: SIL Open Font License 1.1, see
  `assets/fonts/OFL-Bricolage.txt`. Font files match the Smock design assets.
- Lucide outline icons (ISC) and Feather-derived icons (MIT), pinned to
  [2be8263e72a5ec3b8ca07b4b64ed5385a5a545b5](https://github.com/lucide-icons/lucide/tree/2be8263e72a5ec3b8ca07b4b64ed5385a5a545b5/icons).
  See `assets/licenses/LUCIDE.txt` for the exact upstream notices and
  `assets/icons/lucide-sources.json` for original SVGs, checksums and semantic
  mapping. `tools/generate_lucide.py` emits true path curves; no third-party
  runtime dependency is added for SVG parsing.
- Rust libraries are recorded in Cargo.lock and carry their own upstream
  licenses (egui/eframe, glam, serde, image, rfd, tiny-skia and dependencies).
  Their license terms are unaffected by Ply's private source status.

## Course reference artwork: Klea

“Klea” by [Skadii](https://www.artstation.com/skadiii), licensed under
[Creative Commons Attribution 4.0 International (CC BY 4.0)](https://creativecommons.org/licenses/by/4.0/).
Original project: https://rigby2d.com/demos/#community-klea .
Changes: coordinate-system adjustment and conversion to Ply v2; original sparse
FK curves preserved and original artwork unchanged. The licensed artwork is
not covered by any separate application source license. Full attribution and
the creator's license notice are included in `assets/course/Klea-ATTRIBUTION.txt`
and `assets/course/Klea-LICENSE.md`. Include this credit when redistributing
the practice project or exports containing the artwork.

The texture-reuse lesson cites measured runtime and sprite-sequence storage
for [Peasant (animated)](https://opengameart.org/content/peasantanimated) by
ruberboy, CC0 1.0 Universal. The Peasant art is not embedded in this course;
the figures describe this specific measured project, not a universal ratio.

## Optional private noncommercial course artwork

Alien (2013) and Owl (2018), copyright Esoteric Software LLC. Original sources:
[Alien](https://github.com/EsotericSoftware/spine-runtimes/tree/4.2/examples/alien)
and [Owl](https://github.com/EsotericSoftware/spine-runtimes/tree/4.2/examples/owl).
The original project files permit derivative work; individual image licenses
permit redistribution with the license but explicitly forbid commercial use.
See the original `assets/course/private-art/Alien-LICENSE.txt` and
`Owl-LICENSE.txt`, and `ATTRIBUTION.txt` for adaptations. They are not
covered by Ply's application/source terms. No Spine runtime code is used.
Keep the author credit and individual license with copies or exports.

The artist rig payloads are embedded once per fixture in the default
private build; they are decoded only when opening a practice copy. Every
exercise is a fresh in-memory copy. For public/commercial builds, **remove
these art files, their screenshots/references, and build with
`--no-default-features --features desktop`**. The original 31 lessons and
stable progress IDs remain, with appropriately licensed alternative fixtures.
Never distribute the private art in a commercial project.

Additional artist source examples in 0.1.3: Speedy, Goblins, Mix-and-match, Windmill, Vine and Coin (Esoteric Software LLC). Each original individual license is bundled in `assets/course/private-art/*-LICENSE.txt`; source links and adaptation scope are listed in `ATTRIBUTION.txt`. Goblins includes two distinct authored character variants. Windmill and Owl derive native teaching variants from one existing texture payload, avoiding duplicate embedded raster bytes. Source-fidelity baked references are clearly distinguished from sparse authoring practice, and live teaching constraints are not claimed to reproduce unsupported source constraints. These images are not for commercial use.

## Optional Artist Samples

The additional personal-study artist pack is distributed separately from the
application and its source repository. Each portable sample includes its original
artwork licence and source notice; exported projects retain these notices. A
noncommercial sample does not grant rights to commercial game distribution.
