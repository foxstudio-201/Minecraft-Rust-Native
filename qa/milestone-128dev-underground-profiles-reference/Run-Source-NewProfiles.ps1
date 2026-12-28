param([string]$Java,[string]$CP,[string]$Dir)
$ErrorActionPreference='Stop';Set-Location $Dir
try{
 $rows=@(@('light','RuntimeLightProfilesOracle',@($Dir)),@('ao','AoReference',@($Dir,"$Dir\states.tsv")),@('weather','WeatherHeightOracle',@("$Dir\source-weather-height-states.tsv","$Dir\world-weather-bound")))
 foreach($row in $rows){$name=$row[0];$a="-Xmx768m`n-cp`n`"$($CP.Replace('\','/'))`"`n$($row[1])";foreach($p in $row[2]){$a+="`n`"$($p.Replace('\','/'))`""};$f="$Dir\run-$name.args";$a|Set-Content $f -Encoding utf8;$p=Start-Process -FilePath $Java -ArgumentList ('"@'+$f+'"') -WorkingDirectory $Dir -WindowStyle Hidden -RedirectStandardOutput "$Dir\$name-stdout.log" -RedirectStandardError "$Dir\$name-stderr.log" -PassThru;try{$p.PriorityClass='BelowNormal'}catch{};if(!$p.WaitForExit(120000)){throw "Source profile $name timeout"};if($p.ExitCode){Get-Content "$Dir\$name-stderr.log";throw "Source profile $name exit $($p.ExitCode)"};}
 if((Get-Content "$Dir\states.tsv").Count -ne 301 -or (Get-Content "$Dir\ao-states.tsv").Count -ne 301 -or (Get-Content "$Dir\source-weather-height-states.tsv").Count -ne 301){throw 'Wrong new source state count'}
 Get-FileHash "$Dir\states.tsv","$Dir\ao-states.tsv","$Dir\source-weather-height-states.tsv"|Format-Table|Out-String|Set-Content "$Dir\profile-hashes.txt";'PASS'|Set-Content "$Dir\source-profile-exit.txt"
}catch{$_|Out-String|Set-Content "$Dir\source-profile-exit.txt";exit 1}
