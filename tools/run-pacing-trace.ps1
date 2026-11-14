param(
    [Parameter(Mandatory = $true)][string]$PresentMon,
    [Parameter(Mandatory = $true)][string]$RunDirectory
)

$ErrorActionPreference = 'Stop'
if (-not ([Security.Principal.WindowsPrincipal] [Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) {
    throw 'Run this script from an elevated PowerShell window.'
}
if (!(Test-Path -LiteralPath $PresentMon)) { throw "PresentMon not found: $PresentMon" }

$root = Split-Path -Parent $PSScriptRoot
$awl = Join-Path $root 'target\release\Awl-Rust-Dev.exe'
$fixture = Join-Path $root 'target\release\examples\b2_window_fixture.exe'
if (!(Test-Path $awl) -or !(Test-Path $fixture)) { throw 'Build the release fixture and Awl-Rust-Dev first.' }
New-Item -ItemType Directory -Force -Path $RunDirectory | Out-Null

wpr -status | Set-Content (Join-Path $RunDirectory 'wpr-status-before.txt')
wpr -start CPU -start GPU -start DesktopComposition -filemode
try {
    wpr -marker AWL_R3_PACING_BEGIN
    $fixtureProcess = Start-Process -FilePath $fixture -ArgumentList (Join-Path $RunDirectory 'fixture.log') -PassThru
    Start-Sleep -Milliseconds 700
    $awlLog = Join-Path $RunDirectory 'awl.log'
    $awlProcess = Start-Process -FilePath $awl -ArgumentList "--config config/b3-sections.toml --log $awlLog" -PassThru
    Start-Sleep -Milliseconds 1200
    & $PresentMon --help | Set-Content (Join-Path $RunDirectory 'presentmon-help.txt')
    $presentMonProcess = Start-Process -FilePath $PresentMon -ArgumentList "--process_id $($awlProcess.Id) --output_file `"$(Join-Path $RunDirectory 'presentmon.csv')`" --qpc_time_ms --timed 120 --terminate_after_timed" -PassThru
    wpr -marker AWL_R3_FAST_DRAG_BEGIN
    Write-Host 'For the next 30 seconds, drag only the dedicated fixture rapidly across the top border.'
    Start-Sleep -Seconds 30
    wpr -marker AWL_R3_FAST_DRAG_END
    Write-Host 'Leave the fixture still for 15 seconds.'
    Start-Sleep -Seconds 15
    wpr -marker AWL_R3_IDLE_BEGIN
    Start-Sleep -Seconds 15
    wpr -marker AWL_R3_IDLE_END
    if (!$presentMonProcess.HasExited) { $presentMonProcess.WaitForExit() }
    & $awl --quit
    & $fixture --quit
    wpr -marker AWL_R3_PACING_END
} finally {
    wpr -stop (Join-Path $RunDirectory 'pacing.etl') 'Awl Round 3 pacing diagnosis'
    wpr -status | Set-Content (Join-Path $RunDirectory 'wpr-status-after.txt')
}
