param([string]$Java,[string]$Classpath,[string]$Dir)
$ErrorActionPreference='Stop';Set-Location $Dir
try{
 foreach($r in @(@('ocean',0,0),@('badlands',88,146),@('mountain',64,176),@('mangrove',508,463),@('lush',444,212))){
    $name=$r[0];$path=Join-Path $Dir "source-underground-$name-forward.tsv";$world=Join-Path $Dir "world-$name-forward-retry";$args="-Xmx1100m`n-cp`n`"$($Classpath.Replace('\','/'))`"`nRemainingUndergroundOracle`n`"$($path.Replace('\','/'))`"`n`"$($world.Replace('\','/'))`"`nforward`n$($r[1])`n$($r[2])";$af=Join-Path $Dir "run-$name.args";$args|Set-Content $af -Encoding utf8
    $p=Start-Process -FilePath $Java -ArgumentList ('"@'+$af+'"') -WorkingDirectory $Dir -WindowStyle Hidden -RedirectStandardOutput "$Dir\$name-stdout.log" -RedirectStandardError "$Dir\$name-stderr.log" -PassThru;try{$p.PriorityClass='BelowNormal'}catch{};if(!$p.WaitForExit(300000)){throw "Source oracle $name timeout"};if($p.ExitCode){Get-Content "$Dir\$name-stderr.log";throw "Source oracle $name exit $($p.ExitCode)"};if(!(Test-Path $path)){throw "Source oracle $name missing output"};"$name PASS"|Add-Content "$Dir\remaining-oracle-retry-progress.log"
 }
 'PASS'|Set-Content "$Dir\remaining-oracle-retry-exit.txt"
}catch{$_|Out-String|Set-Content "$Dir\remaining-oracle-retry-exit.txt";exit 1}

