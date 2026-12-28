$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust\qa\milestone-134dev-ice-decoration-reference'
$q=(Get-Location).Path.Replace('\','/');$cp=(Get-Content compile-ice.args)[3];$java='C:\Users\user\AppData\Local\XyoLauncher\shared\runtime\java-runtime-epsilon\25.0.5.1-1\bin\java.exe'
foreach($r in @(@('ice-east',317,-345),@('ice-west',-32,-120),@('ice-mid',-159,-27))){
 foreach($o in 'forward','reverse'){
  $n="$($r[0])-$o";$out="$q/source-ice-decor-$n.tsv";if(Test-Path $out){throw 'Output exists'}
  @('-Xmx1100m','-cp',$cp,'IceDecorOracle',('"'+$out+'"'),('"'+$q+'/world-'+$n+'"'),$o,[string]$r[1],[string]$r[2])|Set-Content "run-$n.args" -Encoding utf8
  & $java "@run-$n.args" 1> "$n-stdout.log" 2> "$n-stderr.log";if($LASTEXITCODE){throw "Oracle failed $n"}
  $rows=Get-Content $out
  "$n calls=$(@($rows|Where-Object{$_ -match '^I\s'}).Count) success=$(@($rows|Where-Object{$_ -match '^I\s.*true'}).Count) snow=$(@($rows|Where-Object{$_ -match 'Block\{minecraft:snow\}'}).Count) crystal=$(@($rows|Where-Object{$_ -match 'Block\{minecraft:ice_crystal\}'}).Count)"|Add-Content progress.log
 }
}
'PASS'|Set-Content exit.txt


