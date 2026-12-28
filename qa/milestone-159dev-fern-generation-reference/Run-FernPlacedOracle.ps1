$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust\qa\milestone-159dev-fern-generation-reference';$java='C:\Users\user\AppData\Local\XyoLauncher\shared\runtime\java-runtime-epsilon\25.0.5.1-1\bin';try{& "$java\javac.exe" '@compile.args' *> compile.log;if($LASTEXITCODE){throw 'Compile'};& "$java\java.exe" '@run.args' *> run.log;if($LASTEXITCODE){throw 'Oracle run'};'PASS'|Set-Content exit.txt}catch{$_|Out-String|Set-Content exit.txt;exit 1}








