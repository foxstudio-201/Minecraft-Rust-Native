$ErrorActionPreference='Stop';$r='D:\dev\26.4.1 Rust';$q=$PSScriptRoot;$prev="$r\qa\milestone-183dev-noise-flower-worldgen-reference\private-catalog-fixed-extended-actual-exit.txt";$deadline=(Get-Date).AddHours(12)
foreach($f in $prev,"$q\private-single-count-build-hash.txt"){while(!(Test-Path $f)){if((Get-Date)-gt $deadline){throw "Wait timeout $f"};Start-Sleep 15}}
if((Get-Content $prev).Trim() -ne '0' -or (Get-Content "$q\private-single-count-build-exit.txt").Trim() -ne '0'){throw 'Prior or build failed'}
$sha=(Get-Content "$q\private-single-count-build-hash.txt").Trim();if((Get-FileHash "$r\target\moss-bonemeal-single-count-private\release\xyocraft2641.exe").Hash -ne $sha){throw 'Candidate hash mismatch'}
$full="$q\private-single-count-full-exit.txt";while(!(Test-Path $full)){if((Get-Date)-gt $deadline){throw "Full source timeout"};Start-Sleep 15};if((Get-Content $full -Raw).Trim() -ne "0" -or (Get-Content "$q\private-single-count-full.log" -Raw) -notmatch "source_creative_actual_click_all_catalog_ids=\d+"){throw "Missing actual corrected catalog proof"};foreach($phase in @(@{n='moss-bonemeal';s='Run-MossBoneMealSingleCountFocused.ps1'},@{n='light';s='Run-MossBoneMealSingleCountLight.ps1'},@{n='extended';s='Run-MossBoneMealSingleCountExtended.ps1'})){while(Get-Process xyocraft2641 -EA SilentlyContinue){if((Get-Date)-gt $deadline){throw 'Other game running'};Start-Sleep 15};& pwsh -NoProfile -File "$r\tools\cleanup-completed\Ensure-BuildSpace.ps1" -Phase "17.7-single-count-$($phase.n)";if($LASTEXITCODE){exit 1};& pwsh -NoProfile -File "$q\$($phase.s)" *> "$q\private-single-count-$($phase.n)-actual.log";$c=$LASTEXITCODE;$c|Set-Content "$q\private-single-count-$($phase.n)-actual-exit.txt";if($c){exit $c}}










