param(
    [string]$Binary = 'target/release/Awl-Rust-Dev.exe',
    # Frozen references live outside target so a clean never removes them.
    [string]$PreBlurBinary = 'evidence/baselines/pre-blur/Awl-Rust-Dev.exe',
    [string]$Baseline = 'evidence/baselines/identity-legacy-eight',
    [string]$Output = 'target/legacy-investigation/final-eight'
)
# Repeat the existing frozen cases; never modify baseline/config/fixture inputs.
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
function Absolute([string]$path) { if ([IO.Path]::IsPathRooted($path)) { $path } else { Join-Path $root $path } }
$Binary = Absolute $Binary
$PreBlurBinary = Absolute $PreBlurBinary
$Baseline = Absolute $Baseline
$Output = Absolute $Output
$baselineRoot = [IO.Path]::GetFullPath($Baseline).TrimEnd('\', '/')
$outputRoot = [IO.Path]::GetFullPath($Output).TrimEnd('\', '/')
if ($outputRoot.Equals($baselineRoot, [StringComparison]::OrdinalIgnoreCase) -or
    $outputRoot.StartsWith($baselineRoot + [IO.Path]::DirectorySeparatorChar, [StringComparison]::OrdinalIgnoreCase)) {
    throw 'Output must not be the baseline directory or a directory inside it'
}
New-Item -ItemType Directory -Path $Output -Force | Out-Null
$rows = @()
foreach ($edge in @('top', 'right', 'bottom', 'left')) {
    foreach ($state in @('attached-96', 'pushed-120')) {
        $name = "$edge-$state"
        $dpi = if ($state -eq 'pushed-120') { 120 } else { 96 }
        $width = if ($dpi -eq 120) { 1200 } else { 960 }
        $height = if ($dpi -eq 120) { 675 } else { 540 }
        $inputDir = Join-Path $root "docs/evidence/b3/visual/matrix/$name"
        $config = Join-Path $inputDir 'config.toml'
        $arguments = @('--config', $config, '--width', "$width", '--height', "$height", '--dpi', "$dpi")
        $fixture = Join-Path $inputDir 'windows.json'
        if ($state -eq 'pushed-120' -and -not (Test-Path -LiteralPath $fixture)) {
            throw "Missing frozen pushed-case window fixture: $name"
        }
        if (Test-Path -LiteralPath $fixture) {
            $arguments += @('--window-fixture', $fixture)
        }
        $row = [ordered]@{ name = $name; windows_fixture = (Test-Path -LiteralPath $fixture) }
        $row['config_sha256'] = (Get-FileHash -LiteralPath $config).Hash
        if (Test-Path -LiteralPath $fixture) { $row['windows_sha256'] = (Get-FileHash -LiteralPath $fixture).Hash }
        foreach ($stage in @('current-cpu', 'pre-blur-cpu', 'current-gpu', 'pre-blur-gpu')) {
            $exe = if ($stage.StartsWith('pre-blur')) { $PreBlurBinary } else { $Binary }
            $export = Join-Path $Output "$name-$stage.bgra"
            $run = $arguments + @('--export', $export, '--log', (Join-Path $Output "$name-$stage.log"))
            if ($stage.EndsWith('gpu')) { $run += '--gpu-export' }
            # Start-Process joins ArgumentList into a command line. Quote file
            # arguments explicitly so repository paths containing spaces work.
            $run = $run | ForEach-Object { if ($_ -match '\s') { '"' + $_ + '"' } else { $_ } }
            $p = Start-Process -FilePath $exe -ArgumentList $run -WindowStyle Hidden -Wait -PassThru
            if ($p.ExitCode -ne 0) { throw "Export failed: $name $stage ($($p.ExitCode))" }
            $row[$stage] = (Get-FileHash -LiteralPath $export -Algorithm SHA256).Hash
        }
        $row['frozen-cpu'] = (Get-FileHash -LiteralPath (Join-Path $Baseline "$name.bgra") -Algorithm SHA256).Hash
        $row['cpu_identical'] = $row['current-cpu'] -eq $row['frozen-cpu'] -and $row['pre-blur-cpu'] -eq $row['frozen-cpu']
        $row['gpu_identical'] = $row['current-gpu'] -eq $row['pre-blur-gpu']
        $rows += $row
        [ordered]@{ binary = $Binary; binary_sha256 = (Get-FileHash $Binary).Hash; pre_blur_binary = $PreBlurBinary; pre_blur_sha256 = (Get-FileHash $PreBlurBinary).Hash; cases = $rows } |
            ConvertTo-Json -Depth 6 | Set-Content -LiteralPath (Join-Path $Output 'receipt.json')
        if (-not $row['cpu_identical'] -or -not $row['gpu_identical']) { throw "Byte-identity gate FAILED: $name; stopped" }
        Write-Output "$name CPU=BYTE_IDENTICAL GPU=BYTE_IDENTICAL pre-blur-CPU=BYTE_IDENTICAL"
    }
}
Write-Output 'PASS: CPU 8/8; GPU 8/8; pre-blur CPU 8/8; no baseline changes'
