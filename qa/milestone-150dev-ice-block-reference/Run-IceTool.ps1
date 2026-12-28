$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust\qa\milestone-150dev-ice-block-reference';$java='C:\Users\user\AppData\Local\XyoLauncher\shared\runtime\java-runtime-epsilon\25.0.5.1-1\bin';try{& "$java\javac.exe" '@compile-tool.args' *> compile-tool.log;if($LASTEXITCODE){throw 'Compile'};& "$java\java.exe" '@run-tool.args' *> run-tool.log;if($LASTEXITCODE){throw 'Oracle run'};'PASS'|Set-Content tool-exit.txt}catch{$_|Out-String|Set-Content tool-exit.txt;exit 1}


