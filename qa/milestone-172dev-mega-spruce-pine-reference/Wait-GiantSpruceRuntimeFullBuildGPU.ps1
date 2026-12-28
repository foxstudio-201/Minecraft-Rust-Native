$ErrorActionPreference='Stop';$r='D:\dev\26.4.1 Rust';$q="$r\qa\milestone-172dev-mega-spruce-pine-reference";$prior="$r\qa\milestone-171dev-spruce-pine-reference";$deadline=(Get-Date).AddMinutes(240)
try{
 while(!(Test-Path "$prior\private-spruce-runtime-full-exit.txt")){if((Get-Date)-gt$deadline){throw 'Prior full wait timeout'};Start-Sleep 12}
 if((Get-Content "$prior\private-spruce-runtime-full-exit.txt" -Raw).Trim()-ne'0'){throw 'Prior full test failed; source reconciliation required'}
 & pwsh -NoProfile -File "$q\Run-GiantSpruceRuntimeFull.ps1" 1>"$q\private-giant-spruce-runtime-full-stdout.log" 2>"$q\private-giant-spruce-runtime-full-stderr.log";if($LASTEXITCODE){throw 'Giant spruce full regression failed'}
 & pwsh -NoProfile -File "$q\Run-GiantSpruceRuntimeBuild.ps1" 1>"$q\private-giant-spruce-runtime-build-stdout.log" 2>"$q\private-giant-spruce-runtime-build-stderr.log";if($LASTEXITCODE){throw 'Giant spruce build failed'}
 while(!(Test-Path "$prior\private-spruce-runtime-focused-gpu-exit.txt")){if((Get-Date)-gt$deadline){throw 'Prior GPU wait timeout'};if(Test-Path "$prior\private-spruce-runtime-pipeline-error.txt"){throw 'Prior GPU failed'};Start-Sleep 10}
 if((Get-Content "$prior\private-spruce-runtime-focused-gpu-exit.txt" -Raw).Trim()-ne'PASS'){throw 'Prior GPU not verified'}
 while(Get-Process xyocraft2641,AshenWilds,Elosium -EA 0){if((Get-Date)-gt$deadline){throw 'No free GPU; user processes preserved'};Start-Sleep 5}
 & pwsh -NoProfile -File "$q\Run-GiantSprucePrivateFocused.ps1";if($LASTEXITCODE){throw 'Giant spruce GPU failed'};'PASS'|Set-Content "$q\private-giant-spruce-runtime-focused-gpu-exit.txt"
}catch{$_|Out-String|Set-Content "$q\private-giant-spruce-runtime-pipeline-error.txt";exit 1}