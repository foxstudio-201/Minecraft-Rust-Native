$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust\qa\milestone-156dev-tall-grass-reference';$java='C:\Users\user\AppData\Local\XyoLauncher\shared\runtime\java-runtime-epsilon\25.0.5.1-1\bin';try{& "$java\javac.exe" '@life-compile.args' *> life-compile.log;if($LASTEXITCODE){throw 'Compile'};& "$java\java.exe" '@life-run.args' *> life-run.log;if($LASTEXITCODE){throw 'Oracle run'};'PASS'|Set-Content life-exit.txt}catch{$_|Out-String|Set-Content life-exit.txt;exit 1}








