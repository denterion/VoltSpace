@echo off
setlocal
cd /d "%~dp0"
set "PATH=%USERPROFILE%\.cargo\bin;%USERPROFILE%\.cargo\voltspace-tools\mingw64\bin;%PATH%"
if not defined CARGO_BUILD_JOBS set CARGO_BUILD_JOBS=5
cargo run --locked -p voltspace-app
if errorlevel 1 (
  echo VoltSpace could not start. See README.md for build requirements.
  pause
  exit /b 1
)
