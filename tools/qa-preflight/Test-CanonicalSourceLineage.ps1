#Requires -Version 7.5
[CmdletBinding()]
param(
 [Parameter(Mandatory)][string]$CurrentMapPath,
 [Parameter(Mandatory)][ValidatePattern('^[0-9A-Fa-f]{64}$')][string]$CurrentMapSha256,
 [Parameter(Mandatory)][string]$StaleMapPath,
 [Parameter(Mandatory)][ValidatePattern('^[0-9A-Fa-f]{64}$')][string]$StaleMapSha256,
 [Parameter(Mandatory)][ValidatePattern('^[0-9A-Fa-f]{64}$')][string]$ExpectedCanonicalExeSha256,
 [Parameter(Mandatory)][string]$CandidateManifest,
 [Parameter(Mandatory)][string]$CandidateSource,
 [Parameter(Mandatory)][string]$ReportPath
)
$ErrorActionPreference='Stop';$root=(Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '..\..')).Path
$guard=Join-Path $PSScriptRoot 'Assert-CanonicalSourceLineage.ps1';$profile=Join-Path $PSScriptRoot 'Assert-FluidProductionProfileBinding.ps1'
function Hash([string]$p){(Get-FileHash -LiteralPath $p -Algorithm SHA256).Hash}
if($CurrentMapSha256-eq$StaleMapSha256-or(Hash $CurrentMapPath)-ne$CurrentMapSha256-or(Hash $StaleMapPath)-ne$StaleMapSha256){throw 'Negative control maps must be different and have actual correct input seals'}
$out=[IO.Path]::GetFullPath($ReportPath);$qa=Join-Path $root 'qa'
if(!$out.StartsWith($qa+'\',[StringComparison]::OrdinalIgnoreCase)-or(Test-Path -LiteralPath $out)-or!(Test-Path -LiteralPath (Split-Path -Parent $out) -PathType Container)){throw 'Fresh report path under existing QA required'}
$cursor=Split-Path -Parent $out;while($cursor.StartsWith($root,[StringComparison]::OrdinalIgnoreCase)){if((Get-Item -LiteralPath $cursor).Attributes-band[IO.FileAttributes]::ReparsePoint){throw 'Unsafe report ancestor'};if($cursor-eq$root){break};$cursor=Split-Path -Parent $cursor}
$positive=& $guard -CanonicalSourceMapPath $CurrentMapPath -CanonicalSourceMapSha256 $CurrentMapSha256 -ExpectedCanonicalExeSha256 $ExpectedCanonicalExeSha256
$results=@()
foreach($case in @(
 @('stale_map_correct_hash',$StaleMapPath,$StaleMapSha256,$ExpectedCanonicalExeSha256,'CANONICAL_SOURCE_BYTE_MISMATCH'),
 @('incorrect_hash',$CurrentMapPath,('0'*64),$ExpectedCanonicalExeSha256,'CANONICAL_SOURCE_MAP_HASH_MISMATCH'),
 @('wrong_canonical_identity',$CurrentMapPath,$CurrentMapSha256,('0'*64),'CANONICAL_EXE_IDENTITY_MISMATCH')
)){
 # These are deliberate bad inputs; canonical files remain untouched. Wrong hash/identity must fail before lineage scans.
 $rejected=$false;$message=$null
 try{& $guard -CanonicalSourceMapPath $case[1] -CanonicalSourceMapSha256 $case[2] -ExpectedCanonicalExeSha256 $case[3]|Out-Null}catch{$message=$_.Exception.Message;if($message-notlike "$($case[4])*"){throw};$rejected=$true}
 if(!$rejected){throw "NEGATIVE_NOT_REJECTED $($case[0])"};$results+=[ordered]@{name=$case[0];rejected=$true;reason=$message}
}
$profilePass=& $profile -Manifest $CandidateManifest -CandidateSource $CandidateSource -CanonicalSourceMapPath $CurrentMapPath -CanonicalSourceMapSha256 $CurrentMapSha256 -ExpectedCanonicalExeSha256 $ExpectedCanonicalExeSha256
$report=[ordered]@{status='PASS';canonicalExeSha256=$ExpectedCanonicalExeSha256;currentMapSha256=$CurrentMapSha256;staleMapSha256=$StaleMapSha256;guardSha256=(Hash $guard);profileGuardSha256=(Hash $profile);testScriptSha256=(Hash $PSCommandPath);positive=$positive;profilePositive=$profilePass;negativeControls=$results;testedUtc=[DateTime]::UtcNow.ToString('o');scope='Read-only original canonical source hashes, deliberate stale-map and incorrect-hash/identity inputs. No build, game, GPU, Java or canonical writes.'}
$bytes=[Text.UTF8Encoding]::new($false).GetBytes(($report|ConvertTo-Json -Depth 8));$stream=[IO.File]::Open($out,[IO.FileMode]::CreateNew,[IO.FileAccess]::Write,[IO.FileShare]::None);try{$stream.Write($bytes,0,$bytes.Length);$stream.Flush($true)}finally{$stream.Dispose()}
$positive;$profilePass;$results|ConvertTo-Json -Depth 4
"QA_CANONICAL_SOURCE_LINEAGE_NEGATIVES_PASS report=$out sha256=$(Hash $out)"