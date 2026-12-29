# Building release candidates

Publish each completed update as a separate GitHub release. Bump the workspace version and lockfile, update both READMEs, release notes, notices and changelog, then verify the matching commit and packages. Use a fresh `v<version>` tag and mark alpha builds as pre-releases. Attach the offline installer, portable ZIP and SHA256SUMS for that version. Verify the public asset digests after upload. Preserve earlier tags and downloads.

For an offline Windows rebuild run `Build-VoltSpace.cmd` from the checkout with PowerShell 7, Python 3.11+, Rust GNU, MinGW-w64, cached locked crates, mdBook 0.5.4 and NSIS 3 installed. To supply tool paths directly use `pwsh -File packaging/build-windows.ps1 -Nsis C:\tools\NSIS\makensis.exe -MdBook C:\tools\mdbook.exe`. The script disables network access in Cargo and rebuilds the executable, manual, portable ZIP, localized installer and checksum list. The budget counts the staged payload with 4 KiB rounding plus 2 MB overhead. End users need only the setup EXE.

Start with a clean tagged checkout. Use Python 3.11+, Rust 1.101.0, mdBook 0.5.4 and NSIS 3 with zlib on Windows. The native packaging targets are x86_64-pc-windows-gnu and x86_64-unknown-linux-gnu. Check the CI toolchain, versions and dependency inventory before changing a target.

1. Run the developer checks from book/src/develop.md and `cargo audit`. Review warnings, licenses, media and the exact staged file list. Never stage local settings, private examples, recovery files or credentials.
2. Build the manual with `mdbook build book`. Run `cargo build --locked --release -p voltspace-app` in a clean environment. Remap local home prefixes with rustc's --remap-path-prefix for public binaries.
3. On Windows run `python packaging/package.py windows target/release/voltspace-app.exe --nsis "C:\Program Files (x86)\NSIS\makensis.exe"`. On Linux run `python packaging/package.py linux target/release/voltspace-app`. The output is under dist/. Run `bash packaging/appimage.sh dist/*.tar.gz` on Linux with squashfs-tools. The runtime digest is pinned. Recheck provenance before updating it.
4. Verify checksums against the final downloads. Test a clean install and removal with a synthetic project in the working directory. Launch on each advertised platform and record what was tested. Publish the exact matching source tag and notices with any binary distribution.

The VoltSpace workflow runs checks on pushes and pull requests. Manual dispatch also builds release artifacts without publishing. For an existing tagged Linux archive, dispatch Check Linux release archive on a revision with the matching Cargo.toml version and supply the local SHA-256. It checks AppImage extraction, then tests startup under Xvfb and software Vulkan. No workflow has release write permissions.

Run `cargo test --locked -p voltspace-editor release_examples` to validate the eight checked-in projects. Set VOLTSPACE_EXPORT_EXAMPLES=1 only in a clean development checkout to regenerate them with fresh UUIDs. Review changes before committing.
