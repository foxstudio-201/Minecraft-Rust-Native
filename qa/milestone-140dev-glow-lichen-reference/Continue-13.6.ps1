$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust'
$q='qa\milestone-140dev-glow-lichen-reference'
try{
$deadline=(Get-Date).AddMinutes(130)
while(!(Test-Path "$q\regression-final-exit.txt")){if((Get-Date) -gt $deadline){throw 'Timed out waiting for 13.6 full regression'};if(Test-Path "$q\continue-error.txt"){throw '13.6 apply guard error'};Start-Sleep -Seconds 12}
if((Get-Content "$q\regression-final-exit.txt" -Raw).Trim() -ne 'PASS'){throw '13.6 full regression failed'}
$hash=(Get-FileHash 'target\stage-04\release\xyocraft2641.exe').Hash
do{$log=Get-Content "$q\regression-final-stdout.log" -Raw -EA SilentlyContinue;if($log -match '135 passed; 0 failed' -and $log -match $hash){break};if((Get-Date) -gt $deadline){throw '13.6 proof log not flushed'};Start-Sleep -Seconds 8}while($true)
& pwsh -NoProfile -File "$q\Promote-13.6.ps1";if($LASTEXITCODE){throw '13.6 promotion failed'}
& pwsh -NoProfile -File "$q\Publish-13.6.ps1";if($LASTEXITCODE){throw '13.6 publication failed'}
'PROMOTED-CAPTURED-QUEUED'|Set-Content "$q\promotion-exit.txt"
}catch{$_|Out-String|Set-Content "$q\promotion-error.txt";exit 1}
