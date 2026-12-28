$ErrorActionPreference='Stop';$r='D:\dev\26.4.1 Rust';$q=$PSScriptRoot;$prev="$r\qa\milestone-165dev-oak-sapling-reference\private-wide-item-extended-actual-exit.txt";$deadline=(Get-Date).AddHours(4)
foreach($f in $prev,"$q\private-wide-item-build-hash.txt"){while(!(Test-Path $f)){if((Get-Date)-gt $deadline){throw "Wait timeout $f"};Start-Sleep 15}}
if((Get-Content $prev).Trim() -ne '0' -or (Get-Content "$q\private-wide-item-build-exit.txt").Trim() -ne '0'){throw 'Prior or build failed'}
$sha=(Get-Content "$q\private-wide-item-build-hash.txt").Trim();if((Get-FileHash "$r\target\sapling-random-wide-item-private\release\xyocraft2641.exe").Hash -ne $sha){throw 'Candidate hash mismatch'}
foreach($phase in @(@{n='random';s='Run-SaplingRandomWideItemFocused.ps1'},@{n='light';s='Run-SaplingRandomWideItemLight.ps1'},@{n='extended';s='Run-SaplingRandomWideItemExtended.ps1'})){while(Get-Process xyocraft2641 -EA SilentlyContinue){if((Get-Date)-gt $deadline){throw 'Other game running'};Start-Sleep 15};& pwsh -NoProfile -File "$r\tools\cleanup-completed\Ensure-BuildSpace.ps1" -Phase "16.1-wide-item-$($phase.n)";if($LASTEXITCODE){exit 1};& pwsh -NoProfile -File "$q\$($phase.s)" *> "$q\private-wide-item-$($phase.n)-actual.log";$c=$LASTEXITCODE;$c|Set-Content "$q\private-wide-item-$($phase.n)-actual-exit.txt";if($c){exit $c}}


