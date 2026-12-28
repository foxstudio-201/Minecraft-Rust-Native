#Requires -Version 7.5
[CmdletBinding()]
param(
 [Parameter(Mandatory)][ValidatePattern('^\d+\.\d+(?:\.\d+)?-dev$')][string]$Checkpoint,
 [Parameter(Mandatory)][ValidatePattern('^[0-9A-Fa-f]{64}$')][string]$VerifiedExeSha256
)
$ErrorActionPreference='Stop'
$root=[IO.Path]::GetFullPath((Join-Path $PSScriptRoot '..\..'))
$exe=Join-Path $root 'target\release\xyocraft2641.exe'
if((Get-FileHash -LiteralPath $exe -Algorithm SHA256).Hash -ne $VerifiedExeSha256){throw 'Canonical executable SHA does not match verified checkpoint.'}
# Structured engine verification metadata binds checkpoint ID and hash in the same record.
# Never require a new README entry; the public README intentionally contains only key project info.
$contract=Get-Content -LiteralPath (Join-Path $root 'xyolauncher-native.json') -Raw|ConvertFrom-Json -AsHashtable
$matches=@($contract.Values|Where-Object {$_ -is [System.Collections.IDictionary] -and $_.Contains('checkpoint') -and $_.Contains('verifiedExeSha256') -and $_.checkpoint -ceq $Checkpoint -and $_.verifiedExeSha256 -eq $VerifiedExeSha256})
if($matches.Count -eq 0){throw 'Structured engine contract does not record this verified checkpoint/SHA in the same record.'}
$queue=Join-Path $PSScriptRoot 'queue';[IO.Directory]::CreateDirectory($queue)|Out-Null
$dest=Join-Path $queue $Checkpoint
if(Test-Path -LiteralPath $dest){
 $old=Get-Content -Raw -LiteralPath (Join-Path $dest 'snapshot.json')|ConvertFrom-Json
 if($old.verifiedExeSha256 -eq $VerifiedExeSha256){Write-Host "Already captured: $Checkpoint";return}
 throw 'Checkpoint ID already captured with different executable hash.'
}
$tmp=Join-Path $queue ('.capture-'+[Guid]::NewGuid().ToString('N'));$payload=Join-Path $tmp 'payload';[IO.Directory]::CreateDirectory($payload)|Out-Null
$files=@('Cargo.toml','Cargo.lock','xyolauncher-native.json','AGENTS.md')+@(Get-ChildItem -LiteralPath (Join-Path $root 'src') -Recurse -File -Filter '*.rs'|ForEach-Object {$_.FullName.Substring($root.Length+1).Replace('\','/')})
$manifest=@()
foreach($rel in $files){
 if($rel -notmatch '^(?:Cargo\.toml|Cargo\.lock|AGENTS\.md|xyolauncher-native\.json|src/[A-Za-z0-9_./-]+\.rs)$' -or ($rel -split '/') -contains '..'){throw 'Unexpected source path'}
 $source=Join-Path $root $rel;$file=Get-Item -LiteralPath $source -Force
 if($file.PSIsContainer -or ($file.Attributes -band [IO.FileAttributes]::ReparsePoint) -ne 0 -or $file.Length -gt 2MB){throw "Invalid source: $rel"}
 $dir=Split-Path -Parent $source
 while($dir.StartsWith($root,[StringComparison]::OrdinalIgnoreCase)){
  $d=Get-Item -LiteralPath $dir -Force
  if(($d.Attributes -band [IO.FileAttributes]::ReparsePoint) -ne 0){throw "Source ancestor reparse point: $rel"}
  if($dir -eq $root){break};$dir=Split-Path -Parent $dir
 }
 $bytes=[IO.File]::ReadAllBytes($source);$sourceHash=[Convert]::ToHexString([Security.Cryptography.SHA256]::HashData($bytes));$text=[Text.UTF8Encoding]::new($false,$true).GetString($bytes)
 if($text.Contains([char]0) -or $text -match '(?i)(ghp_[A-Za-z0-9]{30,}|github_pat_[A-Za-z0-9_]{30,}|https://discord(?:app)?\.com/api(?:/v\d+)?/webhooks/|-----BEGIN (?:RSA |OPENSSH |EC )?PRIVATE KEY-----|AKIA[0-9A-Z]{16}|[A-Z]:[\\/]+Users[\\/]+[^\\/\s"''<>]+[\\/])'){throw "Possible secret/personal path/binary: $rel"}
 $target=Join-Path $payload $rel;[IO.Directory]::CreateDirectory((Split-Path -Parent $target))|Out-Null;[IO.File]::WriteAllBytes($target,$bytes)
 $manifest += [ordered]@{path=$rel;sha256=$sourceHash;sourceSha256=$sourceHash;bytes=$bytes.Length}
}
# Public README is stable and intentionally does not contain internal checkpoint history.
foreach($mapping in @(@('PUBLIC-README.md','README.md'),@('PUBLIC.gitignore','.gitignore'))){
 $bytes=[IO.File]::ReadAllBytes((Join-Path $PSScriptRoot $mapping[0]));[IO.File]::WriteAllBytes((Join-Path $payload $mapping[1]),$bytes)
 $manifest += [ordered]@{path=$mapping[1];sha256=[Convert]::ToHexString([Security.Cryptography.SHA256]::HashData($bytes));sourceSha256=$null;bytes=$bytes.Length}
}
foreach($item in $manifest){if($item.sourceSha256 -and (Get-FileHash -LiteralPath (Join-Path $root $item.path) -Algorithm SHA256).Hash -ne $item.sourceSha256){throw "Source changed during capture: $($item.path)"}}
if((Get-FileHash -LiteralPath $exe -Algorithm SHA256).Hash -ne $VerifiedExeSha256){throw 'Canonical executable changed during capture'}
[ordered]@{checkpoint=$Checkpoint;verifiedExeSha256=$VerifiedExeSha256.ToUpperInvariant();capturedAtUtc=[DateTime]::UtcNow.ToString('o');files=$manifest}|ConvertTo-Json -Depth 8|Set-Content -LiteralPath (Join-Path $tmp 'snapshot.json') -Encoding UTF8
[IO.Directory]::Move($tmp,$dest)
[ordered]@{status='captured';checkpoint=$Checkpoint;sourceFiles=$manifest.Count;snapshot=$dest}|ConvertTo-Json -Compress