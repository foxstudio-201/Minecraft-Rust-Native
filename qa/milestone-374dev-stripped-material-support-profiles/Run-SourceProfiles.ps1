$ErrorActionPreference='Stop';Set-Location $PSScriptRoot;$j='C:\Users\user\AppData\Local\XyoLauncher\shared\runtime\java-runtime-epsilon\25.0.5.1-1\bin'
foreach($phase in 'compile-ice','compile-support','decorator-support-compile','ice-compile'){& "$j\javac.exe" "@$phase.args" *> "$phase.log";if($LASTEXITCODE){$LASTEXITCODE|Set-Content source-exit.txt;exit 1}}
foreach($phase in 'run-ice-place','run-ice-shape','run-support','decorator-support-run','ice-run'){& "$j\java.exe" "@$phase.args" *> "$phase.log";if($LASTEXITCODE){$LASTEXITCODE|Set-Content source-exit.txt;exit 1}}
0|Set-Content source-exit.txt
