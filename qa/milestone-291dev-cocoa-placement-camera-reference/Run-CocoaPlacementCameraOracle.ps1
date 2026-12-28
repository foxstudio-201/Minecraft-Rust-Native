$ErrorActionPreference='Stop';Set-Location $PSScriptRoot;$java='C:\Users\user\AppData\Local\XyoLauncher\shared\runtime\java-runtime-epsilon\25.0.5.1-1\bin';& "$java\javac.exe" '@cocoa-compile.args' *> compile.log;if($LASTEXITCODE){throw 'Compile'};& "$java\java.exe" '@cocoa-run.args' *> run.log;$c=$LASTEXITCODE;$c|Set-Content source-exit.txt;exit $c

