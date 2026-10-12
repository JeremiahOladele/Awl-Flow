# External evidence sampler; does not add any polling to Awl itself.
param(
    [Parameter(Mandatory = $true)][int]$AwlProcessId,
    [ValidateRange(1, 3600)][int]$Seconds = 60,
    [Parameter(Mandatory = $true)][string]$OutputPath
)
$ErrorActionPreference = 'Stop'
$awlLogicalCores = [Environment]::ProcessorCount
$awlTimer = [Diagnostics.Stopwatch]::StartNew()
$awlSamples = [Collections.Generic.List[object]]::new()
$awlPreviousCpu = $null
$awlPreviousTime = $null
for ($awlIndex = 0; $awlIndex -le $Seconds; $awlIndex++) {
    $awlProcess = Get-Process -Id $AwlProcessId
    if ($awlProcess.ProcessName -ne 'Awl') { throw 'Specified PID is not Awl; refusing to label another process as Awl.' }
    $awlElapsed = $awlTimer.Elapsed.TotalSeconds
    $awlCpu = $awlProcess.TotalProcessorTime.TotalSeconds
    $awlPercent = $null
    if ($null -ne $awlPreviousCpu) {
        $awlPercent = 100 * ($awlCpu - $awlPreviousCpu) / ($awlElapsed - $awlPreviousTime) / $awlLogicalCores
    }
    $awlSamples.Add([pscustomobject]@{
        ProcessId = $AwlProcessId
        ElapsedSeconds = $awlElapsed
        TotalCpuSeconds = $awlCpu
        CpuPercentNormalized = $awlPercent
        PrivateBytes = $awlProcess.PrivateMemorySize64
        WorkingSetBytes = $awlProcess.WorkingSet64
        LogicalProcessors = $awlLogicalCores
    })
    $awlPreviousCpu = $awlCpu
    $awlPreviousTime = $awlElapsed
    if ($awlIndex -lt $Seconds) { Start-Sleep -Seconds 1 }
}
$awlSamples | Export-Csv -LiteralPath $OutputPath -NoTypeInformation
$awlFirst = $awlSamples[0]
$awlLast = $awlSamples[$awlSamples.Count - 1]
$awlSummary = [pscustomobject]@{
    ElapsedSeconds = $awlLast.ElapsedSeconds - $awlFirst.ElapsedSeconds
    CpuPercentNormalized = 100 * ($awlLast.TotalCpuSeconds - $awlFirst.TotalCpuSeconds) / ($awlLast.ElapsedSeconds - $awlFirst.ElapsedSeconds) / $awlLogicalCores
    PeakPrivateMiB = ($awlSamples | Measure-Object PrivateBytes -Maximum).Maximum / 1MB
    PeakWorkingSetMiB = ($awlSamples | Measure-Object WorkingSetBytes -Maximum).Maximum / 1MB
    Samples = $awlSamples.Count
    Scope = 'specified Awl PID only; separately account for any future child hosts'
}
$awlSummary | ConvertTo-Json | Set-Content -LiteralPath ($OutputPath + '.summary.json')
$awlSummary
