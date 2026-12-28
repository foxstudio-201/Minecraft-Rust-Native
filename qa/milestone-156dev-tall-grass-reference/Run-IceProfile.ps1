$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust\qa\milestone-156dev-tall-grass-reference';$java='C:\Users\user\AppData\Local\XyoLauncher\shared\runtime\java-runtime-epsilon\25.0.5.1-1\bin';try{& "$java\javac.exe" '@ice-compile.args' *> ice-compile.log;if($LASTEXITCODE){throw 'Compile'};& "$java\java.exe" '@ice-run.args' *> ice-run.log;if($LASTEXITCODE){throw 'Oracle run'};'PASS'|Set-Content ice-exit.txt}catch{$_|Out-String|Set-Content ice-exit.txt;exit 1}


