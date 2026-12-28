$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust\qa\milestone-156dev-tall-grass-reference';$java='C:\Users\user\AppData\Local\XyoLauncher\shared\runtime\java-runtime-epsilon\25.0.5.1-1\bin';try{& "$java\javac.exe" '@life-compile.args' *> life-compile-v5.log;if($LASTEXITCODE){throw 'Compile'};& "$java\java.exe" '@life-run-v5.args' *> life-run-v5.log;if($LASTEXITCODE){throw 'Oracle run'};'PASS'|Set-Content life-exit-v5.txt}catch{$_|Out-String|Set-Content life-exit-v5.txt;exit 1}









