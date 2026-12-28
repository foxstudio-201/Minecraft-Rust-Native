$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust';$q=$PSScriptRoot
$pairs=@(
 @('milestone-165dev-oak-sapling-reference','milestone-166dev-sapling-random-light-reference','visual-mean-padded-run'),
 @('milestone-166dev-sapling-random-light-reference','milestone-167dev-birch-tree-reference','visual-mean-padded-run'),
 @('milestone-167dev-birch-tree-reference','milestone-168dev-birch-sapling-reference','visual-mip-final-run'),
 @('milestone-168dev-birch-sapling-reference','milestone-169dev-fallen-birch-reference','visual-mip-final-run'),
 @('milestone-169dev-fallen-birch-reference','milestone-170dev-birch-worldgen-reference','visual-mip-final-run'),
 @('milestone-170dev-birch-worldgen-reference','milestone-171dev-spruce-pine-reference','visual-mip-final-run'),
 @('milestone-171dev-spruce-pine-reference','milestone-172dev-mega-spruce-pine-reference','visual-mip-final-run'),
 @('milestone-172dev-mega-spruce-pine-reference','milestone-173dev-fallen-spruce-reference','visual-mip-final-run'),
 @('milestone-173dev-fallen-spruce-reference','milestone-174dev-farmland-neighbor-reference','visual-mip-final-run'),
 @('milestone-174dev-farmland-neighbor-reference','milestone-175dev-spruce-worldgen-reference','visual-mip-final-run'),
 @('milestone-175dev-spruce-worldgen-reference','milestone-177dev-windswept-tree-reference','visual-mip-final-run')
)
foreach($p in $pairs){$dest="qa\$($p[1])\visual-mean-padded-camera-run";$marker="qa\$($p[1])\private-padded-camera-overlay-check-exit.txt";if(Test-Path $dest){if(!(Test-Path $marker) -or (Get-Content $marker).Trim() -ne '0'){throw "Existing unfinished stage $($p[1])"};continue};& pwsh -NoProfile -File "$q\Merge-SourceOverlay-V6.ps1" -Previous $p[0] -Next $p[1] -BaseRun $p[2] -FixRun visual-mean-padded-camera-run -StageRun $p[2] -DestinationRun visual-mean-padded-camera-run;if($LASTEXITCODE){throw "Overlay HOLD $($p[1])"};"PASS $($p[1])"}
