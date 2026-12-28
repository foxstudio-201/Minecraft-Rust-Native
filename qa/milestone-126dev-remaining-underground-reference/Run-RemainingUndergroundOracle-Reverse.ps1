param([string]$Dir)
$ErrorActionPreference='Stop'; Set-Location $Dir
$java='C:\Users\user\AppData\Local\XyoLauncher\shared\runtime\java-runtime-epsilon\25.0.5.1-1\bin\java.exe'
try { foreach($n in @('ocean','badlands','mountain','mangrove','lush','mangrove-disk')){
 $a=Get-Content "$Dir\run-$n.args"
 $a=$a -replace "source-underground-$n-forward.tsv","source-underground-$n-reverse.tsv" -replace "world-$n-forward-retry","world-$n-reverse" -replace "world-$n-forward","world-$n-reverse" -replace '^forward$','reverse'
 $af=Join-Path $Dir "run-$n-reverse.args";$a|Set-Content $af -Encoding utf8
 $p=Start-Process -FilePath $java -ArgumentList ('"@'+$af+'"') -WorkingDirectory $Dir -WindowStyle Hidden -RedirectStandardOutput "$Dir\$n-reverse-stdout.log" -RedirectStandardError "$Dir\$n-reverse-stderr.log" -PassThru
 try{$p.PriorityClass='BelowNormal'}catch{}
 if(!$p.WaitForExit(300000)){throw "Oracle $n timeout"}
 if($p.ExitCode){Get-Content "$Dir\$n-reverse-stderr.log";throw "Oracle $n exit $($p.ExitCode)"}
 if(!(Test-Path "$Dir\source-underground-$n-reverse.tsv")){throw "Output missing"}
 "$n PASS"|Add-Content "$Dir\remaining-oracle-reverse-progress.log"
 }; 'PASS'|Set-Content "$Dir\remaining-oracle-reverse-exit.txt"
}catch{$_|Out-String|Set-Content "$Dir\remaining-oracle-reverse-exit.txt";exit 1}
