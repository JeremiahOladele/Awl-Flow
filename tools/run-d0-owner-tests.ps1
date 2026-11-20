# Run from an interactive, non-elevated PowerShell.
$ErrorActionPreference = 'Stop'
$principal = [Security.Principal.WindowsPrincipal]::new([Security.Principal.WindowsIdentity]::GetCurrent())
if ($principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) {
    throw 'Open a normal, non-admin PowerShell.'
}
if ([Console]::IsInputRedirected) { throw 'An interactive console is required.' }

$root = Split-Path -Parent $PSScriptRoot
Push-Location $root
try {
    cargo build --offline -p awl-platform --examples
    if ($LASTEXITCODE -ne 0) { throw "Cargo build failed ($LASTEXITCODE)." }

    $target = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { 'target' }
    $bin = Join-Path $target 'debug/examples'
    $fixtureExe = (Resolve-Path (Join-Path $bin 'dock_d0_fixture.exe')).Path
    $overlayExe = (Resolve-Path (Join-Path $bin 'dock_d0_overlay.exe')).Path
    $results = Join-Path $root 'docs/evidence/dock-d0/owner-results.txt'
    Add-Content -LiteralPath $results -Value ("{0:o} physical click session" -f [DateTimeOffset]::Now)

    $cases = @(
        @{ Name = 'normal'; Mode = 'normal'; Setup = '' }
        @{ Name = 'minimized'; Mode = 'minimized'; Setup = '' }
        @{ Name = 'restored'; Mode = 'restored'; Setup = '' }
        @{ Name = 'topmost'; Mode = 'topmost'; Setup = '' }
        @{ Name = 'snapped'; Mode = 'normal'; Setup = 'Snap the fixture first and check that it stays snapped. ' }
        @{ Name = 'elevated'; Mode = 'normal'; Setup = 'Approve UAC for the blank D0 fixture and close it after observing the click. ' }
        @{ Name = 'virtual-desktop'; Mode = 'normal'; Setup = 'Move only the fixture to another desktop, return and click red to verify no switch, then move it back and repeat. ' }
    )
    foreach ($case in $cases) {
        $fixture = $null
        $overlay = $null
        $elevated = $case.Name -eq 'elevated'
        Write-Host ("{0} - {1}Focus this console, then click the red area. Return here and press P (PASS), F (FAIL), or L (FLASH)." -f $case.Name, $case.Setup)
        try {
            if ($elevated) {
                try {
                    $fixture = Start-Process -FilePath $fixtureExe -ArgumentList $case.Mode -Verb RunAs -PassThru
                } catch {
                    Add-Content -LiteralPath $results -Value 'elevated = NOT RUN (UAC launch failed or was canceled)'
                    continue
                }
            } else {
                $fixture = Start-Process -FilePath $fixtureExe -ArgumentList $case.Mode -PassThru
            }
            $overlay = Start-Process -FilePath $overlayExe -ArgumentList '--physical-click', $fixture.Id -NoNewWindow -PassThru

            $answer = $null
            while (-not $answer) {
                if ($overlay.HasExited) { throw "Overlay exited with code $($overlay.ExitCode)." }
                if ([Console]::KeyAvailable) {
                    $answer = switch ([Console]::ReadKey($true).Key) {
                        P { 'PASS' }
                        F { 'FAIL' }
                        L { 'FLASH' }
                    }
                } else {
                    Start-Sleep -Milliseconds 50
                }
            }
            $line = '{0} = {1}' -f $case.Name, $answer
            Add-Content -LiteralPath $results -Value $line
            Write-Host $line
        } finally {
            if ($overlay -and -not $overlay.HasExited) {
                $overlay.Kill()
                $overlay.WaitForExit()
            }
            if ($fixture -and -not $fixture.HasExited) {
                if ($elevated) {
                    Write-Host 'Close the elevated Awl D0 Fixture window to continue.'
                    while (-not $fixture.WaitForExit(250)) {}
                } else {
                    [void]$fixture.CloseMainWindow()
                    if (-not $fixture.WaitForExit(2000)) {
                        $fixture.Kill()
                        $fixture.WaitForExit()
                    }
                }
            }
        }
    }
    Write-Host "Saved $results"
} finally {
    Pop-Location
}
