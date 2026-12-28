#Requires -Version 7.5
[CmdletBinding()]
param(
 [Parameter(Mandatory)][string]$CanonicalSourceMapPath,
 [Parameter(Mandatory)][ValidatePattern('^[0-9A-Fa-f]{64}$')][string]$CanonicalSourceMapSha256,
 [Parameter(Mandatory)][ValidatePattern('^[0-9A-Fa-f]{64}$')][string]$ExpectedCanonicalExeSha256,
 [switch]$PassThru
)
# Read-only canonical identity guard. No checkpoint-specific filename or source-count default.
$ErrorActionPreference='Stop'
$root=(Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '..\..')).Path
function Hash([string]$Path){(Get-FileHash -LiteralPath $Path -Algorithm SHA256).Hash}
function Resolve-Checked([string]$Path,[string]$AllowedRoot){
 $p=(Resolve-Path -LiteralPath $Path).Path
 if(!$p.StartsWith($AllowedRoot+'\',[StringComparison]::OrdinalIgnoreCase)){throw "LINEAGE_PATH_OUTSIDE_PROJECT $p"}
 $cursor=$p
 while($cursor.StartsWith($root,[StringComparison]::OrdinalIgnoreCase)){
  if((Get-Item -LiteralPath $cursor -Force).Attributes-band[IO.FileAttributes]::ReparsePoint){throw "LINEAGE_REPARSE_PATH $cursor"}
  if($cursor-eq$root){break};$cursor=Split-Path -Parent $cursor
 }
 return $p
}
$exe=Resolve-Checked (Join-Path $root 'target\release\xyocraft2641.exe') (Join-Path $root 'target\release')
$actualExe=Hash $exe
if($actualExe-ne$ExpectedCanonicalExeSha256){throw "CANONICAL_EXE_IDENTITY_MISMATCH expected=$ExpectedCanonicalExeSha256 actual=$actualExe"}
$mapPath=Resolve-Checked $CanonicalSourceMapPath (Join-Path $root 'qa')
$actualMap=Hash $mapPath
if($actualMap-ne$CanonicalSourceMapSha256){throw "CANONICAL_SOURCE_MAP_HASH_MISMATCH expected=$CanonicalSourceMapSha256 actual=$actualMap"}
$parsed=gc -LiteralPath $mapPath -Raw|ConvertFrom-Json -AsHashtable
if($parsed -isnot [System.Collections.IDictionary] -or !$parsed.Count){throw 'CANONICAL_SOURCE_MAP_INVALID'}
# Normalize relative separators. Reject case-insensitive duplicates, traversal and all unrelated paths.
$map=[Collections.Generic.Dictionary[string,string]]::new([StringComparer]::OrdinalIgnoreCase)
foreach($k in $parsed.Keys){
 $key=([string]$k).Replace('/','\');$hash=[string]$parsed[$k]
 if($key-notmatch '^(Cargo\.toml|Cargo\.lock|src\\[A-Za-z0-9_.\\-]+\.rs)$'-or($key-split '\\')-contains'..'-or($key-split '\\')-contains'.'-or$key.Contains('\\')-or$hash-notmatch'^[0-9A-Fa-f]{64}$'-or!$map.TryAdd($key,$hash.ToUpperInvariant())){throw "CANONICAL_SOURCE_MAP_UNSAFE_OR_DUPLICATE $k"}
}
$src=Resolve-Checked (Join-Path $root 'src') $root
foreach($dir in Get-ChildItem -LiteralPath $src -Directory -Recurse -Force){$null=Resolve-Checked $dir.FullName $root}
$files=@(Get-ChildItem -LiteralPath $src -Recurse -File -Force)+@(Get-Item -LiteralPath (Join-Path $root 'Cargo.toml'),(Join-Path $root 'Cargo.lock') -Force)
if($files.Count-ne$map.Count){throw "CANONICAL_SOURCE_TREE_COUNT_MISMATCH expected=$($map.Count) actual=$($files.Count)"}
$seen=[Collections.Generic.HashSet[string]]::new([StringComparer]::OrdinalIgnoreCase)
foreach($f in $files){
 $p=Resolve-Checked $f.FullName $root;$key=$p.Substring($root.Length+1)
 if(!$seen.Add($key)-or!$map.ContainsKey($key)){throw "CANONICAL_SOURCE_TREE_MEMBER_MISMATCH $key"}
 $actual=Hash $p
 if($actual-ne$map[$key]){throw "CANONICAL_SOURCE_BYTE_MISMATCH $key expected=$($map[$key]) actual=$actual"}
}
if($seen.Count-ne$map.Count){throw 'CANONICAL_SOURCE_TREE_MEMBER_COUNT_MISMATCH'}
if((Hash $mapPath)-ne$actualMap-or(Hash $exe)-ne$actualExe){throw 'CANONICAL_LINEAGE_BINDING_CHANGED_DURING_CHECK'}
if($PassThru){
 [pscustomobject]@{status='PASS';canonicalExeSha256=$actualExe;mapPath=$mapPath;mapSha256=$actualMap;sourceFiles=$map.Count;Map=$map}
}else{
 "QA_CANONICAL_SOURCE_LINEAGE_PASS candidate=$actualExe manifest=$actualMap files=$($map.Count) exact_bytes=true"
}