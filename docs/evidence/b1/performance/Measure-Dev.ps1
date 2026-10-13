# External resource sampling only. No desktop input or product-side polling.
param([Parameter(Mandatory=$true)][int]$DevProcessId,
      [ValidateRange(1,60)][int]$Seconds=60,
      [Parameter(Mandatory=$true)][string]$OutputPath)
$ErrorActionPreference='Stop'
$expectedExecutable=[IO.Path]::GetFullPath((Join-Path $PSScriptRoot '../../../../target/release/Awl-Rust-Dev.exe'))
$p=Get-Process -Id $DevProcessId
if($p.ProcessName -ne 'Awl-Rust-Dev' -or $p.Path -ne $expectedExecutable){throw 'PID is not the workspace native development executable'}
$identity=[pscustomobject]@{Pid=$DevProcessId;Path=$p.Path;StartTime=$p.StartTime.ToUniversalTime().ToString('o');Sha256=(Get-FileHash -LiteralPath $p.Path -Algorithm SHA256).Hash;LogicalProcessors=[Environment]::ProcessorCount;Sampling='external PowerShell once per second; no product timer';BeginUtc=[DateTime]::UtcNow.ToString('o')}
$identity | ConvertTo-Json | Set-Content -LiteralPath ($OutputPath+'.identity.json')
$rows=[Collections.Generic.List[object]]::new()
$watch=[Diagnostics.Stopwatch]::StartNew()
for($i=0;$i -le $Seconds;$i++){
  $p=Get-Process -Id $DevProcessId
  if($p.ProcessName -ne 'Awl-Rust-Dev' -or $p.Path -ne $expectedExecutable -or $p.StartTime.ToUniversalTime().ToString('o') -ne $identity.StartTime){throw 'PID identity changed'}
  $rows.Add([pscustomobject]@{Utc=[DateTime]::UtcNow.ToString('o');ElapsedSeconds=$watch.Elapsed.TotalSeconds;CpuSeconds=$p.TotalProcessorTime.TotalSeconds;PrivateBytes=$p.PrivateMemorySize64;WorkingSetBytes=$p.WorkingSet64;Handles=$p.HandleCount;Threads=$p.Threads.Count})
  if($i -lt $Seconds){Start-Sleep -Seconds 1}
}
$rows | Export-Csv -LiteralPath $OutputPath -NoTypeInformation
$first=$rows[0];$last=$rows[$rows.Count-1]
$elapsed=$last.ElapsedSeconds-$first.ElapsedSeconds
$cpu=$last.CpuSeconds-$first.CpuSeconds
$summary=[pscustomobject]@{Pid=$DevProcessId;ElapsedSeconds=$elapsed;CpuSecondsDelta=$cpu;CpuPercentSingleCore=100*$cpu/$elapsed;CpuPercentNormalized=100*$cpu/$elapsed/$identity.LogicalProcessors;PeakPrivateMiB=($rows | Measure-Object PrivateBytes -Maximum).Maximum/1MB;PeakWorkingSetMiB=($rows | Measure-Object WorkingSetBytes -Maximum).Maximum/1MB;FirstHandles=$first.Handles;LastHandles=$last.Handles;FirstThreads=$first.Threads;LastThreads=$last.Threads;Samples=$rows.Count;Scope='Exact native PID only. No ETW present/GPU/wake inference; no child hosts observed by this sampler.'}
$summary | ConvertTo-Json | Set-Content -LiteralPath ($OutputPath+'.summary.json')
$summary
