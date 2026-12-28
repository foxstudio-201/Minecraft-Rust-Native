$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust'
$q='qa\milestone-136dev-ice-neighbor-reference';$next='qa\milestone-137dev-snowball-reference'
try{
$deadline=(Get-Date).AddMinutes(35)
while(!(Test-Path "$q\regression-final-exit.txt")){if((Get-Date) -gt $deadline){throw 'Timed out waiting for current full test'};Start-Sleep -Seconds 10}
if((Get-Content "$q\regression-final-exit.txt" -Raw).Trim() -ne 'PASS'){throw 'Full regression failed'}
# Parent PowerShell redirection can flush after child writes PASS; wait for exact candidate evidence.
$hash=(Get-FileHash 'target\stage-04\release\xyocraft2641.exe').Hash
do{$log=Get-Content "$q\regression-final-stdout.log" -Raw -EA SilentlyContinue;if($log -match '123 passed; 0 failed' -and $log -match $hash){break};if((Get-Date) -gt $deadline){throw 'Proof log not flushed'};Start-Sleep -Seconds 8}while($true)
& pwsh -NoProfile -File "$q\Promote-13.3.ps1";if($LASTEXITCODE){throw '13.3 promotion failed'}
& pwsh -NoProfile -File "$q\Publish-13.3.ps1";if($LASTEXITCODE){throw '13.3 publication failed'}
'PROMOTED-CAPTURED-QUEUED'|Set-Content "$q\promotion-exit.txt"
& pwsh -NoProfile -File "$next\Apply-13.4.ps1";if($LASTEXITCODE){throw '13.4 apply failed'}
'APPLIED'|Set-Content "$next\apply-exit.txt"
$root=(Get-Location).Path
$p=Start-Process pwsh -ArgumentList ('-NoProfile -File "'+$root+'\'+$next+'\Run-13.4-final.ps1"') -WorkingDirectory $root -WindowStyle Hidden -RedirectStandardOutput "$root\$next\regression-final-stdout.log" -RedirectStandardError "$root\$next\regression-final-stderr.log" -PassThru
"NEXT PID $($p.Id)"
}catch{$_|Out-String|Set-Content "$q\continue-error.txt";exit 1}
