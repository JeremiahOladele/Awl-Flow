param(
    [Parameter(Mandatory = $true)][string]$Log,
    [Parameter(Mandatory = $true)][string]$Output
)

$ErrorActionPreference = 'Stop'

if (!(Test-Path -LiteralPath $Log)) { throw "missing log: $Log" }

# A logical update ends at section_motion.  Its preceding frame_stats records belong
# to that update; only updates explicitly marked active are eligible for the gate.
$updates = @()
$pending = @{}
$active = $false
foreach ($line in Get-Content -LiteralPath $Log) {
    if ($line -match '^frame_stats monitor=(\d+) chain=(\d+) stats=Some\(DXGI_FRAME_STATISTICS_MEDIA \{ PresentCount: \d+, PresentRefreshCount: \d+, SyncRefreshCount: (\d+),') {
        $pending["$($matches[1]):$($matches[2])"] = [int64]$matches[3]
        continue
    }
    if ($line -match '^section_motion monitor=(\d+) .* active=(true|false)$') {
        $updates += [pscustomobject]@{
            monitor = [int]$matches[1]
            active = [bool]::Parse($matches[2])
            refresh = $pending.Clone()
        }
        $pending.Clear()
    }
}

$previous = @{}
$rows = @()
foreach ($update in $updates) {
    foreach ($entry in $update.refresh.GetEnumerator()) {
        $key = $entry.Key
        $value = [int64]$entry.Value
        if ($update.active -and $previous.ContainsKey($key)) {
            $delta = $value - [int64]$previous[$key]
            if ($delta -gt 0) {
                $parts = $key.Split(':')
                $rows += [pscustomobject]@{
                    monitor = [int]$parts[0]
                    chain = [int]$parts[1]
                    refresh_steps = $delta
                }
            }
        }
        if ($update.active) { $previous[$key] = $value } else { $previous.Remove($key) }
    }
}

$chains = @()
foreach ($group in ($rows | Group-Object monitor, chain)) {
    $samples = @($group.Group)
    $chains += [pscustomobject]@{
        monitor = $samples[0].monitor
        chain = $samples[0].chain
        active_intervals = $samples.Count
        above_1_5x = @($samples | Where-Object { $_.refresh_steps -ge 2 }).Count
        above_2x = @($samples | Where-Object { $_.refresh_steps -ge 3 }).Count
        maximum_refresh_steps = ($samples | Measure-Object -Property refresh_steps -Maximum).Maximum
    }
}

$summary = [pscustomobject]@{
    source = (Resolve-Path -LiteralPath $Log).Path
    active_updates = @($updates | Where-Object active).Count
    inactive_updates = @($updates | Where-Object { !$_.active }).Count
    chains = $chains
    gate_pass = (@($chains | Where-Object { $_.above_2x -ne 0 }).Count -eq 0)
}
$parent = Split-Path -Parent $Output
if ($parent) { New-Item -ItemType Directory -Force -Path $parent | Out-Null }
$summary | ConvertTo-Json -Depth 4 | Set-Content -LiteralPath $Output -Encoding utf8
if (!$summary.gate_pass) { exit 2 }
