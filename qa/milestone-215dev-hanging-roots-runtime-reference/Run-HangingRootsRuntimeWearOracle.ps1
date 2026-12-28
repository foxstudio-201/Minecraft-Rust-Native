$ErrorActionPreference='Stop';Set-Location $PSScriptRoot;$j='C:\Users\user\AppData\Local\XyoLauncher\shared\runtime\java-runtime-epsilon\25.0.5.1-1\bin';& "$j\javac.exe" '@compile.args' *> source-wear-compile.log;if($LASTEXITCODE){$LASTEXITCODE|Set-Content source-wear-exit.txt;exit 1};& "$j\java.exe" '@run-wear.args' *> source-wear-run.log;$LASTEXITCODE|Set-Content source-wear-exit.txt;exit $LASTEXITCODE



