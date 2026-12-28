$ErrorActionPreference='Stop'; Set-Location $PSScriptRoot
$j='C:\Users\user\AppData\Local\XyoLauncher\shared\runtime\java-runtime-epsilon\25.0.5.1-1\bin'
& "$j\javac.exe" '@compile.args' *> compile-v2.log
if($LASTEXITCODE){$LASTEXITCODE|Set-Content source-v2-exit.txt;exit 1}
& "$j\java.exe" '@run.args' *> run-v2.log
$LASTEXITCODE|Set-Content source-v2-exit.txt
