$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust'
$q='qa\milestone-134dev-ice-decoration-reference';$stage='target\stage-04\release\source-data'
$files=@(@('profiles\states.tsv','light-2641\states.tsv','36337765F8447159F9468B3DB6720A67B8198657070D48B2273866648C9324CE'),@('profiles\ao-states.tsv','light-2641\ao-states.tsv','3D3ADD1B15F43FD49EBA175D544225641E44F6FB93D31D53D078F450453617D5'),@('profiles\source-weather-height-states.tsv','weather-2641\source-weather-height-states.tsv','4A338FAB55619800B6940A2F73276DA22C541790A0BBA18B3178D06C6F006A61'),@('source-ice-decor-shapes.tsv','ice-decor-2641\source-ice-decor-shapes.tsv','FB37699A5AADAD3A1688A4BF7C481F64663133FE8CA50C7170B7C1C48C2E9F81'))
if(!(Test-Path tools\git-checkpoint\queue\13.0-dev)){throw 'Previous snapshot missing'}
foreach($f in $files){$a="$q\$($f[0])";$b="$stage\$($f[1])";if((Get-FileHash $a).Hash -ne $f[2]){throw 'Metadata mismatch'};New-Item -ItemType Directory -Path (Split-Path $b) -Force|Out-Null;Copy-Item -LiteralPath $a -Destination $b -Force;if((Get-FileHash $b).Hash -ne $f[2]){throw 'Stage metadata hash mismatch'}}
'PASS'

