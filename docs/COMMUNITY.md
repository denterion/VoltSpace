# The VoltSpace community

Engineering knowledge should be accessible to everyone. Make experiments possible on an ordinary offline desktop. Explain assumptions, publish reproducible examples and welcome questions in English or Russian.

## How to participate

- **Learners and testers** can repeat the [divider experiment](../book/src/start.md) and report the first step where their observations differ.
- **Teachers, writers and translators** can review a lesson, flag an ambiguous unit or compare the English and Russian controls.
- **Engineers and researchers** can supply a derivation, a small reference circuit and justified tolerances. Identify measured, calculated and illustrative values separately.
- **Artists and developers** can improve geometry, accessibility, tools and tests. Include original sources and license information.
- **Reviewers and maintainers** check evidence, explain trade-offs and record decisions. Follow the [code of conduct](../CODE_OF_CONDUCT.md).

## From proposal to decision

1. Search [issues](https://github.com/denterion/VoltSpace/issues) and [pull requests](https://github.com/denterion/VoltSpace/pulls). Pick a [starter idea](COMMUNITY_TASKS.md) or [open an issue](https://github.com/denterion/VoltSpace/issues/new/choose). Report vulnerabilities [privately](../SECURITY.md).
2. Describe the user, experiment and expected outcome. For format, solver or dependency changes, discuss alternatives, compatibility and validation before implementation.
3. Agree on a small testable scope. Use a [topic branch](../CONTRIBUTING.md) and share a draft when feedback would help. Critique the evidence and offer a way to resolve disagreement.
4. Record the chosen approach and unresolved limits in the PR. Maintainers decide whether to merge, defer or request changes. Carry relevant decisions into the [architecture](../ARCHITECTURE.md), [verification matrix](../VERIFICATION.md) or [roadmap](../ROADMAP.md).

## Repository settings for owner review

Suggested description — **Free and open-source 2D/3D circuit simulator built with Rust.**

Keep `rust`, `bevy` and `egui` for the stack, `electronics`, `circuit-simulator`, `simulation` and `spice` for the subject and supported subset, and `education` for the labs. Add `3d` for the workspace, `engineering` and `electrical-engineering` for analysis, and `open-source` for GPL distribution.

Use the [1280 × 640 social preview](../assets/branding/social-preview.png) for shared links. The [banner](../assets/branding/banner.svg) illustrates the divider in the handbook. [Logo](../assets/branding/logo.svg) · [Square icon](../assets/branding/icon.svg).

Discussions are currently disabled. If recurring support questions warrant a separate forum, consider the following categories.

| Category | Purpose |
| --- | --- |
| Announcements | Maintainer release notes and calls for testing |
| General | Introductions and classroom experiences |
| Ideas | Early proposals before a scoped issue |
| Q&A | Answerable setup and measurement questions |
| Show and Tell | Share original circuits and lessons |
| Development | Discuss architecture and numerical trade-offs |

Move actionable work into an issue and link the discussion. Keep security reports private.
