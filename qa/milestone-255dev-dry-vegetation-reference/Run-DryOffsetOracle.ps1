$ErrorActionPreference='Stop';Set-Location $PSScriptRoot;$j='C:\Users\user\AppData\Local\XyoLauncher\shared\runtime\java-runtime-epsilon\25.0.5.1-1\bin'
& "$j\javac.exe" '@compile-offset.args' *> compile-offset.log;if($LASTEXITCODE){$LASTEXITCODE|Set-Content source-offset-exit.txt;exit 1}
& "$j\java.exe" '@run-offset.args' *> run-offset.log;$LASTEXITCODE|Set-Content source-offset-exit.txt
