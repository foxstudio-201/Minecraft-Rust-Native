$ErrorActionPreference='Stop';$r='D:\dev\26.4.1 Rust';$q=$PSScriptRoot;$prev="$r\qa\milestone-402dev-moss-harvest-rebase\private-rebase-extended-actual-exit.txt";$deadline=(Get-Date).AddHours(12)
foreach($f in $prev,"$q\private-rebase-build-hash.txt"){while(!(Test-Path $f)){if((Get-Date)-gt $deadline){throw "Wait timeout $f"};Start-Sleep 15}}
if((Get-Content $prev).Trim() -ne '0' -or (Get-Content "$q\private-rebase-build-exit.txt").Trim() -ne '0'){throw 'Prior or build failed'}
$sha=(Get-Content "$q\private-rebase-build-hash.txt").Trim();if((Get-FileHash "$r\target\moss-vegetation-rebase-private\release\xyocraft2641.exe").Hash -ne $sha){throw 'Candidate hash mismatch'}
$priorHand="$r\qa\milestone-417dev-original-all-held-material-actual\native-hand-source-comparison-exit.txt";while(!(Test-Path $priorHand)){if((Get-Date)-gt $deadline){throw "Private GPU queue wait"};Start-Sleep 15};if((gc $priorHand -Raw).Trim() -ne "0"){throw "Previous private GPU fixture unresolved"};
$full="$q\private-rebase-full-exit.txt";while(!(Test-Path $full)){if((Get-Date)-gt $deadline){throw 'Corrected full timeout'};Start-Sleep 15};if((Get-Content $full -Raw).Trim() -ne '0' -or (Get-Content "$q\private-rebase-full.log" -Raw) -notmatch 'source_creative_actual_click_all_catalog_ids=\d+' -or (Get-Content "$q\private-rebase-full.log" -Raw) -notmatch '283 passed; 0 failed'){throw 'Actual catalog regression missing'}
while(!(Test-Path "$q\native-installed-preflight-exit.txt")){if((Get-Date)-gt $deadline){throw "Installed preflight wait timeout"};Start-Sleep 15};if((gc "$q\native-installed-preflight-exit.txt" -Raw).Trim() -ne "0"){throw "Shared installed preflight missing"};foreach($phase in @(@{n='moss-vegetation';s='Run-RebaseFocused.ps1'},@{n='light';s='Run-RebaseLight.ps1'},@{n='extended';s='Run-RebaseExtended.ps1'})){while(Get-Process xyocraft2641,AshenWilds -EA SilentlyContinue){if((Get-Date)-gt $deadline){throw 'Other game running'};Start-Sleep 15};& pwsh -NoProfile -File "$r\tools\cleanup-completed\Ensure-BuildSpace.ps1" -Phase "17.8-rebase-$($phase.n)";if($LASTEXITCODE){exit 1};& pwsh -NoProfile -File "$q\$($phase.s)" *> "$q\private-rebase-$($phase.n)-actual.log";$c=$LASTEXITCODE;$c|Set-Content "$q\private-rebase-$($phase.n)-actual-exit.txt";if($c){exit $c}}












