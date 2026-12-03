# Automated runner for B3_GPU_ACCEPTANCE live gates:
# 1. At least 100 live updates on repeated fixture maximize/restore push-back
# 2. At least 100 live updates of a scripted title drag across the border
# 3. Frame pacing, 90% depth transition time <=175ms
# 4. Settled idle: 0 additional presents/commits
# 5. Process memory (working set, private bytes) and texture bytes

param(
    [string]$LogDirectory = "docs/evidence/b3-gpu-round2",
    [int]$MaxRestoreCycles = 12,
    [int]$DragSteps = 200,
    # Round 3's owner-authorized untraced comparison reports distributions but
    # does not reinterpret the frozen traced pacing gate.
    [switch]$SkipPacingGate
)

$ErrorActionPreference = "Stop"

Add-Type @"
using System;
using System.Runtime.InteropServices;
public class NativeMethods {
    [DllImport("user32.dll")]
    public static extern bool ShowWindow(IntPtr hWnd, int nCmdShow);
    [DllImport("user32.dll")]
    public static extern bool SetWindowPos(IntPtr hWnd, IntPtr hWndInsertAfter, int X, int Y, int cx, int cy, uint uFlags);
}
"@

function Parse-NearestRank($list, $pct) {
    if ($list.Count -eq 0) { return 0 }
    $sorted = $list | Sort-Object
    $idx = [Math]::Ceiling($list.Count * ($pct / 100.0)) - 1
    if ($idx -lt 0) { $idx = 0 }
    if ($idx -ge $list.Count) { $idx = $list.Count - 1 }
    return $sorted[$idx]
}

Write-Host "=== B3-GPU Live Acceptance Test Suite ==="

# Clean state
& .\target\release\Awl-Rust-Dev.exe --quit 2>$null
& .\target\release\examples\b2_window_fixture.exe --quit 2>$null
Start-Sleep -Milliseconds 600

$logDir = $LogDirectory
if (!(Test-Path $logDir)) { New-Item -ItemType Directory -Path $logDir -Force | Out-Null }

# ============================================================================
# Scenario 1: Repeated Fixture Maximize/Restore (>=100 live updates)
# ============================================================================
Write-Host "`n--- Scenario 1: Repeated Maximize/Restore Push-back ---"
$logMaxRestore = "$logDir/live-maximize-restore.log"
if (Test-Path $logMaxRestore) { Remove-Item $logMaxRestore }

Write-Host "Starting dedicated test fixture..."
$fixtureProc = Start-Process -FilePath ".\target\release\examples\b2_window_fixture.exe" -ArgumentList "target/b2-fixture-max.log" -PassThru
Start-Sleep -Milliseconds 800
$fixtureHwnd = (Get-Process b2_window_fixture).MainWindowHandle

Write-Host "Starting Awl-Rust-Dev (GPU mode)..."
$awlProc = Start-Process -FilePath ".\target\release\Awl-Rust-Dev.exe" -ArgumentList "--config config/b3-sections.toml --log $logMaxRestore" -PassThru
Start-Sleep -Milliseconds 1200

# Perform configurable maximize/restore cycles. The Round 3 untraced
# comparison asks for enough cycles to retain at least 200 observed updates.
Write-Host "Running $MaxRestoreCycles maximize/restore cycles..."
for ($cycle = 0; $cycle -lt $MaxRestoreCycles; $cycle++) {
    [NativeMethods]::ShowWindow($fixtureHwnd, 3) | Out-Null # SW_MAXIMIZE
    Start-Sleep -Milliseconds 400
    [NativeMethods]::ShowWindow($fixtureHwnd, 9) | Out-Null # SW_RESTORE
    Start-Sleep -Milliseconds 400
}

Write-Host "Cycles complete. Settling to idle (marked observation)..."
Start-Sleep -Milliseconds 1000

# Snapshot memory while running and settled
$procInfo = Get-Process -Id $awlProc.Id
$workingSetMb = [Math]::Round($procInfo.WorkingSet64 / 1MB, 2)
$privateBytesMb = [Math]::Round($procInfo.PrivateMemorySize64 / 1MB, 2)
Write-Host "Settled Process Memory: WorkingSet=${workingSetMb} MB, PrivateBytes=${privateBytesMb} MB"

Write-Host "Stopping Awl-Rust-Dev..."
& .\target\release\Awl-Rust-Dev.exe --quit
Start-Sleep -Milliseconds 600
& .\target\release\examples\b2_window_fixture.exe --quit
Start-Sleep -Milliseconds 500

if (!$awlProc.HasExited) { Stop-Process -Id $awlProc.Id -Force 2>$null }
if (!$fixtureProc.HasExited) { Stop-Process -Id $fixtureProc.Id -Force 2>$null }

# ============================================================================
# Scenario 2: Scripted Title Drag Across Border (>=100 live updates)
# ============================================================================
Write-Host "`n--- Scenario 2: Scripted Title Drag Across Border ---"
$logDrag = "$logDir/live-scripted-drag.log"
if (Test-Path $logDrag) { Remove-Item $logDrag }

Write-Host "Starting dedicated test fixture..."
$fixtureProc = Start-Process -FilePath ".\target\release\examples\b2_window_fixture.exe" -ArgumentList "target/b2-fixture-drag.log" -PassThru
Start-Sleep -Milliseconds 800
$fixtureHwnd = (Get-Process b2_window_fixture).MainWindowHandle

Write-Host "Starting Awl-Rust-Dev (GPU mode)..."
$awlProc = Start-Process -FilePath ".\target\release\Awl-Rust-Dev.exe" -ArgumentList "--config config/b3-sections.toml --log $logDrag" -PassThru
Start-Sleep -Milliseconds 1200

# Perform configurable smooth drag steps across top border.
Write-Host "Exercising $DragSteps smooth drag steps across top border..."
for ($step = 0; $step -lt $DragSteps; $step++) {
    $x = 120 + ($step * 3)
    $y = 12
    [NativeMethods]::SetWindowPos($fixtureHwnd, [IntPtr]::Zero, $x, $y, 800, 500, 0x0014) | Out-Null
    Start-Sleep -Milliseconds 25
}

Write-Host "Drag complete. Settling to idle..."
Start-Sleep -Milliseconds 1000

Write-Host "Stopping Awl-Rust-Dev..."
& .\target\release\Awl-Rust-Dev.exe --quit
Start-Sleep -Milliseconds 600
& .\target\release\examples\b2_window_fixture.exe --quit
Start-Sleep -Milliseconds 500

if (!$awlProc.HasExited) { Stop-Process -Id $awlProc.Id -Force 2>$null }
if (!$fixtureProc.HasExited) { Stop-Process -Id $fixtureProc.Id -Force 2>$null }

# ============================================================================
# Metrics Extraction & Analysis
# ============================================================================
Write-Host "`n=== Analyzing Scenario 1: Maximize/Restore ==="
$maxWorkLines = Get-Content $logMaxRestore | Select-String "work monitor=0 wall_cpu_work_ns=(\d+)"
$maxCpuMs = @()
foreach ($m in $maxWorkLines) {
    if ($m.Line -match "wall_cpu_work_ns=(\d+)") {
        $maxCpuMs += ([double]$matches[1] / 1e6)
    }
}
$maxCount = $maxCpuMs.Count
$maxMedian = Parse-NearestRank $maxCpuMs 50
$maxP99 = Parse-NearestRank $maxCpuMs 99
$maxMax = if ($maxCount -gt 0) { ($maxCpuMs | Measure-Object -Maximum).Maximum } else { 0 }

Write-Host "Maximize/Restore live updates: $maxCount (target >= 100)"
Write-Host "Render-thread CPU work: Median = $([Math]::Round($maxMedian, 3)) ms (gate <= 8 ms)"
Write-Host "Render-thread CPU work: p99    = $([Math]::Round($maxP99, 3)) ms (gate <= 16 ms)"
Write-Host "Render-thread CPU work: Max    = $([Math]::Round($maxMax, 3)) ms"

Write-Host "`n=== Analyzing Scenario 2: Scripted Drag ==="
$dragWorkLines = Get-Content $logDrag | Select-String "work monitor=0 wall_cpu_work_ns=(\d+)"
$dragCpuMs = @()
foreach ($m in $dragWorkLines) {
    if ($m.Line -match "wall_cpu_work_ns=(\d+)") {
        $dragCpuMs += ([double]$matches[1] / 1e6)
    }
}
$dragCount = $dragCpuMs.Count
$dragMedian = Parse-NearestRank $dragCpuMs 50
$dragP99 = Parse-NearestRank $dragCpuMs 99
$dragMax = if ($dragCount -gt 0) { ($dragCpuMs | Measure-Object -Maximum).Maximum } else { 0 }

Write-Host "Scripted Drag live updates: $dragCount (target >= 100)"
Write-Host "Render-thread CPU work: Median = $([Math]::Round($dragMedian, 3)) ms (gate <= 8 ms)"
Write-Host "Render-thread CPU work: p99    = $([Math]::Round($dragP99, 3)) ms (gate <= 16 ms)"
Write-Host "Render-thread CPU work: Max    = $([Math]::Round($dragMax, 3)) ms"

# Check transition time to 90% target depth in Maximize/Restore
Write-Host "`n=== Transition Time to 90% Depth Analysis ==="
$depthLines = Get-Content $logMaxRestore | Select-String "section_motion monitor=0 dt_ms=([0-9\.]+) depths=\[([0-9\., e\-\+]+)\] active=(true|false)"
$transTimes = @()
$cumTime = 0.0
$trackingTrans = $false
foreach ($dl in $depthLines) {
    if ($dl.Line -match "dt_ms=([0-9\.]+) depths=\[([0-9\., e\-\+]+)\] active=(true|false)") {
        $dt = [double]$matches[1]
        $active = [bool]::Parse($matches[3])
        if ($active) {
            $cumTime += $dt
            if ($cumTime -gt 0 -and $cumTime -le 300) {
                # Check if first section depth reached >= 135 (90% of 150)
                $firstDepth = [double]($matches[2].Split(',')[0].Trim())
                if ($firstDepth -ge 135.0 -and !$trackingTrans) {
                    $transTimes += $cumTime
                    $trackingTrans = $true
                }
            }
        } else {
            $cumTime = 0.0
            $trackingTrans = $false
        }
    }
}
Write-Host "Measured 90% depth transition times (ms): $($transTimes -join ', ')"

# Settle and idle presents
Write-Host "`n=== Idle Verification ==="
$exitMax = Get-Content $logMaxRestore | Select-String "exit presents=(\d+) commits=(\d+)"
Write-Host "Scenario 1 $exitMax"
$exitDrag = Get-Content $logDrag | Select-String "exit presents=(\d+) commits=(\d+)"
Write-Host "Scenario 2 $exitDrag"

# The frozen pacing gate is computed from the retained per-chain statistics,
# never inferred from prose.  Keep both JSON receipts even when either fails.
$pacingTool = Join-Path $PSScriptRoot "analyze-b3-pacing.ps1"
$maxPacing = "$logDir/pacing-maximize-restore.json"
$dragPacing = "$logDir/pacing-scripted-drag.json"
if ($SkipPacingGate) {
    Write-Host "Pacing gate intentionally not evaluated: this is the owner-authorized untraced before/after distribution comparison."
} else {
    & $pacingTool -Log $logMaxRestore -Output $maxPacing
    $maxPacingExit = $LASTEXITCODE
    & $pacingTool -Log $logDrag -Output $dragPacing
    $dragPacingExit = $LASTEXITCODE
    Write-Host "Pacing receipts: $maxPacing (exit $maxPacingExit), $dragPacing (exit $dragPacingExit)"
    if ($maxPacingExit -ne 0 -or $dragPacingExit -ne 0) {
        throw "Frozen per-chain pacing gate failed; see pacing JSON receipts."
    }
}
