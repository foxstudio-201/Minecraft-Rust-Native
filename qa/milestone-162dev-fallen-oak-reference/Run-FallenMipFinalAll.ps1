$ErrorActionPreference='Stop';$r='D:\dev\26.4.1 Rust';$q="$r\qa\milestone-162dev-fallen-oak-reference";$deadline=(Get-Date).AddMinutes(30)
while(!(Test-Path "$q\private-mip-final-build-exit.txt")){if((Get-Date)-gt $deadline){throw 'Final build deadline'};Start-Sleep 10}
if((Get-Content "$q\private-mip-final-build-exit.txt" -Raw).Trim() -ne '0'){throw 'Final build failed'}
while(!(Test-Path "$q\private-mip-final-build-hash.txt")){if((Get-Date)-gt $deadline){throw 'Final hash deadline'};Start-Sleep 2}
$full=Start-Process pwsh -ArgumentList @('-NoProfile','-File',('"'+$q+'\Run-FallenMipFinalFull.ps1"')) -WindowStyle Hidden -RedirectStandardOutput "$q\private-mip-final-full.stdout.log" -RedirectStandardError "$q\private-mip-final-full.stderr.log" -PassThru
foreach($phase in @(@{name='decorator';script='Run-FallenMipFinalFocused.ps1'},@{name='light';script='Run-CutoutFinalLightFocused.ps1'},@{name='pack';script='Run-FallenMipFinalPackFocused.ps1'})){
 while(Get-Process xyocraft2641 -EA SilentlyContinue){if((Get-Date)-gt $deadline){throw 'GPU in use; do not interrupt'};Start-Sleep 10}
 & pwsh -NoProfile -File "$q\$($phase.script)" *> "$q\private-mip-final-$($phase.name)-actual.log";$c=$LASTEXITCODE;$c|Set-Content "$q\private-mip-final-$($phase.name)-actual-exit.txt";if($c){throw "Actual $($phase.name) failed"}
}