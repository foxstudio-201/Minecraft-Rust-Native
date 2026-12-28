param(
 [Parameter(Mandatory)][string]$CompileJson,
 [Parameter(Mandatory)][string]$CandidateSource,
 [Parameter(Mandatory)][string]$CandidateTarget,
 [Parameter(Mandatory)][ValidatePattern('^[0-9A-Fa-f]{64}$')][string]$CandidateExeSha256,
 [Parameter(Mandatory)][ValidateRange(1,100000)][int]$ExpectedTestCount,
 [Parameter(Mandatory)][string[]]$RequiredTests,
 [Parameter(Mandatory)][string]$Receipt
)
$ErrorActionPreference='Stop';$root=(Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '..\..')).Path
function WorkspacePath([string]$v){$p=(Resolve-Path -LiteralPath $v).Path;if(!$p.StartsWith($root+'\',[StringComparison]::OrdinalIgnoreCase)){throw 'Outside exact project workspace'};$p}
$src=WorkspacePath $CandidateSource;$target=WorkspacePath $CandidateTarget;$json=WorkspacePath $CompileJson
$hash=(Get-FileHash -LiteralPath (Join-Path $target 'release\xyocraft2641.exe')).Hash;if($hash-ne$CandidateExeSha256){throw 'Candidate release hash mismatch'}
$rec=@(Get-Content -LiteralPath $json|ForEach-Object{try{$_|ConvertFrom-Json}catch{}}|Where-Object{$_.reason-eq'compiler-artifact'-and$_.target.name-eq'xyocraft2641'-and$_.profile.test-and$_.executable})
if($rec.Count-ne1){throw "Unexpected candidate test artifact count $($rec.Count)"}
$a=$rec[0];if((Resolve-Path -LiteralPath $a.manifest_path).Path-ne(Resolve-Path -LiteralPath (Join-Path $src 'Cargo.toml')).Path){throw 'Test artifact source manifest mismatch'}
if($a.fresh){throw 'Fresh crate artifact not accepted for new isolated candidate target; require actual compile or explicit new target'}
$exe=WorkspacePath $a.executable;if(!$exe.StartsWith($target+'\',[StringComparison]::OrdinalIgnoreCase)){throw 'Test executable is outside exact candidate target'}
$before=(Get-FileHash -LiteralPath $exe).Hash
$receiptPath=[IO.Path]::GetFullPath($Receipt);if(!$receiptPath.StartsWith($root+'\',[StringComparison]::OrdinalIgnoreCase)-or(Test-Path -LiteralPath $receiptPath)){throw 'Unsafe or existing discovery receipt'}
$listPath=$receiptPath+'.list.txt';$errPath=$receiptPath+'.stderr.txt';if((Test-Path -LiteralPath $listPath)-or(Test-Path -LiteralPath $errPath)){throw 'Existing test listing evidence'}
$p=Start-Process -FilePath $exe -ArgumentList '--list' -WorkingDirectory $src -WindowStyle Hidden -RedirectStandardOutput $listPath -RedirectStandardError $errPath -PassThru
if(!$p.WaitForExit(60000)-or$p.ExitCode-ne0){throw 'Actual test listing failed'};$lines=@(Get-Content -LiteralPath $listPath)
$tests=@($lines|Where-Object {$_ -match ': test$'}|ForEach-Object {$_ -replace ': test$',''})
if($tests.Count-ne$ExpectedTestCount-or($tests|Sort-Object -Unique).Count-ne$ExpectedTestCount){throw "Wrong actual test count $($tests.Count), expected $ExpectedTestCount"}
foreach($n in $RequiredTests){if($n-notin$tests){throw "Required test not discovered: $n"}}
if((Get-FileHash -LiteralPath $exe).Hash-ne$before){throw 'Test executable changed during discovery'}
$files=@(Get-ChildItem -LiteralPath (Join-Path $src 'src') -File -Recurse)+@(Get-Item -LiteralPath (Join-Path $src 'Cargo.toml'),(Join-Path $src 'Cargo.lock'));$sourceHashes=@($files|Sort-Object FullName|ForEach-Object {[ordered]@{file=$_.FullName.Substring($src.Length+1);sha256=(Get-FileHash -LiteralPath $_.FullName).Hash}})

[ordered]@{candidateSha256=$hash;testExeSha256=$before;testExePath=$exe;sourceManifest=$a.manifest_path;compileFresh=$false;actualDiscoveredTests=$tests.Count;requiredTests=$RequiredTests;sourceFiles=$sourceHashes;checkedUtc=[DateTime]::UtcNow.ToString('o')}|ConvertTo-Json -Depth 8|Set-Content -LiteralPath $receiptPath -Encoding utf8
"EXACT_TEST_DISCOVERY_PASS candidate=$hash actualTests=$($tests.Count) required=$($RequiredTests.Count) test=$before"
