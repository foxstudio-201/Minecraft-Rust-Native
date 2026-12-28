$ErrorActionPreference='Stop';$q=$PSScriptRoot;$deadline=(Get-Date).AddHours(1)
foreach($file in 'private-noise-flower-placed-exit.txt','source-combined-pass.txt'){while(!(Test-Path "$q\$file")){if((Get-Date)-gt $deadline){throw "Wait $file timeout"};Start-Sleep 10};$v=(Get-Content "$q\$file").Trim();if($v -notin '0','PASS'){throw "$file failed"}}
& pwsh -NoProfile -File "$q\Run-NativeNoiseFlowersCombined.ps1" *> "$q\private-noise-flower-combined.log";exit $LASTEXITCODE
