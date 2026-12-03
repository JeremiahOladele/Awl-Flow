[CmdletBinding()]
param([string]$VerifiedRoot='docs/evidence/b1/visual/verified',[string]$BinaryPath='target/release/Awl-Rust-Dev.exe')
$ErrorActionPreference='Stop'
$awlRoot=(Get-Location).Path
$awlBinary=[IO.Path]::GetFullPath((Join-Path $awlRoot $BinaryPath))
$awlVerified=[IO.Path]::GetFullPath((Join-Path $awlRoot $VerifiedRoot))
$awlScratch=Join-Path $awlRoot 'target/b1-final-render'
New-Item -ItemType Directory -Path $awlScratch -Force | Out-Null
$awlCases=Get-Content (Join-Path $awlVerified 'summary.json') -Raw | ConvertFrom-Json
$awlResults=$awlCases | ForEach-Object -ThrottleLimit 3 -Parallel {
    $item=$_
    $dir=Join-Path $using:awlScratch ($item.Fixture+'-'+$item.DPI)
    New-Item -ItemType Directory -Path $dir -Force | Out-Null
    $config=Join-Path $using:awlVerified ('configs/'+$item.Fixture+'.toml')
    $raw=Join-Path $dir 'native.bgra'
    $p=Start-Process -FilePath $using:awlBinary -ArgumentList @('--config',('"'+$config+'"'),'--export',('"'+$raw+'"'),'--width',[int](960*$item.DPI/96),'--height',[int](540*$item.DPI/96),'--dpi',$item.DPI,'--log',('"'+(Join-Path $dir 'export.log')+'"')) -WindowStyle Hidden -Wait -PassThru
    if($p.ExitCode-ne0){throw 'Final export failed'}
    $old=Join-Path $using:awlVerified ($item.Fixture+'-'+$item.DPI)
    $nativeHash=(Get-FileHash $raw).Hash
    $oldNativeHash=(Get-FileHash (Join-Path $old 'native.bgra')).Hash
    $contourHash=(Get-FileHash (Join-Path $dir 'native.contours.json')).Hash
    $oldContourHash=(Get-FileHash (Join-Path $old 'native.contours.json')).Hash
    [pscustomobject]@{Fixture=$item.Fixture;DPI=$item.DPI;NativeSHA256=$nativeHash;ContourSHA256=$contourHash;Identical=($nativeHash-eq$oldNativeHash -and $contourHash-eq$oldContourHash)}
}
@{BinarySHA256=(Get-FileHash $awlBinary).Hash;TimeUTC=[DateTime]::UtcNow.ToString('o');Cases=$awlResults;Count=$awlResults.Count;PASS=($awlResults.Count-eq52 -and @($awlResults|Where-Object {!$_.Identical}).Count-eq0)} | ConvertTo-Json -Depth 6 | Set-Content (Join-Path $awlVerified 'final-binary-equivalence.json')
if($awlResults.Count-ne52 -or @($awlResults|Where-Object {!$_.Identical}).Count){throw 'Final binary differs from measured rendered matrix'}
'Final binary: 52 identical BGRA and contour exports'
