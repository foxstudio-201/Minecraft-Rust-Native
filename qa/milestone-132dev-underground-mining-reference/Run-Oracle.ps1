param([string]$Dir,[string]$CP)
$ErrorActionPreference='Stop';Set-Location $Dir
$java='C:\Users\user\AppData\Local\XyoLauncher\shared\runtime\java-runtime-epsilon\25.0.5.1-1\bin\java.exe';$jar='C:\Users\user\AppData\Local\XyoLauncher\shared\versions\26.4.1\26.4.1.jar'
foreach($n in @('UndergroundMiningOracle','UndergroundFlatOracle','UndergroundFlatQuadOracle','UndergroundFlatClusterOracle')){
  $out=Join-Path $Dir ($n+'.tsv')
  $input=if($n -in @('UndergroundMiningOracle','UndergroundFlatClusterOracle')){Join-Path $Dir ("world-"+$n)}else{$jar}
  $a=@('-Xmx800m','-cp',('"{0}"' -f $CP),$n,('"{0}"' -f $input.Replace('\','/')),('"{0}"' -f $out.Replace('\','/')))
  $af=Join-Path $Dir "run-$n.args";$a|Set-Content $af -Encoding utf8
  $p=Start-Process $java -ArgumentList ('"@'+$af+'"') -WorkingDirectory $Dir -WindowStyle Hidden -RedirectStandardOutput "$Dir\$n-stdout.log" -RedirectStandardError "$Dir\$n-stderr.log" -PassThru
  try{$p.PriorityClass='BelowNormal'}catch{};if(!$p.WaitForExit(240000)){throw "$n timeout"};if($p.ExitCode){throw "$n exit $($p.ExitCode)"}
  "$n PASS"|Add-Content "$Dir\oracle-progress.txt"
}
'PASS'|Set-Content "$Dir\oracle-exit.txt"
