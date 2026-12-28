$ErrorActionPreference='Stop';Set-Location $PSScriptRoot;$j='C:\Users\user\AppData\Local\XyoLauncher\shared\runtime\java-runtime-epsilon\25.0.5.1-1\bin';& "$j\javac.exe" '@compile.args' *> source-offset-compile.log;if($LASTEXITCODE){$LASTEXITCODE|Set-Content source-offset-exit.txt;exit 1};& "$j\java.exe" '@run-offset.args' *> source-offset-run.log;$LASTEXITCODE|Set-Content source-offset-exit.txt;exit $LASTEXITCODE


