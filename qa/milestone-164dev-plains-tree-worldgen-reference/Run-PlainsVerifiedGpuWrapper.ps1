$ErrorActionPreference='Stop';$r='D:\dev\26.4.1 Rust';$q=$PSScriptRoot;$prior="$r\qa\milestone-163dev-beehive-oak-reference\private-final-verified-extended-actual-exit.txt";$deadline=(Get-Date).AddHours(2)
while(!(Test-Path $prior)){if((Get-Date)-gt $deadline){throw 'Prior GPU timeout'};Start-Sleep 15}
if((Get-Content $prior).Trim() -ne '0'){throw 'Prior extended failed, hold new GPU'}
while(Get-Process xyocraft2641 -EA SilentlyContinue){if((Get-Date)-gt $deadline){throw 'Other game active'};Start-Sleep 15}
if((Get-Content "$q\private-verified-build-exit.txt").Trim() -ne '0'){throw 'Build failed'}
$sha=(Get-Content "$q\private-verified-build-hash.txt").Trim();if((Get-FileHash "$r\target\plains-tree-visual-verified-private\release\xyocraft2641.exe").Hash -ne $sha){throw 'Candidate hash mismatch'}
& pwsh -NoProfile -File "$r\tools\cleanup-completed\Ensure-BuildSpace.ps1" -Phase '15.9-verified-natural-tree';if($LASTEXITCODE){exit 1}
& pwsh -NoProfile -File "$q\Run-PlainsVerifiedFocused.ps1" *> "$q\private-verified-plains-actual.log";$c=$LASTEXITCODE;$c|Set-Content "$q\private-verified-plains-actual-exit.txt";exit $c
