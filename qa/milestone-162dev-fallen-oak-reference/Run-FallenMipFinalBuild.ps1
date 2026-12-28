$ErrorActionPreference='Stop';$r='D:\dev\26.4.1 Rust';$q="$r\qa\milestone-162dev-fallen-oak-reference";$target="$r\target\fallen-oak-visual-mip-private"
$deadline=(Get-Date).AddMinutes(20);while(!(Test-Path "$q\private-mip-visual-full-exit.txt")){if((Get-Date)-gt $deadline){throw 'Prior full deadline'};Start-Sleep 10}
if((Get-Content "$q\private-mip-visual-full-exit.txt" -Raw).Trim() -ne '0'){throw 'Prior regression failed; do not hide failure'}
& pwsh -NoProfile -File "$r\tools\cleanup-completed\Ensure-BuildSpace.ps1" -Phase '15.7-final-cutout-source-review';if($LASTEXITCODE){exit 1}
$exe="$target\release\xyocraft2641.exe";$old='C936EC7FB5C8239821BDD508205AD4DA3A37625B029D9DB351EB58E9920D8BEE';if((Get-FileHash $exe).Hash -ne $old){throw 'Prior exact binary changed'}
Copy-Item -LiteralPath $exe -Destination "$q\candidate-C936-qa.exe";if((Get-FileHash "$q\candidate-C936-qa.exe").Hash -ne $old){throw 'Prior candidate backup mismatch'}
Set-Location "$q\visual-mip-final-run";$env:CARGO_TARGET_DIR=$target
cargo build --offline --release *> "$q\private-mip-final-build.log";$c=$LASTEXITCODE;$c|Set-Content "$q\private-mip-final-build-exit.txt";if($c){exit $c};Get-FileHash $exe|Out-File "$q\private-mip-final-build-hash.txt"