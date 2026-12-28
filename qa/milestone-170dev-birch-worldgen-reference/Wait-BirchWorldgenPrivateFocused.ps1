$ErrorActionPreference='Stop';$r='D:\dev\26.4.1 Rust';$q="$r\qa\milestone-170dev-birch-worldgen-reference";$deadline=(Get-Date).AddMinutes(180)
try{while(!(Test-Path "$q\private-birch-worldgen-build-exit.txt")){if((Get-Date)-gt $deadline){throw 'Build wait timeout'};if(Test-Path "$q\private-birch-worldgen-full-exit.txt"){if((Get-Content "$q\private-birch-worldgen-full-exit.txt" -Raw).Trim() -ne '0'){throw 'Full test failed'}};Start-Sleep 10};if((Get-Content "$q\private-birch-worldgen-build-exit.txt" -Raw).Trim() -ne '0'){throw 'Private build failed'}
while(Get-Process xyocraft2641,AshenWilds,Elosium -EA SilentlyContinue){if((Get-Date)-gt $deadline){throw 'Wait for free GPU timeout; no user process interrupted'};Start-Sleep 5}
& pwsh -NoProfile -File "$q\Run-BirchWorldgenPrivateFocused.ps1";if($LASTEXITCODE){throw 'Private GPU verification failed'};'PASS'|Set-Content "$q\private-birch-worldgen-focused-exit.txt"
}catch{$_|Out-String|Set-Content "$q\private-birch-worldgen-focused-error.txt";exit 1}

