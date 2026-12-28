$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust\qa\milestone-145dev-pointed-dripstone-reference';$j='C:\Users\user\AppData\Local\XyoLauncher\shared\runtime\java-runtime-epsilon\25.0.5.1-1\bin';& "$j\javac.exe" '@compile-supportlife.args' *> compile-supportlife.log;if($LASTEXITCODE){[string]$LASTEXITCODE|Set-Content supportlife-v2-exit.txt;exit 1};& "$j\java.exe" '@run-supportlife-v2.args' *> run-supportlife-v2.log;[string]$LASTEXITCODE|Set-Content supportlife-v2-exit.txt


