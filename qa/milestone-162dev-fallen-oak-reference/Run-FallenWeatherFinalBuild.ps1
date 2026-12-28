$ErrorActionPreference='Stop';$r='D:\dev\26.4.1 Rust';$q="$r\qa\milestone-162dev-fallen-oak-reference";$target="$r\target\fallen-oak-visual-mip-private"
$deadline=(Get-Date).AddMinutes(20);while(!(Test-Path "$q\private-mip-final-extended-v2-actual-exit.txt")){if((Get-Date)-gt $deadline){throw 'Prior full deadline'};Start-Sleep 10}
if((Get-Content "$q\private-mip-final-extended-v2-actual-exit.txt" -Raw).Trim() -ne '0'){throw 'Prior regression failed; do not hide failure'}
& pwsh -NoProfile -File "$r\tools\cleanup-completed\Ensure-BuildSpace.ps1" -Phase '15.7-final-default-weather-source-review';if($LASTEXITCODE){exit 1}
$exe="$target\release\xyocraft2641.exe";$old='7F385E809687D42C4707B7FD66B6BEC2E6280523ACEB658B0EACC71B824ED26D';if((Get-FileHash $exe).Hash -ne $old){throw 'Prior exact binary changed'}
Copy-Item -LiteralPath $exe -Destination "$q\candidate-7F385E-qa.exe";if((Get-FileHash "$q\candidate-7F385E-qa.exe").Hash -ne $old){throw 'Prior candidate backup mismatch'}
Set-Location "$q\visual-weather-final-run";$env:CARGO_TARGET_DIR=$target
cargo build --offline --release *> "$q\private-weather-final-build.log";$c=$LASTEXITCODE;$c|Set-Content "$q\private-weather-final-build-exit.txt";if($c){exit $c};Get-FileHash $exe|Out-File "$q\private-weather-final-build-hash.txt"