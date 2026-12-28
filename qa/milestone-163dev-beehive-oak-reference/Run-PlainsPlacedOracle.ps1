$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust\qa\milestone-163dev-beehive-oak-reference';$java='C:\Users\user\AppData\Local\XyoLauncher\shared\runtime\java-runtime-epsilon\25.0.5.1-1\bin';try{& "$java\javac.exe" '@placed-compile.args' *> placed-compile.log;if($LASTEXITCODE){throw 'Compile'};& "$java\java.exe" '@placed-run.args' *> placed-run.log;if($LASTEXITCODE){throw 'Oracle run'};'PASS'|Set-Content placed-exit.txt}catch{$_|Out-String|Set-Content placed-exit.txt;exit 1}








