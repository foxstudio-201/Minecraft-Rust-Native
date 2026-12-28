$ErrorActionPreference='Stop';$r='D:\dev\26.4.1 Rust';$q=$PSScriptRoot;$prev="$r\qa\milestone-204dev-spore-blossom-worldgen-reference\private-single-count-extended-actual-exit.txt";$deadline=(Get-Date).AddHours(12)
foreach($f in $prev,"$q\private-single-count-build-hash.txt"){while(!(Test-Path $f)){if((Get-Date)-gt $deadline){throw "Wait timeout $f"};Start-Sleep 15}}
if((Get-Content $prev).Trim() -ne '0' -or (Get-Content "$q\private-single-count-build-exit.txt").Trim() -ne '0'){throw 'Prior or build failed'}
$sha=(Get-Content "$q\private-single-count-build-hash.txt").Trim();if((Get-FileHash "$r\target\standalone-vines-natural-single-count-private\release\xyocraft2641.exe").Hash -ne $sha){throw 'Candidate hash mismatch'}
foreach($phase in @(@{n='standalone-vines-natural';s='Run-StandaloneVinesWorldgenSingleCountFocused.ps1'},@{n='light';s='Run-StandaloneVinesWorldgenSingleCountLight.ps1'},@{n='extended';s='Run-StandaloneVinesWorldgenSingleCountExtended.ps1'})){while(Get-Process xyocraft2641 -EA SilentlyContinue){if((Get-Date)-gt $deadline){throw 'Other game running'};Start-Sleep 15};& pwsh -NoProfile -File "$r\tools\cleanup-completed\Ensure-BuildSpace.ps1" -Phase "18.3-single-count-$($phase.n)";if($LASTEXITCODE){exit 1};& pwsh -NoProfile -File "$q\$($phase.s)" *> "$q\private-single-count-$($phase.n)-actual.log";$c=$LASTEXITCODE;$c|Set-Content "$q\private-single-count-$($phase.n)-actual-exit.txt";if($c){exit $c}}









