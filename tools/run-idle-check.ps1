param([ValidateRange(1, 60)][int]$SettleSeconds = 5)

$ErrorActionPreference = 'Stop'
$identity = [Security.Principal.WindowsIdentity]::GetCurrent()
$principal = [Security.Principal.WindowsPrincipal]::new($identity)
if ($principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) {
    throw 'Run this check from a normal non-admin PowerShell.'
}
$repo = Split-Path $PSScriptRoot -Parent
Push-Location $repo
try {
    if (Get-Process -Name Awl-Rust-Dev -ErrorAction SilentlyContinue) {
        throw 'Close the existing Awl-Rust-Dev instance before checking idle.'
    }
    cargo build --offline -p awl
    if ($LASTEXITCODE -ne 0) { throw "Build failed ($LASTEXITCODE)." }

    $exe = Join-Path $repo 'target/debug/Awl-Rust-Dev.exe'
    $log = Join-Path $repo "target/owner-idle-$([guid]::NewGuid()).log"
    $process = Start-Process -FilePath $exe -ArgumentList "--log `"$log`"" -PassThru
    function Snapshot {
        if ($process.HasExited) {
            $failure = if (Test-Path -LiteralPath $log) {
                Select-String -LiteralPath $log -Pattern '^FAILED ' | Select-Object -Last 1
            }
            throw "Dev shell exited ($($process.ExitCode)). $($failure.Line) Log $log"
        }
        $line = Select-String -LiteralPath $log -Pattern '^(startup |generation=).*presents=(\d+) commits=(\d+)' |
            Select-Object -Last 1
        if (!$line) { throw "No counters yet. Log $log" }
        [long[]]@($line.Matches[0].Groups[2].Value, $line.Matches[0].Groups[3].Value)
    }

    try {
        Start-Sleep -Seconds $SettleSeconds
        Write-Host 'Leave the desktop untouched for 10 seconds.'
        $before = Snapshot
        Write-Host "IDLE_BEGIN $([DateTime]::UtcNow.ToString('o')) presents=$($before[0]) commits=$($before[1])"
        Start-Sleep -Seconds 10
        $after = Snapshot
        Write-Host "IDLE_END $([DateTime]::UtcNow.ToString('o')) presents=$($after[0]) commits=$($after[1])"
        $presents = $after[0] - $before[0]
        $commits = $after[1] - $before[1]
        Write-Host "IDLE_DELTA presents=$presents commits=$commits"
        Write-Host "Log $log"
        if ($presents -ne 0 -or $commits -ne 0) { throw 'Idle counters changed.' }
    } finally {
        if (!$process.HasExited) {
            $quit = Start-Process -FilePath $exe -WindowStyle Hidden -ArgumentList "--quit-pid $($process.Id)" -PassThru -Wait
            if ($quit.ExitCode -ne 0 -or !$process.WaitForExit(5000)) {
                throw "Graceful shutdown failed for dev PID $($process.Id)."
            }
        }
    }
    $exit = Select-String -LiteralPath $log -Pattern '^exit presents=(\d+) commits=(\d+)' |
        Select-Object -Last 1
    if ($process.ExitCode -ne 0 -or !$exit -or
        [long]$exit.Matches[0].Groups[1].Value -ne $after[0] -or
        [long]$exit.Matches[0].Groups[2].Value -ne $after[1]) {
        throw "Graceful exit counters do not confirm the final snapshot. Log $log"
    }
} finally {
    Pop-Location
}
