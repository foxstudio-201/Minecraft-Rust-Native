$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust'
$q=(Resolve-Path 'qa\milestone-133dev-springs-reference').Path
$java='C:\Users\user\AppData\Local\XyoLauncher\shared\runtime\java-runtime-epsilon\25.0.5.1-1\bin\java.exe'
$cp=(Get-Content "$q\compile-springs.args")[2]
foreach($r in @(@('grove-east',825,-411),@('grove-center',0,-411))){
 foreach($o in 'forward','reverse'){
  $n="$($r[0])-$o";$out="$q\source-springs-$n.tsv";$world="$q\world-$n";if(Test-Path $out){throw "Output exists"}
  $arg="$q\run-$n.args";@('-Xmx1100m','-cp',$cp,'SpringStageOracle',('"'+$out.Replace('\','/')+'"'),('"'+$world.Replace('\','/')+'"'),$o,[string]$r[1],[string]$r[2])|Set-Content $arg -Encoding utf8
  & $java "@$arg" 1> "$q\$n-stdout.log" 2> "$q\$n-stderr.log";if($LASTEXITCODE){throw "Oracle failed $n"}
  $rows=Get-Content $out; "$n RNG=$(@($rows|Where-Object {$_ -match '^R\s'}).Count) SCHEDULE=$(@($rows|Where-Object {$_ -match '^S\s'}).Count) FROZEN=$(@($rows|Where-Object {$_ -match '^R\s-?\d+\s-?\d+\s2\s'}).Count)"|Add-Content "$q\spring-progress.log"
 }
}
'PASS'|Set-Content "$q\spring-grove-exit.txt"


