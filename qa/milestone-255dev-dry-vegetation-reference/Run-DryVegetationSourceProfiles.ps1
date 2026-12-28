$ErrorActionPreference='Stop';$q=$PSScriptRoot;$j='C:\Users\user\AppData\Local\XyoLauncher\shared\runtime\java-runtime-epsilon\25.0.5.1-1\bin';try{Set-Location "$q\profiles";& "$j\javac.exe" '@compile.args' *> compile.log;if($LASTEXITCODE){throw 'compile profiles'};foreach($n in 'light','ao','weather'){& "$j\java.exe" ('@run-'+$n+'.args') *> ($n+'.log');if($LASTEXITCODE){throw "source profile $n"}};Set-Location $q;foreach($n in 'support','ice'){& "$j\javac.exe" ('@compile-'+$n+'.args') *> ('compile-'+$n+'.log');if($LASTEXITCODE){throw "compile $n"}};foreach($n in 'support','ice-place','ice-shape'){& "$j\java.exe" ('@run-'+$n+'.args') *> ('run-'+$n+'.log');if($LASTEXITCODE){throw "source $n"}};& "$j\javac.exe" '@ice-compile.args' *> ice-compile.log;if($LASTEXITCODE){throw 'Compile ice profile'};& "$j\java.exe" '@ice-run.args' *> ice-run.log;if($LASTEXITCODE){throw 'Ice profile run'};& "$j\javac.exe" '@decorator-support-compile.args' *> decorator-support-compile.log;if($LASTEXITCODE){throw 'Compile decorator support'};& "$j\java.exe" '@decorator-support-run.args' *> decorator-support-run.log;if($LASTEXITCODE){throw 'Decorator source profile run'};'PASS'|Set-Content "$q\dry-vegetation-all-profiles-exit.txt"}catch{$_|Out-String|Set-Content "$q\dry-vegetation-all-profiles-exit.txt";exit 1}







