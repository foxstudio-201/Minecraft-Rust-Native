& pwsh -NoProfile -File 'D:\dev\26.4.1 Rust\qa\milestone-176dev-leaf-visual-reference\Merge-SourceOverlay-V6.ps1' -Previous 'milestone-190dev-placed-moss-patch-reference' -Next 'milestone-191dev-moss-region-rng-reference' -BaseRun placed-run -FixRun visual-mean-padded-camera-run -StageRun direct-run -DestinationRun visual-mean-padded-camera-run
exit $LASTEXITCODE
