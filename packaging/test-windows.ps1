# Run on a test account without this version installed.
param([Parameter(Mandatory)][string]$Installer)
$ErrorActionPreference = 'Stop'
$setup = Get-Item -LiteralPath $Installer
if ($setup.Name -notmatch '^VoltSpace-([0-9.]+(?:-alpha\.\d+)?)-windows-x64-setup\.exe$') { throw 'Unexpected installer name' }
$version = $Matches[1]
$entry = "HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\VoltSpace-$version"
$shortcut = "VoltSpace $version.lnk"
$links = @((Join-Path ([Environment]::GetFolderPath('Programs')) $shortcut),
           (Join-Path ([Environment]::GetFolderPath('DesktopDirectory')) $shortcut))
foreach ($file in @($entry) + $links) {
    if (Test-Path -LiteralPath $file) { throw "Existing installation or shortcut found at $file" }
}
$root = Join-Path (Split-Path $PSScriptRoot -Parent) ("target\tmp\setup-" + [guid]::NewGuid())
$folder = Join-Path $root "VoltSpace Тест"
New-Item -ItemType Directory -Path $folder | Out-Null
$project = Join-Path $folder 'Student.voltspace'
$source = Join-Path $PSScriptRoot '..\assets\examples\alpha\dc.voltspace'
Copy-Item -LiteralPath $source -Destination $project
function Invoke-TestInstall {
    (Start-Process -FilePath $setup.FullName -ArgumentList "/S /D=$folder" -PassThru -Wait -WindowStyle Hidden).ExitCode
}
if ((Invoke-TestInstall) -eq 0 -or (Test-Path $entry)) { throw 'Installer accepted a non-empty directory' }
$folder = Join-Path $root "VoltSpace Чистая установка"
New-Item -ItemType Directory -Path $folder | Out-Null
if ((Invoke-TestInstall) -ne 0) { throw 'Install failed' }
try {
    $project = Join-Path $folder 'Student.voltspace'
    $bytes = (Get-ChildItem -LiteralPath $folder -File -Recurse | Measure-Object Length -Sum).Sum
    Write-Output "Installed bytes $bytes"
    if ($bytes -gt 1500000000) { throw '1.5 GB budget exceeded' }
    foreach ($path in @($entry,"$folder\manual\index.html","$folder\VoltSpace.exe","$folder\Uninstall.exe") + $links) {
        if (!(Test-Path -LiteralPath $path)) { throw "Missing $path" }
    }
    $shell = New-Object -ComObject WScript.Shell
    foreach ($link in $links) {
        $item = $shell.CreateShortcut($link)
        if ($item.WorkingDirectory -ne $folder -or $item.TargetPath -ne "$folder\VoltSpace.exe") { throw 'Wrong shortcut destination' }
    }
    if ((Get-ChildItem "$folder\assets\examples\alpha\*.voltspace").Count -ne 8) { throw 'Missing examples' }
    Copy-Item -LiteralPath $source -Destination $project
    $app = Start-Process -FilePath "$folder\VoltSpace.exe" -WorkingDirectory $folder -WindowStyle Hidden -PassThru
    try {
        $limit = (Get-Date).AddSeconds(90)
        do {
            Start-Sleep -Milliseconds 500
            $app.Refresh()
        } until ($app.HasExited -or $app.MainWindowTitle -eq "VoltSpace" -or (Get-Date) -gt $limit)
        Start-Sleep -Seconds 4
        $app.Refresh()
        if ($app.HasExited -or !$app.Responding -or $app.MainWindowTitle -ne 'VoltSpace') { throw 'Application startup failed' }
        if (!$app.CloseMainWindow() -or !$app.WaitForExit(15000) -or $app.ExitCode) { throw 'Application exit failed' }
    } finally {
        if (!$app.HasExited) { $app.Kill() }
    }
} finally {
    $result = Start-Process -FilePath "$folder\Uninstall.exe" -ArgumentList '/S' -Wait -PassThru -WindowStyle Hidden
    if ($result.ExitCode) { throw 'Uninstall failed' }
}
foreach ($path in @($entry,"$folder\VoltSpace.exe") + $links) {
    if (Test-Path -LiteralPath $path) { throw "Uninstall left $path" }
}
if ((Get-FileHash $project).Hash -ne (Get-FileHash $source).Hash) { throw 'Project was modified' }
Write-Output 'Offline setup, shortcuts, start, exit and project retention passed.'
