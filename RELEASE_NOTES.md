# VoltSpace 0.1.0-alpha.1

First public preview for students, educators and circuit simulation developers. English and Russian UI. The built-in course is in Russian.

## Downloads

- Windows x64 portable ZIP and per-user setup EXE. These files are unsigned. Extract the ZIP before starting VoltSpace.exe. Install into an empty directory.
- Linux x86-64 tar.gz. Experimental cross-build for glibc 2.35 or later. Extract, enter the directory and run `./voltspace` with X11 or XWayland and Vulkan.
- Linux AppImage. Run `chmod +x VoltSpace-0.1.0-alpha.1-linux-x64.AppImage` and launch the file. Without FUSE use `./VoltSpace-0.1.0-alpha.1-linux-x64.AppImage --appimage-extract` then `./squashfs-root/AppRun`. The launcher uses `$XDG_DATA_HOME/voltspace` or `~/.local/share/voltspace`.
- The supplemental crate-sources ZIP contains 447 unmodified crates.io archives checked against Cargo.lock for the two release targets. Download the GitHub source archive for the application itself.
- Check files against SHA256SUMS. Source and build scripts are available at [the exact release tag](https://github.com/denterion/VoltSpace/tree/v0.1.0-alpha.1). No macOS build has been verified.

Open manual/index.html for offline help. Drag assets/examples/alpha/rc.voltspace into the window. Run Transient with C1 selected and check for approximately 3.79 V at 1 ms. The transformer uses the dedicated lab 16 protocol. For the rectifier set the stop time to 0.04 s.

## Before reporting results

The workspace passed 135 tests on Windows GNU and Ubuntu, including ngspice comparisons. The Windows ZIP was launched and the installer removed without deleting a test project. The [AppImage packaging revision](https://github.com/denterion/VoltSpace/tree/2b227d705cb3797a37d72efc5007ef139255373f/packaging) uses the tagged Linux executable. [CI verified extraction and startup](https://github.com/denterion/VoltSpace/actions/runs/52335439452) on Ubuntu 24.04 with Xvfb and software Vulkan. Direct FUSE mounting and physical Linux GPUs remain untested. Cargo audit 0.23.0 reported one unmaintained transitive dependency, paste 1.0.15 (RUSTSEC-2024-0436). The external ngspice process has no OS-enforced memory quota.

Back up projects and use a writable directory. Some 3D parts only have visual models. The field, thermal and mounting tools have restricted assumptions. SPICE support covers a subset, with ngspice supplied separately by the user. On narrow displays move the analysis window away from node labels. No manufacturing or safety certification is implied.

[Report a reproducible problem](https://github.com/denterion/VoltSpace/issues/new/choose) with a minimal synthetic circuit and units. [Report vulnerabilities privately](https://github.com/denterion/VoltSpace/security/advisories/new).

## Кратко по-русски

Первая публичная Alpha. Сохраните копии проектов. Выберите переносимый ZIP или установщик Windows для текущего пользователя. Linux-сборка экспериментальная. Для начала перетащите проект из assets/examples/alpha в окно программы. [Руководство на русском](https://github.com/denterion/VoltSpace/blob/v0.1.0-alpha.1/README.ru.md).
