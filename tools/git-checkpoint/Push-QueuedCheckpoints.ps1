#Requires -Version 7.5
[CmdletBinding()]
param([switch]$Watch,[ValidateRange(5,300)][int]$PollSeconds=15)
$ErrorActionPreference='Stop'
$env:GIT_TERMINAL_PROMPT='0';$env:GCM_INTERACTIVE='Never'
$repo=Join-Path $PSScriptRoot 'source-repo';$queue=Join-Path $PSScriptRoot 'queue';$receipts=Join-Path $PSScriptRoot 'receipts';$url='https://github.com/foxstudio-201/Minecraft-Rust-Native.git'
[IO.Directory]::CreateDirectory($queue)|Out-Null;[IO.Directory]::CreateDirectory($receipts)|Out-Null
$lock=[IO.File]::Open((Join-Path $PSScriptRoot 'publisher.lock'),[IO.FileMode]::OpenOrCreate,[IO.FileAccess]::ReadWrite,[IO.FileShare]::None)
function Git-Checked([string[]]$arguments){
 $result=@(& git -C $repo @arguments 2>&1)
 if($LASTEXITCODE -ne 0){throw "Git operation failed: $($arguments[0]). No force push/retry."}
 return $result
}
function Allowed-Path([string]$path){return ($path -match '^(?:\.gitignore|Cargo\.toml|Cargo\.lock|README\.md|AGENTS\.md|xyolauncher-native\.json|src/[A-Za-z0-9_./-]+\.rs)$' -and ($path -split '/') -notcontains '..' -and $path -notmatch '\\')}
function Publish-Snapshot([string]$dir){
 $payload=Join-Path $dir 'payload';$m=Get-Content -Raw -LiteralPath (Join-Path $dir 'snapshot.json')|ConvertFrom-Json -AsHashtable
 if($m.checkpoint -notmatch '^\d+\.\d+(?:\.\d+)?-dev$' -or [IO.Path]::GetFileName($dir) -ne $m.checkpoint -or $m.verifiedExeSha256 -notmatch '^[A-F0-9]{64}$'){throw 'Invalid checkpoint snapshot'}
 $receipt=Join-Path $receipts "$($m.checkpoint).json"
 if(Test-Path -LiteralPath $receipt){
  $r=Get-Content -Raw -LiteralPath $receipt|ConvertFrom-Json -AsHashtable
  if($r.state -eq 'pushed' -and $r.verifiedExeSha256 -eq $m.verifiedExeSha256){return}
  throw 'Previous push attempt unknown or changed. Manual inspection required.'
 }
 $tracked=@(Git-Checked @('ls-files'));foreach($path in $tracked){if(!(Allowed-Path $path)){throw "Existing tracked path disallowed: $path"}}
 if((Git-Checked @('branch','--show-current')) -ne '26.4.1' -or (Git-Checked @('remote','get-url','origin')) -ne $url){throw 'Wrong branch/remote'}
 if(@(Git-Checked @('status','--porcelain')).Count -ne 0){throw 'Publisher checkout dirty. Do not overwrite.'}
 $head=(Git-Checked @('rev-parse','HEAD'));$remote=(Git-Checked @('ls-remote','origin','refs/heads/26.4.1'))
 if(!$remote -or ($remote -split '\s+')[0] -ne $head){throw 'Remote branch differs. No force push/merge.'}
 $paths=@()
 foreach($item in $m.files){
  if(!(Allowed-Path $item.path) -or $item.path -in $paths){throw 'Invalid/duplicate snapshot path'}
  $source=Join-Path $payload $item.path;$f=Get-Item -LiteralPath $source -Force
  if($f.PSIsContainer -or ($f.Attributes -band [IO.FileAttributes]::ReparsePoint) -ne 0 -or $f.Length -ne $item.bytes -or (Get-FileHash -LiteralPath $source -Algorithm SHA256).Hash -ne $item.sha256){throw "Snapshot bytes changed: $($item.path)"}
  $text=[Text.UTF8Encoding]::new($false,$true).GetString([IO.File]::ReadAllBytes($source))
  if($text.Contains([char]0) -or $text -match '(?i)(ghp_[A-Za-z0-9]{30,}|github_pat_[A-Za-z0-9_]{30,}|https://discord(?:app)?\.com/api(?:/v\d+)?/webhooks/|-----BEGIN (?:RSA |OPENSSH |EC )?PRIVATE KEY-----|AKIA[0-9A-Z]{16}|[A-Z]:[\\/]+Users[\\/]+[^\\/\s"''<>]+[\\/])'){throw "Snapshot scan rejected: $($item.path)"}
  $paths+=$item.path
 }
 foreach($required in '.gitignore','Cargo.toml','Cargo.lock','README.md','xyolauncher-native.json'){if($required -notin $paths){throw "Missing snapshot $required"}}
 if(!($paths|Where-Object {$_ -like 'src/*.rs'})){throw 'No Rust source'}
 # Reject any README other than the stable public overview.
 foreach($mapp in @(@('README.md','PUBLIC-README.md'),@('.gitignore','PUBLIC.gitignore'))){
  if((Get-FileHash -LiteralPath (Join-Path $payload $mapp[0])).Hash -ne (Get-FileHash -LiteralPath (Join-Path $PSScriptRoot $mapp[1])).Hash){throw "Unexpected public document $($mapp[0])"}
 }
 $actual=@(Get-ChildItem -LiteralPath $payload -Recurse -File|ForEach-Object {$_.FullName.Substring($payload.Length+1).Replace('\','/')})
 if($actual.Count -ne $paths.Count -or @($actual|Where-Object {$_ -notin $paths}).Count){throw 'Unexpected extra file'}
 [ordered]@{state='pending';checkpoint=$m.checkpoint;verifiedExeSha256=$m.verifiedExeSha256;parentCommit=$head;utc=[DateTime]::UtcNow.ToString('o')}|ConvertTo-Json|Set-Content -LiteralPath $receipt -Encoding UTF8
 foreach($path in $paths){$target=Join-Path $repo $path;[IO.Directory]::CreateDirectory((Split-Path -Parent $target))|Out-Null;Copy-Item -LiteralPath (Join-Path $payload $path) -Destination $target -Force}
 foreach($path in $tracked){if($path -notin $paths){Git-Checked @('rm','--',$path)|Out-Null}}
 Git-Checked (@('add','--')+$paths)|Out-Null
 $staged=@(Git-Checked @('diff','--cached','--name-only'));foreach($path in $staged){if(!(Allowed-Path $path) -or ($path -notin $paths -and $path -notin $tracked)){throw "Staged path outside allowlist: $path"}}
 $tree=@(Git-Checked @('ls-files'))
 if($tree.Count -ne $paths.Count -or @($tree|Where-Object {$_ -notin $paths}).Count){throw 'Index differs from snapshot'}
 Git-Checked @('commit','--allow-empty','-m',"native: verified development checkpoint $($m.checkpoint)",'-m',"Verified local executable SHA-256: $($m.verifiedExeSha256). Source only; no proprietary assets, QA images, binaries, saves or secrets.")|Out-Null
 $commit=(Git-Checked @('rev-parse','HEAD'))
 Git-Checked @('-c','credential.interactive=never','push','origin','HEAD:refs/heads/26.4.1')|Out-Null
 $remote=(Git-Checked @('ls-remote','origin','refs/heads/26.4.1'))
 if(($remote -split '\s+')[0] -ne $commit){throw 'Remote verification failed'}
 [ordered]@{state='pushed';checkpoint=$m.checkpoint;verifiedExeSha256=$m.verifiedExeSha256;commit=$commit;branch='26.4.1';files=$tree.Count;changedFiles=$staged.Count;utc=[DateTime]::UtcNow.ToString('o')}|ConvertTo-Json|Set-Content -LiteralPath $receipt -Encoding UTF8
 [ordered]@{status='pushed';checkpoint=$m.checkpoint;commit=$commit;files=$tree.Count;changedFiles=$staged.Count}|ConvertTo-Json -Compress
}
try{
 do{
  $dirs=Get-ChildItem -LiteralPath $queue -Directory|Where-Object Name -match '^\d+\.\d+(?:\.\d+)?-dev$'|Sort-Object @{Expression={[version]($_.Name -replace '-dev$','')}}
  foreach($dir in $dirs){Publish-Snapshot $dir.FullName}
  if($Watch){Start-Sleep -Seconds $PollSeconds}
 }while($Watch)
}finally{$lock.Dispose()}