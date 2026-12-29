@echo off
setlocal
cd /d "%~dp0"
pwsh.exe -NoProfile -File packaging\build-windows.ps1 %*
if errorlevel 1 (
  echo Build failed. See packaging\README.md for prerequisites.
  pause
  exit /b 1
)
echo Windows packages are in dist.
pause
