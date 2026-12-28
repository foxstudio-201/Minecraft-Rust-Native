$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust'
$q='qa\milestone-166dev-sapling-random-light-reference';$prior='qa\milestone-165dev-oak-sapling-reference'
try{
$deadline=(Get-Date).AddMinutes(800)
while(!(Test-Path "$prior\promotion-exit.txt")){if((Get-Date) -gt $deadline){throw 'Timed out waiting 16.0 promotion'};if(Test-Path "$prior\promotion-error.txt"){throw 'Previous checkpoint promotion failed'};Start-Sleep -Seconds 12}
if((Get-Content "$prior\promotion-exit.txt" -Raw).Trim() -ne 'PROMOTED-CAPTURED-QUEUED'){throw '16.0 not promoted'}
while(!(Test-Path "$q\private-sapling-random-focused-exit.txt") -or !(Test-Path "$q\private-sapling-random-full-exit.txt")){if((Get-Date) -gt $deadline){throw 'Private pointed GPU test timeout'};Start-Sleep 12}; & pwsh -NoProfile -File "$q\Apply-16.1.ps1";if($LASTEXITCODE){throw '16.1 apply failed'}
'APPLIED'|Set-Content "$q\apply-exit.txt"
$root=(Get-Location).Path;$p=Start-Process pwsh -ArgumentList ('-NoProfile -File "'+$root+'\'+$q+'\Run-16.1-final.ps1"') -WorkingDirectory $root -WindowStyle Hidden -RedirectStandardOutput "$root\$q\regression-final-stdout.log" -RedirectStandardError "$root\$q\regression-final-stderr.log" -PassThru
"NEXT PID $($p.Id)"
}catch{$_|Out-String|Set-Content "$q\continue-error.txt";exit 1}


















