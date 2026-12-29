# Contributing to VoltSpace

English and Russian are welcome. You can help without knowing Rust. Try a lesson, check a reference value or explain where you got stuck.

## Pick a task

Search [open issues](https://github.com/denterion/VoltSpace/issues) and [PRs](https://github.com/denterion/VoltSpace/pulls) first. Check [starter ideas](docs/COMMUNITY_TASKS.md) if the queue is empty. Comment with a proposed test and agree on scope before starting large changes.

| Experience | Good starting points |
| --- | --- |
| Beginner | Clarify a manual step, translate a label, test an example or fix a clipped caption |
| Intermediate | Add a component using an existing model, improve an instrument panel, test import or export |
| Advanced | Investigate numerical methods, solver kernels, GPU rendering or electromagnetic models |

For a bug, reproduce on current main with a small synthetic circuit. Give the version, OS, steps, expected and actual readings, and relevant driver or display settings. Redact logs and screenshots. Never attach a private project. Follow [Security](SECURITY.md) for vulnerabilities.

## Setup

Install Git. Download and run the [rustup installer](https://rustup.rs/) for your platform. Match CI with Rust 1.101.0. On Windows use MinGW-w64 on PATH with the GNU host used in CI, or Visual Studio C++ Build Tools and Windows SDK for MSVC. On Ubuntu install the native build dependencies and use a Vulkan driver.

```sh
sudo apt-get install g++ pkg-config libx11-dev libxkbcommon-dev libxkbcommon-x11-0 libudev-dev
```

Select **Fork → Create fork** on [GitHub](https://github.com/denterion/VoltSpace). Replace YOUR-LOGIN with your GitHub login. For a text-only edit you can skip Rust and use GitHub’s file editor on your fork.

```sh
git clone https://github.com/YOUR-LOGIN/VoltSpace.git
cd VoltSpace
git remote add upstream https://github.com/denterion/VoltSpace.git
git switch -c docs/divider
rustup toolchain install 1.101.0 --component rustfmt,clippy
rustup override set 1.101.0
cargo run --locked -p voltspace-app
```

The first build downloads dependencies. With a populated cache, add `--offline`. Run from a writable directory. The [workspace](Cargo.toml) shares one lockfile across 14 crates. Start in `voltspace-app` for startup, `voltspace-editor` for interactions, `voltspace-render` for drawing and `voltspace-solver` for analysis. See the [developer guide](book/src/develop.md) and [architecture](book/src/architecture.md).

## Make one change

1. Write a failing regression test for a bug. Document equations, units, reference node, polarity, assumptions and error tolerances for models. Check current direction and power balance. Never substitute invented readings for unsupported physics.
2. Keep both dictionaries synchronized. For UI work check both projections, languages, keyboard use, narrow windows and reopening a saved project. Include real captures.
3. Update affected examples, format notes and limitations. Include asset sources and redistribution terms. Dependency changes need Cargo.lock and the [inventory](docs/DEPENDENCIES.md).
4. Run relevant checks. For documentation install the checker in a virtual environment with `python -m pip install --only-binary=:all: --require-hashes -r .github/docs-requirements.txt`. Run `python .github/check_docs.py` after staging new files and `mdbook build book` for manual changes. For Rust run the focused test first, then the workspace checks.

```sh
cargo test --locked -p voltspace-labs
cargo fmt --all --check
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
cargo test --locked --workspace
cargo build --locked --workspace
```

For external comparisons set `VOLTSPACE_NGSPICE` to an absolute path to a trusted console binary before testing. Report ignored tests.

## Submit a pull request

For example, after editing the divider instructions on your branch, run

```sh
git add book/src/start.md
git diff --cached --check
git diff --cached
git commit -m "Clarify the voltage divider measurement"
git push -u origin docs/divider
```

Choose **Compare & pull request** against `denterion/VoltSpace:main`. Link the issue, explain the observable change and list checks, skipped cases and remaining limits. Use a draft for early review. Discuss feedback respectfully and push follow-up commits to the same branch.

Code contributions use [GPL-3.0-only](LICENSE). Original laboratory teaching materials use [CC BY 4.0](THIRD_PARTY_NOTICES.md). Read the [community guide](docs/COMMUNITY.md) and [code of conduct](CODE_OF_CONDUCT.md).

## Как участвовать

Можно писать по-русски. Выберите [задачу](docs/COMMUNITY_TASKS.md), проверьте открытые обсуждения в Issues и опишите способ проверки. Создайте форк и отдельную ветку по [инструкции](#setup). Для правки текста достаточно редактора GitHub.

Для ошибки приложите минимальную обезличенную схему, версию ОС, Rust и при необходимости видеодрайвер. Для численной модели приведите уравнения, единицы, направления токов, баланс мощности и допустимую погрешность. Добавьте регрессионный тест. Проверьте обе проекции, языки, минимальный размер окна и чтение файла после перезапуска. В PR укажите результаты проверок, пропуски и ограничения. Соблюдайте [правила общения](CODE_OF_CONDUCT.md).
