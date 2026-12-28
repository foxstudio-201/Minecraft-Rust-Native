$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust';$q=$PSScriptRoot
$pairs=@(
@('milestone-186dev-pale-moss-carpet-reference','milestone-187dev-moss-bonemeal-reference','runtime-run','runtime-run'),
@('milestone-187dev-moss-bonemeal-reference','milestone-188dev-pale-carpet-bonemeal-reference','runtime-run','runtime-run'),
@('milestone-188dev-pale-carpet-bonemeal-reference','milestone-189dev-natural-moss-patch-reference','runtime-run','direct-run'),
@('milestone-189dev-natural-moss-patch-reference','milestone-190dev-placed-moss-patch-reference','direct-run','placed-run')
)
foreach($p in $pairs){$dest="qa\$($p[1])\visual-mean-padded-camera-run";$marker="qa\$($p[1])\private-padded-camera-overlay-check-exit.txt";if(Test-Path $dest){if(!(Test-Path $marker) -or (Get-Content $marker).Trim() -ne '0'){throw "Existing unfinished stage $($p[1])"};continue};& pwsh -NoProfile -File "$q\Merge-SourceOverlay-V6.ps1" -Previous $p[0] -Next $p[1] -BaseRun $p[2] -FixRun visual-mean-padded-camera-run -StageRun $p[3] -DestinationRun visual-mean-padded-camera-run;if($LASTEXITCODE){throw "Overlay HOLD $($p[1])"};"PASS $($p[1])"}

