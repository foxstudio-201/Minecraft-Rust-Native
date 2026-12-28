$ErrorActionPreference='Stop';Set-Location $PSScriptRoot;$j='C:\Users\user\AppData\Local\XyoLauncher\shared\runtime\java-runtime-epsilon\25.0.5.1-1\bin';& "$j\javac.exe" '@combined-compile.args' *> combined-compile.log;if($LASTEXITCODE){$LASTEXITCODE|Set-Content combined-exit.txt;exit 1}
foreach($c in 'lush','lush-south','pale','pale-west','plains','birch-river','flower'){foreach($o in 'forward','reverse'){& "$j\java.exe" "@run-$c-$o.args" *> "combined-$c-$o.log";$e=$LASTEXITCODE;$e|Set-Content "combined-$c-$o-exit.txt";if($e){exit $e}}};0|Set-Content combined-exit.txt


