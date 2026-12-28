$ErrorActionPreference='Stop';Set-Location $PSScriptRoot;$j='C:\Users\user\AppData\Local\XyoLauncher\shared\runtime\java-runtime-epsilon\25.0.5.1-1\bin';& "$j\javac.exe" '@compile.args' *> compile.log;if($LASTEXITCODE){$LASTEXITCODE|Set-Content source-v3-exit.txt;exit 1};& "$j\java.exe" '@run-v3.args' *> run-v3.log;$LASTEXITCODE|Set-Content source-v3-exit.txt


