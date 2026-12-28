$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust\qa\milestone-154dev-precipitation-reference';$java='C:\Users\user\AppData\Local\XyoLauncher\shared\runtime\java-runtime-epsilon\25.0.5.1-1\bin';try{& "$java\javac.exe" '@compile.args' *> compile-v3.log;if($LASTEXITCODE){throw 'Compile'};& "$java\java.exe" '@run-v3.args' *> run-v3.log;if($LASTEXITCODE){throw 'Oracle run'};'PASS'|Set-Content exit-v3.txt}catch{$_|Out-String|Set-Content exit-v3.txt;exit 1}






