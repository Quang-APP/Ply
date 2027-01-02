# Ply: 10 native showcases

[Back to Ply](README.md) · [Full guide](GUIDE.md)

## Editor in 0.1.9

| Light workspace | Curve graph |
| --- | --- |
| [![Light workspace with resized inspector](docs/showcase/ply-019-light-workspace.png)](docs/showcase/ply-019-light-workspace.png) | [![Curve graph](docs/showcase/ply-019-curve-graph.png)](docs/showcase/ply-019-curve-graph.png) |

[Grouped Dope Sheet in dark theme](docs/showcase/ply-019-dope-sheet.png) · Klea by Skadii, [CC BY 4.0](assets/course/Klea-LICENSE.md).

## Actual application showcases

![The course: a paper dragon on three handles](docs/showcase/ply-070-course.png)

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
| Owl: actual additive XY pose control over original idle and blink. | Open cubic paths drive weighted blades; [closed-path followers](docs/showcase/08-closed-path.jpg) maintain spacing and wrap. |
| **09 · Polygon clipping** | **10 · Transform constraints** |
| [![Clipping](docs/showcase/09-clipping.jpg)](docs/showcase/09-clipping.jpg) | [![Transform constraints](docs/showcase/10-transform-constraint.jpg)](docs/showcase/10-transform-constraint.jpg) |
| Moving waveform stays visible only within its authored aperture. | Drive related geometry from a target transform and independent rotation/translation/scale mix. |

[Showcase attribution, source links and licenses](docs/showcase/ATTRIBUTION.md).
Peasant by ruberboy (CC0), Elfina by dmzzangetsu (CC BY 4.0). Owl pictures
are noncommercial only. Other samples use Ply's
original technical artwork.

