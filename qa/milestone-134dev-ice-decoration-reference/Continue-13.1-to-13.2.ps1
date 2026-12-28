$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust'
$q='qa\milestone-134dev-ice-decoration-reference';$next='qa\milestone-135dev-ice-mining-reference'
try{
$deadline=(Get-Date).AddMinutes(30)
while(!(Test-Path "$q\regression-final-exit.txt")){if((Get-Date) -gt $deadline){throw 'Timed out waiting for current full test'};Start-Sleep -Seconds 10}
if((Get-Content "$q\regression-final-exit.txt" -Raw).Trim() -ne 'PASS'){throw 'Full regression failed'}
& pwsh -NoProfile -File "$q\Promote-13.1.ps1";if($LASTEXITCODE){throw '13.1 promotion failed'}
& pwsh -NoProfile -File "$q\Publish-13.1.ps1";if($LASTEXITCODE){throw '13.1 publication failed'}
'PROMOTED-CAPTURED-QUEUED'|Set-Content "$q\promotion-exit.txt"
& pwsh -NoProfile -File "$next\Apply-13.2.ps1";if($LASTEXITCODE){throw '13.2 apply failed'}
'APPLIED'|Set-Content "$next\apply-exit.txt"
& pwsh -NoProfile -File "$next\Run-13.2-final.ps1";if($LASTEXITCODE){throw '13.2 regression failed'}
}catch{$_|Out-String|Set-Content "$q\continue-error.txt";exit 1}
