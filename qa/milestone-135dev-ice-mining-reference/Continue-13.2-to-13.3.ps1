$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust'
$q='qa\milestone-135dev-ice-mining-reference';$next='qa\milestone-136dev-ice-neighbor-reference'
try{
$deadline=(Get-Date).AddMinutes(30)
while(!(Test-Path "$q\regression-fixed2-exit.txt")){if((Get-Date) -gt $deadline){throw 'Timed out waiting for current full test'};Start-Sleep -Seconds 10}
if((Get-Content "$q\regression-fixed2-exit.txt" -Raw).Trim() -ne 'PASS'){throw 'Full regression failed'}
& pwsh -NoProfile -File "$q\Promote-13.2-fixed2.ps1";if($LASTEXITCODE){throw '13.2 promotion failed'}
& pwsh -NoProfile -File "$q\Publish-13.2-fixed2.ps1";if($LASTEXITCODE){throw '13.2 publication failed'}
'PROMOTED-CAPTURED-QUEUED'|Set-Content "$q\promotion-fixed2-exit.txt"
& pwsh -NoProfile -File "$next\Apply-13.3.ps1";if($LASTEXITCODE){throw '13.3 apply failed'}
'APPLIED'|Set-Content "$next\apply-exit.txt"
& pwsh -NoProfile -File "$next\Run-13.3-final.ps1" 1> "$next\regression-final-stdout.log" 2> "$next\regression-final-stderr.log"
if($LASTEXITCODE){throw '13.3 regression failed'}
}catch{$_|Out-String|Set-Content "$q\continue-fixed2-error.txt";exit 1}
