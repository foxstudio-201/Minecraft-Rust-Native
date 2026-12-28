$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust\qa\milestone-165dev-oak-sapling-reference';$j='C:\Users\user\AppData\Local\XyoLauncher\shared\runtime\java-runtime-epsilon\25.0.5.1-1\bin';try{& "$j\javac.exe" '@meal-compile.args' *> meal-v3-compile.log;if($LASTEXITCODE){throw 'Compile'};& "$j\java.exe" '@meal-v3-run.args' *> meal-v3-run.log;if($LASTEXITCODE){throw 'Source actual sapling bone meal'};'PASS'|Set-Content meal-v3-exit.txt}catch{$_|Out-String|Set-Content meal-v3-exit.txt;exit 1}


