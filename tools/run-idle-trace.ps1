param(
    [Parameter(Mandatory=$true)][string]$RunDirectory,
    [string]$ExecutablePath='target/release/Awl-Rust-Dev.exe',
    [string]$ConfigPath='config/awl.toml'
)
$ErrorActionPreference='Stop'
$principal=[Security.Principal.WindowsPrincipal]::new([Security.Principal.WindowsIdentity]::GetCurrent())
if(!$principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)){throw 'Run this script from elevated PowerShell.'}
$root=Split-Path -Parent $PSScriptRoot
$exe=if([IO.Path]::IsPathRooted($ExecutablePath)){$ExecutablePath}else{Join-Path $root $ExecutablePath}
$configFile=if([IO.Path]::IsPathRooted($ConfigPath)){$ConfigPath}else{Join-Path $root $ConfigPath}
if(!(Test-Path -LiteralPath $exe)){throw 'The selected release executable is absent.'}
if(!(Test-Path -LiteralPath $configFile)){throw 'The selected config file is absent.'}
if(Get-Process -Name Awl-Rust-Dev -ErrorAction SilentlyContinue){throw 'Close the existing Rust dev shell first.'}
$baseConfig=Get-Content -LiteralPath $configFile -Raw
if($baseConfig -notmatch '(?m)^\s*home_dock\s*=\s*true\s*$'){throw 'Both runs require a Home dock config; the enabled run needs a visible clock (logical height >=560 DIP).'}
$run=[IO.Path]::GetFullPath($RunDirectory)
if(Test-Path -LiteralPath $run){throw 'Choose a new evidence directory.'}
Write-Warning 'Save work and close personal apps. WPR captures process/path/activity metadata. Review ETLs before sharing. No power actions are tested.'
if((Read-Host 'Type READY for TWO physical-drag/300-second idle runs') -cne 'READY'){throw 'Trace not started.'}
New-Item -ItemType Directory -Path $run | Out-Null
function Note([string]$path,[string]$text){$line="$([DateTime]::UtcNow.ToString('o')) $text";Write-Host $line;Add-Content -LiteralPath $path -Value $line}
function Snapshot($ownedProcess,[string]$log){
    $ownedProcess.Refresh();if($ownedProcess.HasExited){throw 'Owned Rust process exited unexpectedly.'}
    $row=Select-String -LiteralPath $log -Pattern '^(startup |generation=|clock_update ).*\bpresents=(\d+) commits=(\d+)' | Select-Object -Last 1
    if(!$row){throw 'No renderer counters in the log.'}
    [long[]]@($row.Matches[0].Groups[2].Value,$row.Matches[0].Groups[3].Value)
}
function Read-ClockRows([string]$log){
    $pattern='^clock_update cause=(\S+) exclusive=(true|false) epoch_minute=(\d+) presents_delta=(\d+) commits_delta=(\d+) presents=(\d+) commits=(\d+)'
    foreach($line in Get-Content -LiteralPath $log){if($line -match $pattern){
        [pscustomobject]@{Cause=$Matches[1];Exclusive=($Matches[2] -eq 'true');Minute=[long]$Matches[3];P=[long]$Matches[4];C=[long]$Matches[5]}
    }}
}
function Epoch-Minute { [long][Math]::Floor([DateTimeOffset]::UtcNow.ToUnixTimeSeconds()/60.0) }
function Test-ClockBudget($Rows,[long]$PresentDelta,[long]$CommitDelta,[long]$StartMinute,[long]$EndMinute,[long]$CostP,[long]$CostC){
    if($EndMinute -lt $StartMinute){throw 'Wall clock moved backwards during the interval.'}
    if($CostP -le 0 -or $CostC -le 0){throw 'Minute-update cost was not measured.'}
    $boundaries=$EndMinute-$StartMinute
    [long]$sumP=0;[long]$sumC=0;$seen=[Collections.Generic.HashSet[long]]::new()
    foreach($row in $Rows){
        if($row.Cause -ne 'minute' -or !$row.Exclusive){throw 'Mixed or non-minute update occurred during idle.'}
        if($row.Minute -le $StartMinute -or $row.Minute -gt $EndMinute -or !$seen.Add([long]$row.Minute)){throw 'Duplicate or out-of-window minute update.'}
        if($row.P -ne $CostP -or $row.C -ne $CostC){throw 'Minute-update cost differs from pre-interval calibration.'}
        $sumP+=$row.P;$sumC+=$row.C
    }
    if($PresentDelta -lt 0 -or $CommitDelta -lt 0 -or $PresentDelta -gt $boundaries*$CostP -or $CommitDelta -gt $boundaries*$CostC){throw 'Clock-aware counter budget exceeded.'}
    if($PresentDelta -ne $sumP -or $CommitDelta -ne $sumC){throw 'Renderer output not accounted for by exclusive minute updates.'}
    [pscustomobject]@{Boundaries=$boundaries;AllowedP=($boundaries*$CostP);AllowedC=($boundaries*$CostC);P=$sumP;C=$sumC}
}
function Invoke-IdleRun([string]$name,[bool]$clockEnabled){
    $dir=Join-Path $run $name;New-Item -ItemType Directory -Path $dir | Out-Null
    $interval=Join-Path $dir 'interval.txt';$log=Join-Path $dir 'awl.log';$cfg=Join-Path $dir 'config.toml'
    $setting='clock_enabled = '+$clockEnabled.ToString().ToLowerInvariant()
    $text=if($baseConfig -match '(?m)^\s*clock_enabled\s*=') {[regex]::Replace($baseConfig,'(?m)^\s*clock_enabled\s*=[^\r\n]*',$setting)} else {$setting+"`n"+$baseConfig}
    [IO.File]::WriteAllText($cfg,$text,[Text.UTF8Encoding]::new($false))
    $ownedProcess=$null;$started=$false;$after=$null;$before=$null;$afterCount=0;$beforeCount=0;$costP=0L;$costC=0L;$failure=$null
    try{
        if(Get-Process -Name Awl-Rust-Dev -ErrorAction SilentlyContinue){throw 'A Rust dev shell is still running.'}
        $status=(& wpr -status 2>&1 | Out-String);$statusExit=$LASTEXITCODE
        if($statusExit -ne 0 -or $status -notmatch '(?i)WPR is not recording|There are no trace profiles (currently )?running'){throw 'Refusing to disturb an existing or unknown WPR session.'}
        $status | Set-Content -LiteralPath (Join-Path $dir 'wpr-status-before.txt')
        & wpr -start CPU -start GPU -start DesktopComposition -filemode | Out-Host
        if($LASTEXITCODE -ne 0){throw 'WPR start failed.'};$started=$true
        $ownedProcess=Start-Process -FilePath $exe -WindowStyle Hidden -WorkingDirectory $root -ArgumentList "--config `"$cfg`" --log `"$log`"" -PassThru
        Start-Sleep -Seconds 3;$null=Snapshot $ownedProcess $log
        & wpr -marker "AWL_$($name)_DRAG_BEGIN" | Out-Host
        Note $interval "DRAG_BEGIN mode=$name pid=$($ownedProcess.Id) seconds=30"
        Write-Host 'Use only dedicated fixture sections: detach, far release, re-drag, near-home release and Escape. Then release the mouse.'
        Start-Sleep -Seconds 30
        & wpr -marker "AWL_$($name)_DRAG_END" | Out-Host
        Write-Host 'Leave all input untouched; settling for 20 seconds.';Start-Sleep -Seconds 20
        if($clockEnabled){
            Write-Host 'Calibrating one exclusive real minute update. Keep input and windows still.'
            $initialCount=@(Read-ClockRows $log).Count;$deadline=[DateTime]::UtcNow.AddSeconds(90);$calibration=$null
            while([DateTime]::UtcNow -lt $deadline -and $null -eq $calibration){
                $rows=@(Read-ClockRows $log)
                foreach($row in @($rows | Select-Object -Skip $initialCount)){if($row.Cause -eq 'minute' -and $row.Exclusive -and $row.P -gt 0 -and $row.C -gt 0){$calibration=$row;break}}
                if($null -eq $calibration){Start-Sleep -Seconds 1}
            }
            if($null -eq $calibration){throw 'No exclusive minute update measured; verify visible clock and quiet input.'}
            $costP=$calibration.P;$costC=$calibration.C
            Note $interval "MINUTE_CALIBRATION presents_per_update=$costP commits_per_update=$costC"
        }
        $before=Snapshot $ownedProcess $log;$beforeCount=@(Read-ClockRows $log).Count;$beforeLineCount=@(Get-Content -LiteralPath $log).Count;$startMinute=Epoch-Minute
        & wpr -marker "AWL_$($name)_IDLE_BEGIN" | Out-Host
        Note $interval "IDLE_BEGIN seconds=300 presents=$($before[0]) commits=$($before[1]) epoch_minute=$startMinute"
        # No log/cursor/system queries during the marked 300-second interval.
        Start-Sleep -Seconds 300
        $after=Snapshot $ownedProcess $log;$endMinute=Epoch-Minute;$allRows=@(Read-ClockRows $log);$afterCount=$allRows.Count
        & wpr -marker "AWL_$($name)_IDLE_END" | Out-Host
        $p=$after[0]-$before[0];$c=$after[1]-$before[1]
        Note $interval "IDLE_END presents=$($after[0]) commits=$($after[1]) delta_presents=$p delta_commits=$c epoch_minute=$endMinute"
        $intervalRows=@($allRows | Select-Object -Skip $beforeCount)
        if(!$clockEnabled){
            if($p -ne 0 -or $c -ne 0){throw 'STRICT zero-delta gate failed.'}
        }else{
            $budget=Test-ClockBudget $intervalRows $p $c $startMinute $endMinute $costP $costC
            Note $interval "CLOCK_BUDGET boundaries=$($budget.Boundaries) allowed_presents=$($budget.AllowedP) allowed_commits=$($budget.AllowedC) accounted_presents=$($budget.P) accounted_commits=$($budget.C)"
        }
    }catch{$failure=$_.Exception.Message}
    finally{
        if($started){
            & wpr -stop (Join-Path $dir 'idle.etl') "Awl $name 300-second idle" | Out-Host
            if($LASTEXITCODE -ne 0){$failure="WPR stop failed. $failure"}
            & wpr -status 2>&1 | Set-Content -LiteralPath (Join-Path $dir 'wpr-status-after.txt')
        }
        if($null -ne $ownedProcess){
            $ownedProcess.Refresh()
            if(!$ownedProcess.HasExited){
                $quit=Start-Process -FilePath $exe -WindowStyle Hidden -ArgumentList "--quit-pid $($ownedProcess.Id)" -Wait -PassThru
                if($quit.ExitCode -ne 0 -or !$ownedProcess.WaitForExit(5000)){$failure="Owned Rust process did not exit gracefully; close that PID manually. $failure"}
            }
        }
    }
    # Exit counters prove snapshots were not stale. Strict run retains exact
    # after==exit. Enabled run may account only exclusive minute updates during cleanup.
    if(!$failure -and $null -ne $after -and $null -ne $ownedProcess){
        try{
            $newLines=@(Get-Content -LiteralPath $log | Select-Object -Skip $beforeLineCount)
            if($newLines -match '^device_(loss|recovery)'){throw 'Renderer recovery invalidates the idle interval/counter receipt.'}
            $exitRow=Select-String -LiteralPath $log -Pattern '^exit presents=(\d+) commits=(\d+)' | Select-Object -Last 1
            if(!$exitRow -or !$ownedProcess.HasExited -or $ownedProcess.ExitCode -ne 0){throw 'No successful owned exit counter receipt.'}
            $exitP=[long]$exitRow.Matches[0].Groups[1].Value;$exitC=[long]$exitRow.Matches[0].Groups[2].Value
            if(!$clockEnabled){if($exitP -ne $after[0] -or $exitC -ne $after[1]){throw 'Strict exit counters do not confirm the final snapshot.'}}
            else{
                $cleanup=@(Read-ClockRows $log | Select-Object -Skip $afterCount)
                $null=Test-ClockBudget $cleanup ($exitP-$after[0]) ($exitC-$after[1]) $endMinute (Epoch-Minute) $costP $costC
            }
        }catch{$failure=$_.Exception.Message}
    }
    $verdict=if($failure){'FAIL'}else{'PASS'}
    Note $interval "VERDICT mode=$name verdict=$verdict reason=$failure"
    [pscustomobject]@{Mode=$name;Verdict=$verdict;Reason=$failure;PresentsPerMinute=$costP;CommitsPerMinute=$costC}
}
try{$strict=Invoke-IdleRun 'strict-clock-off' $false}catch{$strict=[pscustomobject]@{Mode='strict-clock-off';Verdict='FAIL';Reason=$_.Exception.Message;PresentsPerMinute=0;CommitsPerMinute=0}}
try{$enabled=Invoke-IdleRun 'minute-clock-on' $true}catch{$enabled=[pscustomobject]@{Mode='minute-clock-on';Verdict='FAIL';Reason=$_.Exception.Message;PresentsPerMinute=0;CommitsPerMinute=0}}
Write-Host "STRICT CLOCK-OFF: $($strict.Verdict) $($strict.Reason)"
Write-Host "CLOCK-ON: $($enabled.Verdict) P/min=$($enabled.PresentsPerMinute) C/min=$($enabled.CommitsPerMinute) $($enabled.Reason)"
@($strict,$enabled) | ConvertTo-Json | Set-Content -LiteralPath (Join-Path $run 'verdicts.json')
if($strict.Verdict -ne 'PASS' -or $enabled.Verdict -ne 'PASS'){throw 'One or both idle gates failed. Both verdicts and evidence were retained.'}
