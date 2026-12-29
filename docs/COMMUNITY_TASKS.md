# Starter task proposals

These are ideas for discussion, not assigned tickets. Search [existing issues](https://github.com/denterion/VoltSpace/issues) and [PRs](https://github.com/denterion/VoltSpace/pulls) before opening one. Mention the row number, proposed scope and test in your [contribution](../CONTRIBUTING.md).

## Labels for triage

Reuse **good first issue** for a bounded change with clear instructions, **help wanted** for broader contributions, **bug** for reproducible failures, **enhancement** for new behavior, **documentation** for guides and **accessibility** for barriers. Use existing **question**, **duplicate**, **invalid** and **wontfix** when appropriate.

Proposed subject labels are **translation**, **ui/ux**, **3d-rendering**, **simulation**, **numerical-methods**, **testing**, **performance** and **education**. Check spelling and existing equivalents before adding any. Pair one subject with a task type. Reserve beginner labels for reviewed tasks.

## Beginner

| Task and scope | File or module | Done when | Check |
| --- | --- | --- | --- |
| 1. Explain the unloaded divider equation | `book/src/start.md` | Show why changing R2 lowers OUT and name the reference node | Reproduce 6 V and 4.5 V, rebuild the book |
| 2. Add a prediction column to the RC exercise | `book/src/labs.md` | Include the exponential charging law and a second sample at two time constants | Compare both samples with a fresh transient run |
| 3. Illustrate the linked views | `docs/SCHEMATIC.md` | Annotate the existing split view in prose and identify shared selection versus independent placement | Select R2 and move it in each view |
| 4. Write a bilingual instrument glossary | `docs/INSTRUMENTS.md` | Match five panel terms to their EN/RU controls and units | Switch languages and verify each label |
| 5. Document resistor power in the custom part example | `book/src/parts.md` | Derive the 68 mW result and explain the current sign | Repeat with 6.8 V and reversed polarity |
| 6. Add a Linux launch troubleshooting table | `RELEASE_NOTES.md` | Distinguish missing FUSE, display and Vulkan prerequisites | Verify extraction steps on Linux and record the driver |
| 7. Explain a thermal curve | `docs/THERMAL.md` | Walk through initial power and cooling in the bundled thermal project | Compare 25/82 W with the initial reading and observe cooling |
| 8. Make a teacher worksheet for the rectifier | `book/src/labs.md` | Ask learners to mark positive half cycles and state the time window | Run 50 Hz for 40 ms and count two periods |
| 9. Index the existing 3D captures by theme and language | `docs/UI.md` | Link light, dark and split views with descriptive captions | Open each link and match the actual controls |

## Intermediate

| Task and scope | File or module | Done when | Check |
| --- | --- | --- | --- |
| 10. Audit keyboard access to the analysis dialog | `voltspace-editor/src/analysis.rs` | Record focus order, unreachable controls and return focus at 1280 × 720 | Repeat in both languages with Tab, Shift+Tab and Escape |
| 11. Add a bilingual long-label regression | `voltspace-editor/src/tests.rs` | Exercise a narrow properties panel and verify access to the last field | Run editor tests and capture both themes |
| 12. Test an imported resistor after rotation | `tests/catalog.rs`, `voltspace-render/src/models.rs` | Show that a 90° turn keeps pin identity and DC current | Check 680 Ω across 6.8 V before and after the edit |
| 13. Document a SPICE round trip | `docs/ANALYSIS.md`, `voltspace-spice/src/import.rs` | Show a supported divider deck and list data that cannot round-trip | Import, export, reimport and compare OUT |
| 14. Add a counter timing worksheet | `book/src/labs.md`, `docs/DIGITAL.md` | Tabulate the four outputs after reset and the first four active edges | Replay the saved stimuli and compare each bit |
| 15. Record an AC sweep performance comparison | `benchmarks/performance.rs`, `PERFORMANCE.md` | Document CPU, compiler, sample spread and baseline for the 121-point diode sweep | Repeat twice on the same host and retain the baseline |

## Advanced · help wanted

| Task and scope | File or module | Done when | Check |
| --- | --- | --- | --- |
| 16. Characterize conditioning of a resistive divider | `tests/mna.rs`, `voltspace-solver/src/matrix.rs` | Compare analytical voltage error and scaled residual over documented resistance ratios | Run MNA tests and report absolute errors near zero |
| 17. Compare switching transients near a step | `tests/analysis.rs`, `voltspace-solver/src/transient.rs` | Document initial state, sample alignment and tolerances on both sides of the event | Halve the step and compare against a trusted ngspice run |
