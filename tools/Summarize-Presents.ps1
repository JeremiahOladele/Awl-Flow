# Analyze one transition-only capture. Feed interval-filtered CSV for motion; never include idle gaps.
param(
    [Parameter(Mandatory = $true)][string]$CsvPath,
    [ValidateRange(1, 1000)][double]$RefreshHz = 60,
    [Parameter(Mandatory = $true)][string]$OutputPath
)
$ErrorActionPreference = 'Stop'
$awlRows = @(Import-Csv -LiteralPath $CsvPath)
if ($awlRows.Count -eq 0) { throw 'No present rows: not proof of smooth compositor animation or a valid idle capture.' }
if (-not ($awlRows[0].PSObject.Properties.Name -contains 'MsBetweenPresents')) { throw 'Use a PresentMon console version exposing MsBetweenPresents; retain its help/version.' }
function Get-AwlPercentile([double[]]$Values, [double]$Quantile) {
    $awlSorted = @($Values | Sort-Object)
    $awlRank = [Math]::Max(0, [Math]::Ceiling($Quantile * $awlSorted.Count) - 1)
    return $awlSorted[$awlRank]
}
$awlResults = foreach ($awlGroup in ($awlRows | Group-Object ProcessID,SwapChainAddress)) {
    # First captured interval may refer to a present before the capture boundary.
    $awlIntervals = @($awlGroup.Group | Select-Object -Skip 1 | ForEach-Object {
        $awlValue = 0.0
        if ([double]::TryParse($_.MsBetweenPresents, [Globalization.NumberStyles]::Float, [Globalization.CultureInfo]::InvariantCulture, [ref]$awlValue) -and $awlValue -gt 0) { $awlValue }
    })
    if ($awlIntervals.Count -eq 0) { continue }
    [pscustomobject]@{
        ProcessAndSwapChain = $awlGroup.Name
        IntervalSamples = $awlIntervals.Count
        P50Ms = Get-AwlPercentile $awlIntervals 0.50
        P95Ms = Get-AwlPercentile $awlIntervals 0.95
        P99Ms = Get-AwlPercentile $awlIntervals 0.99
        MissedRefreshCandidates = @($awlIntervals | Where-Object { $_ -gt 1.5 * 1000 / $RefreshHz }).Count
        RefreshHz = $RefreshHz
        Scope = 'application present cadence, not compositor/display cadence'
    }
}
@($awlResults) | ConvertTo-Json -Depth 4 | Set-Content -LiteralPath $OutputPath
$awlResults
