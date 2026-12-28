$ErrorActionPreference='Stop';$r='D:\dev\26.4.1 Rust';$q=$PSScriptRoot;$prev="$r\qa\milestone-348dev-noncube-crack-runtime-native\private-noncube-extended-actual-exit.txt";$deadline=(Get-Date).AddHours(12)
foreach($f in $prev,"$q\private-rebase-build-hash.txt"){while(!(Test-Path $f)){if((Get-Date)-gt $deadline){throw "Wait timeout $f"};Start-Sleep 15}}
if((Get-Content $prev).Trim() -ne '0' -or (Get-Content "$q\private-rebase-build-exit.txt").Trim() -ne '0'){throw 'Prior or build failed'}
$sha=(Get-Content "$q\private-rebase-build-hash.txt").Trim();if((Get-FileHash "$r\target\single-flower-harvest-rebase-private\release\xyocraft2641.exe").Hash -ne $sha){throw 'Candidate hash mismatch'}
$full="$q\private-rebase-full-exit.txt";while(!(Test-Path $full)){if((Get-Date)-gt $deadline){throw 'Corrected full timeout'};Start-Sleep 15};if((Get-Content $full -Raw).Trim() -ne '0' -or (Get-Content "$q\private-rebase-full.log" -Raw) -notmatch 'source_creative_actual_click_all_catalog_ids=\d+'  -or (Get-Content "$q\private-rebase-full.log" -Raw) -notmatch '275 passed; 0 failed'){throw 'Actual catalog regression missing'}
foreach($phase in @(@{n='single-flower';s='Run-RebaseFocused.ps1'},@{n='light';s='Run-RebaseLight.ps1'},@{n='extended';s='Run-RebaseExtended.ps1'})){while(Get-Process xyocraft2641 -EA SilentlyContinue){if((Get-Date)-gt $deadline){throw 'Other game running'};Start-Sleep 15};& pwsh -NoProfile -File "$r\tools\cleanup-completed\Ensure-BuildSpace.ps1" -Phase "17.5-rebase-$($phase.n)";if($LASTEXITCODE){exit 1};& pwsh -NoProfile -File "$q\$($phase.s)" *> "$q\private-rebase-$($phase.n)-actual.log";$c=$LASTEXITCODE;$c|Set-Content "$q\private-rebase-$($phase.n)-actual-exit.txt";if($c){exit $c}}










