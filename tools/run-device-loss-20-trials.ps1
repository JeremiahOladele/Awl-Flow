param(
    [string]$LogPath = "docs/evidence/b3-gpu-round2/device-loss-20-trials.log"
)

# Automated test for Gate 3: 20 consecutive injected device loss trials during active motion
$ErrorActionPreference = "Stop"

Add-Type @"
using System;
using System.Runtime.InteropServices;
public class Win32Helper {
    [DllImport("user32.dll")]
    public static extern bool SetWindowPos(IntPtr hWnd, IntPtr hWndInsertAfter, int X, int Y, int cx, int cy, uint uFlags);
}
"@

Write-Host "Ensuring clean state..."
& .\target\release\Awl-Rust-Dev.exe --quit 2>$null
& .\target\release\examples\b2_window_fixture.exe --quit 2>$null
Start-Sleep -Milliseconds 500

if (Test-Path $logPath) { Remove-Item $logPath }

Write-Host "Starting dedicated test fixture..."
$fixtureProc = Start-Process -FilePath ".\target\release\examples\b2_window_fixture.exe" -ArgumentList "target/b2-fixture-20trials.log" -PassThru
Start-Sleep -Milliseconds 800

$fixtureHwnd = (Get-Process b2_window_fixture).MainWindowHandle
Write-Host "Fixture HWND: $fixtureHwnd"
if ($fixtureHwnd -eq [IntPtr]::Zero) {
    throw "Failed to get fixture window handle!"
}

Write-Host "Starting Awl-Rust-Dev with AWL_TEST_DEVICE_LOSS_TRIALS=20..."
$env:AWL_TEST_DEVICE_LOSS_TRIALS = "20"
$env:AWL_D3D_DEBUG = "1"

$awlProc = Start-Process -FilePath ".\target\release\Awl-Rust-Dev.exe" -ArgumentList "--config config/b3-sections.toml --log $logPath" -PassThru
Start-Sleep -Milliseconds 1000

Write-Host "Exercising active motion across border (40 steps, 450ms interval)..."
for ($step = 0; $step -lt 40; $step++) {
    $x = 50 + ($step * 10)
    $y = 10
    [Win32Helper]::SetWindowPos($fixtureHwnd, [IntPtr]::Zero, $x, $y, 800, 500, 0x0014) | Out-Null
    Start-Sleep -Milliseconds 450
}

Write-Host "Motion complete. Stopping Awl-Rust-Dev..."
& .\target\release\Awl-Rust-Dev.exe --quit
Start-Sleep -Milliseconds 500

Write-Host "Stopping fixture..."
& .\target\release\examples\b2_window_fixture.exe --quit
Start-Sleep -Milliseconds 500

if (!$awlProc.HasExited) { Stop-Process -Id $awlProc.Id -Force 2>$null }
if (!$fixtureProc.HasExited) { Stop-Process -Id $fixtureProc.Id -Force 2>$null }

Write-Host "Analyzing log results..."
if (Test-Path $logPath) {
    $lossLines = Get-Content $logPath | Select-String "device_loss "
    $recoveryLines = Get-Content $logPath | Select-String "device_recovery "
    $cpuFallbackLines = Get-Content $logPath | Select-String "device_loss_cpu_fallback"
    Write-Host "Total device_loss events logged: $($lossLines.Count)"
    Write-Host "Total device_recovery events logged: $($recoveryLines.Count)"
    Write-Host "Total cpu_fallback events logged: $($cpuFallbackLines.Count)"
    $recoveryLines | ForEach-Object { Write-Host "   $($_.Line)" }
} else {
    Write-Error "Log file $logPath was not created!"
}
