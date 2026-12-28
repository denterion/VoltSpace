param([ValidateSet(0,1,2)][int]$Quality=0)
$ErrorActionPreference='Stop'
$root=Join-Path $env:TEMP ("vs-profile-"+[guid]::NewGuid())
New-Item -ItemType Directory -Path $root | Out-Null
@{quality=$Quality} | ConvertTo-Json | Set-Content "$root/voltspace-ui.json" -Encoding utf8NoBOM
@{english=$true;view_3d=$true;hide_grid=$false} | ConvertTo-Json | Set-Content "$root/voltspace-settings.json" -Encoding utf8NoBOM
$exe=Resolve-Path "$PSScriptRoot/../target/debug/voltspace-app.exe"
$log="$root/frames.log"
Write-Output $root
$timer=[Diagnostics.Stopwatch]::StartNew()
$process=Start-Process -FilePath $exe -ArgumentList '--frame-profile' -WorkingDirectory $root -WindowStyle Hidden -RedirectStandardOutput $log -RedirectStandardError "$root/stderr.log" -PassThru
$previous=0
$last=0
$samples=while(!$process.HasExited){
    if($timer.Elapsed.TotalSeconds -gt 180){$process.Kill();throw "frame-profile timeout"}
    $process.Refresh()
    $time=$timer.Elapsed.TotalSeconds
    $cpu=$process.TotalProcessorTime.TotalSeconds
    $line=Get-Content $log | Where-Object {$_ -match '^(begin|frames) '} | Select-Object -Last 1
    $gpu=nvidia-smi --query-gpu=utilization.gpu,memory.used --format=csv,noheader,nounits | Select-Object -First 1
    if($line -match '^begin (\d+) '){
        [pscustomobject]@{count=$Matches[1];t=$time;cpu_pct=100*($cpu-$previous)/($time-$last)/[Environment]::ProcessorCount;rss_mib=$process.WorkingSet64/1MB;gpu_pct=[int]($gpu.Split(',')[0]);vram_mib=[int]($gpu.Split(',')[1])}
    }
    $previous=$cpu
    $last=$time
    Start-Sleep -Milliseconds 150
}
$process.WaitForExit()
Get-Content $log | Where-Object {$_ -match '^(startup_ms|begin|frames) '}
if($process.ExitCode -ne 0){Get-Content "$root/stderr.log" -Tail 10;throw "profile exited $($process.ExitCode)"}
$samples | Export-Csv "$root/usage.csv"
$samples | Group-Object count | ForEach-Object {
  $row=$_
  $values=foreach($key in 'cpu_pct','rss_mib','gpu_pct','vram_mib'){[Math]::Round(($row.Group|Measure-Object -Property $key -Average).Average,2)}
  "size $($row.Name) samples $($row.Count) cpu/rss/gpu/vram $values"
}
