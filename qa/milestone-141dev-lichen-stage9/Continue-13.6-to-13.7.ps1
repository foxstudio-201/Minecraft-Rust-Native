$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust'
$q='qa\milestone-141dev-lichen-stage9';$prior='qa\milestone-140dev-glow-lichen-reference'
try{
$deadline=(Get-Date).AddMinutes(160)
while(!(Test-Path "$prior\promotion-exit.txt") -or !(Test-Path "$q\private-v16-full-exit.txt")){if((Get-Date) -gt $deadline){throw 'Timed out waiting source v16 proof'};if(Test-Path "$prior\promotion-error.txt"){throw 'Previous checkpoint promotion failed'};Start-Sleep -Seconds 12}
if((Get-Content "$prior\promotion-exit.txt" -Raw).Trim() -ne 'PROMOTED-CAPTURED-QUEUED'){throw '13.6 not promoted'}
if((Get-Content "$q\private-v16-full-exit.txt" -Raw).Trim() -ne '0'){throw 'Private stage9 tests failed'}
& pwsh -NoProfile -File "$q\Apply-13.7.ps1";if($LASTEXITCODE){throw '13.7 apply failed'}
'APPLIED'|Set-Content "$q\apply-exit.txt"
$root=(Get-Location).Path;$p=Start-Process pwsh -ArgumentList ('-NoProfile -File "'+$root+'\'+$q+'\Run-13.7-final.ps1"') -WorkingDirectory $root -WindowStyle Hidden -RedirectStandardOutput "$root\$q\regression-final-stdout.log" -RedirectStandardError "$root\$q\regression-final-stderr.log" -PassThru
"NEXT PID $($p.Id)"
}catch{$_|Out-String|Set-Content "$q\continue-error.txt";exit 1}
