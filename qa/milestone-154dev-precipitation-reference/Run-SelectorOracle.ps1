$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust\qa\milestone-154dev-precipitation-reference';$java='C:\Users\user\AppData\Local\XyoLauncher\shared\runtime\java-runtime-epsilon\25.0.5.1-1\bin';try{& "$java\javac.exe" '@selector-compile.args' *> selector-compile.log;if($LASTEXITCODE){throw 'Compile'};& "$java\java.exe" '@selector-run.args' *> selector-run.log;if($LASTEXITCODE){throw 'Oracle run'};'PASS'|Set-Content selector-exit.txt}catch{$_|Out-String|Set-Content selector-exit.txt;exit 1}






