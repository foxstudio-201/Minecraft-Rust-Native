$ErrorActionPreference='Stop';$q=$PSScriptRoot
& pwsh -NoProfile -File "$q\Run-SpruceWorldgenSingleCountFull.ps1" *> "$q\private-single-count-full.log"
if((Get-Content "$q\private-single-count-full-exit.txt" -Raw).Trim() -ne '0'){throw 'Full test failed'}
