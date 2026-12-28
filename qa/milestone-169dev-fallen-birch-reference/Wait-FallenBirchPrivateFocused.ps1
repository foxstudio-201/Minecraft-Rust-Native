$ErrorActionPreference='Stop';$r='D:\dev\26.4.1 Rust';$q="$r\qa\milestone-169dev-fallen-birch-reference";$deadline=(Get-Date).AddMinutes(180)
try{while(!(Test-Path "$q\private-fallen-birch-build-exit.txt")){if((Get-Date)-gt $deadline){throw 'Build wait timeout'};if(Test-Path "$q\private-fallen-birch-full-exit.txt"){if((Get-Content "$q\private-fallen-birch-full-exit.txt" -Raw).Trim() -ne '0'){throw 'Full test failed'}};Start-Sleep 10};if((Get-Content "$q\private-fallen-birch-build-exit.txt" -Raw).Trim() -ne '0'){throw 'Private build failed'}
while(Get-Process xyocraft2641,AshenWilds,Elosium -EA SilentlyContinue){if((Get-Date)-gt $deadline){throw 'Wait for free GPU timeout; no user process interrupted'};Start-Sleep 5}
& pwsh -NoProfile -File "$q\Run-FallenBirchPrivateFocused.ps1";if($LASTEXITCODE){throw 'Private GPU verification failed'};'PASS'|Set-Content "$q\private-fallen-birch-focused-exit.txt"
}catch{$_|Out-String|Set-Content "$q\private-fallen-birch-focused-error.txt";exit 1}
