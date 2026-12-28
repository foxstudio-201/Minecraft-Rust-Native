$ErrorActionPreference='Stop';Set-Location $PSScriptRoot;$j='C:\Users\user\AppData\Local\XyoLauncher\shared\runtime\java-runtime-epsilon\25.0.5.1-1\bin'
& "$j\javac.exe" '@compile-flags.args' *> compile-flags.log;if($LASTEXITCODE){$LASTEXITCODE|Set-Content source-flags-exit.txt;exit 1}
& "$j\java.exe" '@run-flags.args' *> run-flags.log;$LASTEXITCODE|Set-Content source-flags-exit.txt
