$ErrorActionPreference='Stop';Set-Location $PSScriptRoot;$j='C:\Users\user\AppData\Local\XyoLauncher\shared\runtime\java-runtime-epsilon\25.0.5.1-1\bin';& "$j\javac.exe" '@placement-compile.args' *> placement-compile.log;if($LASTEXITCODE){exit 1};& "$j\java.exe" '@placement-run.args' *> placement-run.log;$LASTEXITCODE|Set-Content placement-exit.txt;exit $LASTEXITCODE

