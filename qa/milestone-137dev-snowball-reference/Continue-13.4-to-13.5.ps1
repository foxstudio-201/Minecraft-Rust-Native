$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust'
$q='qa\milestone-137dev-snowball-reference';$next='qa\milestone-139dev-wide-native-id'
try{
$deadline=(Get-Date).AddMinutes(60)
while(!(Test-Path "$q\regression-final-exit.txt")){if((Get-Date) -gt $deadline){throw 'Timed out waiting for 13.4 full regression'};Start-Sleep -Seconds 12}
if((Get-Content "$q\regression-final-exit.txt" -Raw).Trim() -ne 'PASS'){throw '13.4 full regression failed'}
$hash=(Get-FileHash 'target\stage-04\release\xyocraft2641.exe').Hash
do{$log=Get-Content "$q\regression-final-stdout.log" -Raw -EA SilentlyContinue;if($log -match '129 passed; 0 failed' -and $log -match $hash){break};if((Get-Date) -gt $deadline){throw '13.4 proof log not flushed'};Start-Sleep -Seconds 8}while($true)
& pwsh -NoProfile -File "$q\Promote-13.4.ps1";if($LASTEXITCODE){throw '13.4 promotion failed'}
& pwsh -NoProfile -File "$q\Publish-13.4.ps1";if($LASTEXITCODE){throw '13.4 publication failed'}
'PROMOTED-CAPTURED-QUEUED'|Set-Content "$q\promotion-exit.txt"
& pwsh -NoProfile -File "$next\Apply-13.5.ps1";if($LASTEXITCODE){throw '13.5 apply failed'}
'APPLIED'|Set-Content "$next\apply-exit.txt"
$root=(Get-Location).Path
$p=Start-Process pwsh -ArgumentList ('-NoProfile -File "'+$root+'\'+$next+'\Run-13.5-final.ps1"') -WorkingDirectory $root -WindowStyle Hidden -RedirectStandardOutput "$root\$next\regression-final-stdout.log" -RedirectStandardError "$root\$next\regression-final-stderr.log" -PassThru
"NEXT PID $($p.Id)"
}catch{$_|Out-String|Set-Content "$q\continue-error.txt";exit 1}
