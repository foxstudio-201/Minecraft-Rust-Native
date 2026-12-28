$ErrorActionPreference='Stop';$q=$PSScriptRoot;$prior='D:\dev\26.4.1 Rust\qa\milestone-184dev-moss-block-reference\private-moss-native-v4-exit.txt';$deadline=(Get-Date).AddHours(1)
while(!(Test-Path $prior)){if((Get-Date)-gt $deadline){throw 'Prior moss QA timeout'};Start-Sleep 10}
if((Get-Content $prior).Trim() -ne '0'){throw 'Prior moss QA not accepted'}
& pwsh -NoProfile -File "$q\Run-NativeMossVegetationV2.ps1" *> "$q\private-moss-vegetation-native-v2.log";exit $LASTEXITCODE

