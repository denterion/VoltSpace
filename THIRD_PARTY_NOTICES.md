# VoltSpace · provenance and notices

Alpha 17 uses original educational models and logical connector layouts. Pin references for Arduino, Raspberry Pi and Espressif are listed in [Mounting](docs/MOUNTING.md). No manufacturer graphics or firmware are bundled.

The Alpha 9 palette glyphs, mathematical typesetting and eight wiring lesson captures are original VoltSpace work under GPL-3.0-only. See [Mounting](docs/MOUNTING.md) for header references.

The silent introduction uses original VoltSpace UI captures and captions under GPL-3.0-only. FFmpeg is a build tool and is not shipped with the application. Header labels follow the pin references in [Mounting](docs/MOUNTING.md). No vendor artwork is included.

VoltSpace contributors distribute the original code under [GPL-3.0-only](LICENSE). The release is provided without warranty. [Corresponding source and packaging scripts](https://github.com/denterion/VoltSpace/tree/v0.1.0-alpha.17) are available at the same release tag. The original workspace icon, branding in assets/branding, programmatic symbols, procedurally generated cases, axial.glb resistor geometry, WGSL shaders, component data and interface screenshots are project resources under the same license. No third-party model pack is included.

## Educational material

**VoltSpace Laboratory**, by the VoltSpace contributors, is licensed under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). See [original lessons](https://github.com/denterion/VoltSpace/blob/v0.1.0-alpha.17/crates/voltspace-labs/src/school/lessons.txt) and assets/examples/laboratory. The teaching examples in assets/examples/alpha adapt these circuits to the project container, including a sinusoidal source for rectification and added digital and thermal experiments. Credit the contributors, keep the license link and indicate changes. The license text is in packaging/licenses/cc.txt, shipped as cc.txt.

## Rust and mathematics

[Inventory of locked dependencies](https://github.com/denterion/VoltSpace/blob/v0.1.0-alpha.17/docs/DEPENDENCIES.md) includes build and test dependencies for Windows GNU and Linux GNU. Each binary package contains DEPENDENCY-LICENSES.txt with target-specific declarations, license texts and notices. Inventory inclusion does not imply runtime linkage. Cargo's alternative MIT/Apache grants allow Apache-2.0, also selected where GPL-2.0-only is an alternative. Combined grants retain their additional terms.

- Bevy, bevy_egui, egui, wgpu, gltf, Rayon, Serde, tracing and their supporting crates retain their upstream notices.
- nalgebra 0.35.0 uses Apache-2.0. faer 0.24.4 and faer-traits 0.24.0 use MIT. See the included faer notices for Eigen-derived SVD code under MPL-2.0 and BSD notices for LAPACK and SuiteSparse AMD/COLAMD. [Unmodified faer source](https://crates.io/crates/faer/0.24.4).
- Some crates omit workspace license files. The notices generator uses the shared Apache-2.0 or MIT-0 text where applicable. Supplemental MIT notices come from the upstream repositories for [faer](https://github.com/sarah-quinones/faer-rs/tree/8dfcceee8eb3d81231366acc9d3f157ac5e7057a), [equator](https://github.com/sarah-ek/equator/tree/9d4107bdd6a75598aed4a60fe46200c9e9f4e653), [nano-gemm](https://github.com/sarah-ek/nano-gemm/tree/806b012a6f5ee0615042bf64675180fb97ff2ccc), [mutants](https://github.com/sourcefrog/cargo-mutants/tree/9685de346012afb9c379432eaf9c6960e22185df) and [pulp](https://github.com/sarah-quinones/pulp/tree/5eb07fd7b68edf0a5e19f71737d315f72a510295).

## Fonts and packaging

The offline manual uses the [mdBook 0.5.4 front end](https://github.com/rust-lang/mdBook/tree/v0.5.4/crates/mdbook-html/front-end) under MPL-2.0, clipboard.js 2.0.4 (MIT), highlight.js 10.1.1 (BSD-3-Clause), and Font Awesome Free 6.2.0 icons by Fonticons, Inc. under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). The original icon credits remain in the HTML. The manual/fonts directory carries the Apache-2.0 license for Open Sans and SIL OFL for Source Code Pro. See manual/*.txt for script licenses.

Experimental AppImage builds also include the [Type 2 runtime](https://github.com/AppImage/type2-runtime/tree/fedfad51acc2860b2916a1eef32ba4a500ff31ef) and its third-party notices in appimage.txt.

epaint_default_fonts 0.36.2 (egui) and 0.38.1 (Hack for schematic export) include Ubuntu Light under Ubuntu Font Licence 1.0, Noto Emoji under SIL OFL 1.1, emoji-icon-font under MIT and Hack with Source Foundry, DejaVu and Bitstream notices. Upstream font notices are reproduced in DEPENDENCY-LICENSES.txt. The fonts are unmodified. Windows setup uses NSIS with zlib compression, see nsis.txt. ngspice is optional and is not redistributed. User-supplied assets remain subject to their own terms.

The separate Alpha 16 trailer uses VoltSpace captures and an original instrumental track generated with OpenAI Sound. The soundtrack is mixed into the release video only.
