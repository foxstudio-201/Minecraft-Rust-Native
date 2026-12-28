$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust';$q=$PSScriptRoot
$pairs=@(
@('milestone-177dev-windswept-tree-reference','milestone-178dev-flower-forest-tree-reference','natural-extended-run','natural-run'),
@('milestone-178dev-flower-forest-tree-reference','milestone-179dev-forest-flower-reference','natural-run','runtime-run'),
@('milestone-179dev-forest-flower-reference','milestone-180dev-forest-flower-worldgen-reference','runtime-run','natural-run'),
@('milestone-180dev-forest-flower-worldgen-reference','milestone-182dev-single-flower-reference','natural-run','runtime-run'),
@('milestone-182dev-single-flower-reference','milestone-183dev-noise-flower-worldgen-reference','runtime-run','natural-run'),
@('milestone-183dev-noise-flower-worldgen-reference','milestone-184dev-moss-block-reference','natural-run','runtime-run'),
@('milestone-184dev-moss-block-reference','milestone-185dev-moss-vegetation-reference','runtime-run','runtime-run'),
@('milestone-185dev-moss-vegetation-reference','milestone-186dev-pale-moss-carpet-reference','runtime-run','runtime-run')
)
foreach($p in $pairs){$dest="qa\$($p[1])\visual-mean-padded-camera-run";$marker="qa\$($p[1])\private-padded-camera-overlay-check-exit.txt";if(Test-Path $dest){if(!(Test-Path $marker) -or (Get-Content $marker).Trim() -ne '0'){throw "Existing unfinished stage $($p[1])"};continue};& pwsh -NoProfile -File "$q\Merge-SourceOverlay-V6.ps1" -Previous $p[0] -Next $p[1] -BaseRun $p[2] -FixRun visual-mean-padded-camera-run -StageRun $p[3] -DestinationRun visual-mean-padded-camera-run;if($LASTEXITCODE){throw "Overlay HOLD $($p[1])"};"PASS $($p[1])"}
