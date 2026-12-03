[CmdletBinding()]
param(
    [Parameter(Mandatory=$true)][string]$NodePath,
    [string]$BinaryPath = 'target/release/Awl-Rust-Dev.exe',
    [string]$OutputRoot = 'docs/evidence/b1/visual/final',
    [int]$Throttle = 3
)
$ErrorActionPreference='Stop'
$awlRoot=(Get-Location).Path
$awlNode=[IO.Path]::GetFullPath($NodePath)
$awlBinary=[IO.Path]::GetFullPath((Join-Path $awlRoot $BinaryPath))
$awlOutput=[IO.Path]::GetFullPath((Join-Path $awlRoot $OutputRoot))
New-Item -ItemType Directory -Path $awlOutput -Force | Out-Null
& $awlNode (Join-Path $awlRoot 'tools/gen-golden.js') | Set-Content (Join-Path $awlOutput 'generator.txt')
if($LASTEXITCODE-ne0){throw 'Golden generator failed'}
$awlConfigDirectory=Join-Path $awlOutput 'configs'
& $awlNode (Join-Path $awlRoot 'tools/compare-visual.js') --fixtures $awlConfigDirectory
if($LASTEXITCODE-ne0){throw 'Fixture creation failed'}
$awlGoldens=Get-Content (Join-Path $awlRoot 'docs/evidence/b1/geometry/goldens.json') -Raw | ConvertFrom-Json
$awlSourceHashes=@{}
foreach($awlFile in @('Cargo.lock','apps/awl/src/main.rs','apps/awl/build.rs','apps/awl/awl.manifest','crates/core/src/lib.rs','crates/config/src/lib.rs','crates/render/src/lib.rs','crates/platform/src/lib.rs','tools/compare-visual.js','tools/reference-renderer.js','tools/gen-golden.js')){
    $awlSourceHashes[$awlFile]=(Get-FileHash (Join-Path $awlRoot $awlFile)).Hash
}
@{TimeUTC=[DateTime]::UtcNow.ToString('o');Binary=$awlBinary;BinarySHA256=(Get-FileHash $awlBinary).Hash;ReferenceSHA256=$awlGoldens.source_sha256;SourceSHA256=$awlSourceHashes;ThrottledExternalTestProcesses=$Throttle} | ConvertTo-Json -Depth 8 | Set-Content (Join-Path $awlOutput 'identity.json')
git diff -- apps crates Cargo.toml Cargo.lock config | Set-Content (Join-Path $awlOutput 'source-diff.patch')
$awlJobs=foreach($awlCase in $awlGoldens.cases){foreach($awlDpi in @(96,120,144,192)){[pscustomobject]@{Name=$awlCase.name;Dpi=$awlDpi}}}
$awlResults=$awlJobs | ForEach-Object -ThrottleLimit $Throttle -Parallel {
    $ErrorActionPreference='Stop'
    $awlItem=$_
    $awlDir=Join-Path $using:awlOutput ($awlItem.Name+'-'+$awlItem.Dpi)
    New-Item -ItemType Directory -Path $awlDir -Force | Out-Null
    $awlConfig=Join-Path $using:awlConfigDirectory ($awlItem.Name+'.toml')
    $awlRaw=Join-Path $awlDir 'native.bgra'
    $awlLog=Join-Path $awlDir 'export.log'
    $awlWidth=[int](960*$awlItem.Dpi/96)
    $awlHeight=[int](540*$awlItem.Dpi/96)
    $awlProcess=Start-Process -FilePath $using:awlBinary -ArgumentList @('--config',('"'+$awlConfig+'"'),'--export',('"'+$awlRaw+'"'),'--width',$awlWidth,'--height',$awlHeight,'--dpi',$awlItem.Dpi,'--log',('"'+$awlLog+'"')) -WindowStyle Hidden -Wait -PassThru
    if($awlProcess.ExitCode-ne0){throw ('Native export failed: '+$awlItem.Name+' dpi'+$awlItem.Dpi)}
    & $using:awlNode (Join-Path $using:awlRoot 'tools/compare-visual.js') --raw $awlRaw --case $awlItem.Name --dpi $awlItem.Dpi --out $awlDir | Set-Content (Join-Path $awlDir 'comparison-output.json')
    $awlCompareExit=$LASTEXITCODE
    $awlSource=[IO.File]::OpenRead((Join-Path $awlDir 'native.contours.json'))
    $awlArchive=[IO.File]::Create((Join-Path $awlDir 'native.contours.json.gz'))
    $awlGzip=[IO.Compression.GZipStream]::new($awlArchive,[IO.Compression.CompressionLevel]::Optimal)
    try{$awlSource.CopyTo($awlGzip)}finally{$awlGzip.Dispose();$awlArchive.Dispose();$awlSource.Dispose()}
    $awlMetrics=Get-Content (Join-Path $awlDir 'metrics.json') -Raw | ConvertFrom-Json
    [pscustomobject]@{Fixture=$awlItem.Name;DPI=$awlItem.Dpi;PASS=$awlMetrics.pass;Exit=$awlCompareExit;ContourMax=$awlMetrics.contour_max_px;ContourP99=$awlMetrics.contour_p99_px;IoU=$awlMetrics.iou;AlphaMAE=$awlMetrics.alpha_mae;Path=$awlDir}
}
$awlResults | Sort-Object Fixture,DPI | ConvertTo-Json -Depth 4 | Set-Content (Join-Path $awlOutput 'summary.json')
$awlFailed=@($awlResults|Where-Object {!$_.PASS})
"Visual runs=$($awlResults.Count) failed=$($awlFailed.Count)"
$awlFailed|Format-Table Fixture,DPI,ContourMax,ContourP99,IoU
if($awlResults.Count-ne$awlJobs.Count -or $awlFailed.Count){exit 1}