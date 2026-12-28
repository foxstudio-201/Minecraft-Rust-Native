$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust\qa\milestone-148dev-pointed-worldgen-reference';$j='C:\Users\user\AppData\Local\XyoLauncher\shared\runtime\java-runtime-epsilon\25.0.5.1-1\bin';& "$j\javac.exe" '@compile-solid.args' *> compile-solid.log;if($LASTEXITCODE){[string]$LASTEXITCODE|Set-Content solid-v2-exit.txt;exit 1};& "$j\java.exe" '@run-solid.args' *> run-solid.log;[string]$LASTEXITCODE|Set-Content solid-v2-exit.txt




