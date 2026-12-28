$ErrorActionPreference='Stop';$r='D:\dev\26.4.1 Rust';$q="$r\qa\milestone-162dev-fallen-oak-reference"
& pwsh -NoProfile -File "$r\tools\cleanup-completed\Ensure-BuildSpace.ps1" -Phase '15.7-legacy-extended-moody';if($LASTEXITCODE){exit 1}
if(Get-Process xyocraft2641 -EA SilentlyContinue){throw 'GPU in use'}
& pwsh -NoProfile -File "$q\Run-FallenMipFinalExtendedMoody.ps1" *> "$q\private-mip-final-extended-v2-actual.log";$c=$LASTEXITCODE;$c|Set-Content "$q\private-mip-final-extended-v2-actual-exit.txt";exit $c