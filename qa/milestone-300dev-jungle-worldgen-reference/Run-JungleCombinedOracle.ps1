$ErrorActionPreference='Stop';Set-Location $PSScriptRoot;$j='C:\Users\user\AppData\Local\XyoLauncher\shared\runtime\java-runtime-epsilon\25.0.5.1-1\bin'
& "$j\javac.exe" '@combined-compile.args' *> combined-compile.log;if($LASTEXITCODE){$LASTEXITCODE|Set-Content combined-exit.txt;exit 1}
foreach($n in Get-Content positive-names.txt){foreach($order in 'forward','reverse'){& "$j\java.exe" "@run-$n-$order.args" *> "combined-$n-$order.log";$e=$LASTEXITCODE;$e|Set-Content "combined-$n-$order-exit.txt";if($e){exit $e}}}
0|Set-Content combined-exit.txt

