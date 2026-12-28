$ErrorActionPreference='Stop';Set-Location "$PSScriptRoot\profiles";$j='C:\Users\user\AppData\Local\XyoLauncher\shared\runtime\java-runtime-epsilon\25.0.5.1-1\bin'
& "$j\javac.exe" '@compile.args' *> "$PSScriptRoot\compile.log";if($LASTEXITCODE){$LASTEXITCODE|Set-Content "$PSScriptRoot\source-exit.txt";exit 1}
foreach($phase in 'light','ao','weather'){& "$j\java.exe" "@run-$phase.args" *> "$PSScriptRoot\source-$phase.log";if($LASTEXITCODE){$LASTEXITCODE|Set-Content "$PSScriptRoot\source-exit.txt";exit 1}}
0|Set-Content "$PSScriptRoot\source-exit.txt"
