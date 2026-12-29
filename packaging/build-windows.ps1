# Windows x64 GNU. All dependencies must already be installed on the build host.
param([string]$Nsis = "makensis.exe", [string]$MdBook = "mdbook.exe")
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot -Parent
Push-Location $root
try {
    $env:PATH = "$HOME\.cargo\bin;$HOME\.cargo\voltspace-tools\mingw64\bin;$env:PATH"
    if ($MdBook -eq 'mdbook.exe' -and (Test-Path target/tools/md/mdbook.exe)) {
        $MdBook = (Resolve-Path target/tools/md/mdbook.exe).Path
    }
    if ($Nsis -eq 'makensis.exe' -and (Test-Path "${env:ProgramFiles(x86)}\NSIS\makensis.exe")) {
        $Nsis = "${env:ProgramFiles(x86)}\NSIS\makensis.exe"
    }
    $Nsis = (Get-Command $Nsis -CommandType Application).Source
    $MdBook = (Get-Command $MdBook -CommandType Application).Source
    if ((rustc -vV) -notcontains 'host: x86_64-pc-windows-gnu') { throw 'Expected Rust x86_64-pc-windows-gnu' }
    $env:CARGO_NET_OFFLINE = 'true'
    $env:CARGO_PROFILE_RELEASE_STRIP = 'symbols'
    $env:CARGO_ENCODED_RUSTFLAGS = "--remap-path-prefix=$HOME=/builder"+[char]31+"--remap-path-prefix=$($HOME.Replace('\','/'))=/builder"
    cargo build --locked --offline --release --target-dir target/public -p voltspace-app
    if ($LASTEXITCODE) { throw 'Application build failed' }
    & $MdBook build book
    if ($LASTEXITCODE) { throw 'Manual build failed' }
    python packaging/package.py windows target/public/release/voltspace-app.exe --nsis $Nsis
    if ($LASTEXITCODE) { throw 'Packaging failed' }
    Get-ChildItem dist -Filter '*-windows-x64-setup.exe' | Select-Object Name, Length
} finally {
    Pop-Location
}
