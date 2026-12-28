$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust'
$q=(Resolve-Path 'qa\milestone-133dev-springs-reference').Path
$java='C:\Users\user\AppData\Local\XyoLauncher\shared\runtime\java-runtime-epsilon\25.0.5.1-1\bin\java.exe'
$cp=(Get-Content "$q\compile-springs.args")[2]
if(-not $cp.Contains('26.4.1.jar')){throw 'No reference JAR'}
foreach($r in @(@('ocean',0,0),@('mountain',64,176),@('lush',444,212),@('ice',-512,-88))){
 foreach($o in 'forward','reverse'){
  $n="$($r[0])-$o";$out="$q\source-springs-$n.tsv"; $world="$q\world-$n"
  if(Test-Path $out){throw "Already exists $out"}
  $arg="$q\run-$n.args"
  @('-Xmx1100m','-cp',$cp,'SpringStageOracle',('"'+$out.Replace('\','/')+'"'),('"'+$world.Replace('\','/')+'"'),$o,[string]$r[1],[string]$r[2])|Set-Content $arg -Encoding utf8
  & $java "@$arg" 1> "$q\$n-stdout.log" 2> "$q\$n-stderr.log"
  if($LASTEXITCODE){throw "Source oracle failed $n"}
  $rows=Get-Content $out
  "$n RNG=$(@($rows|Where-Object {$_ -match '^R\s'}).Count) SCHEDULE=$(@($rows|Where-Object {$_ -match '^S\s'}).Count)"|Add-Content "$q\spring-progress.log"
 }
}
'PASS'|Set-Content "$q\spring-exit.txt"

