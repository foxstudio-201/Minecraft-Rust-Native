$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust'
$q='qa\milestone-140dev-glow-lichen-reference';$prior='qa\milestone-139dev-wide-native-id'
try{
$deadline=(Get-Date).AddMinutes(110)
while(!(Test-Path "$prior\promotion-exit.txt") -or !(Test-Path "$q\private-lichen-full2-exit.txt")){if((Get-Date) -gt $deadline){throw 'Timed out waiting for previous promotion or private source proof'};if(Test-Path "$prior\continue-error.txt"){throw '13.5 previous guard error'};Start-Sleep -Seconds 12}
if((Get-Content "$prior\promotion-exit.txt" -Raw).Trim() -ne 'PROMOTED-CAPTURED-QUEUED'){throw '13.5 promotion incomplete'}
if((Get-Content "$q\private-lichen-full2-exit.txt" -Raw).Trim() -ne '0'){throw '13.6 private tests failed'}
& pwsh -NoProfile -File "$q\Apply-13.6.ps1";if($LASTEXITCODE){throw '13.6 apply failed'}
'APPLIED'|Set-Content "$q\apply-exit.txt"
$root=(Get-Location).Path
$p=Start-Process pwsh -ArgumentList ('-NoProfile -File "'+$root+'\'+$q+'\Run-13.6-final.ps1"') -WorkingDirectory $root -WindowStyle Hidden -RedirectStandardOutput "$root\$q\regression-final-stdout.log" -RedirectStandardError "$root\$q\regression-final-stderr.log" -PassThru
"NEXT PID $($p.Id)"
}catch{$_|Out-String|Set-Content "$q\continue-error.txt";exit 1}
