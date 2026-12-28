$ErrorActionPreference='Stop';$r='D:\dev\26.4.1 Rust';$q="$r\qa\milestone-171dev-spruce-pine-reference"
try{if((Get-Content "$q\private-spruce-runtime-full-exit.txt" -Raw).Trim()-ne'0'-or(Get-Content "$q\private-spruce-runtime-full-stdout.log" -Raw)-notmatch'238 passed; 0 failed'){throw 'Prior gameplay full test missing'}
 & pwsh -NoProfile -File "$q\Run-SpruceRuntimeBuild.ps1" 1>"$q\private-spruce-runtime-build-stdout.log" 2>"$q\private-spruce-runtime-build-stderr.log";if($LASTEXITCODE){throw 'Proof-only rebuild failed'}
 $deadline=(Get-Date).AddHours(3);while(Get-Process xyocraft2641,AshenWilds,Elosium -EA 0){if((Get-Date)-gt$deadline){throw 'GPU wait timeout, no user process stopped'};Start-Sleep 5}
 & pwsh -NoProfile -File "$q\Run-SprucePinePrivateFocusedV2.ps1";if($LASTEXITCODE){throw 'Private GPU V2 failed'};'PASS'|Set-Content "$q\private-spruce-runtime-focused-gpu-exit.txt"
}catch{$_|Out-String|Set-Content "$q\private-spruce-runtime-pipeline-error.txt";exit 1}