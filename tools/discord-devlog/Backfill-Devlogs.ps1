#Requires -Version 7.5
[CmdletBinding()]
param([switch]$Publish,[string]$ApprovePlanSha256,[ValidateRange(5,60)][int]$DelaySeconds=6)
$ErrorActionPreference='Stop'
Import-Module (Join-Path $PSScriptRoot 'Devlog-Standing.psm1') -Force
$paths=Get-DevlogPaths
$channel='1585292807156015214'
$role='1558501072304214076'
$historical=Join-Path $paths.Project 'qa\discord-devlog-backfill'
Assert-PlainPath $historical -Directory
$orderedIds=@(foreach($n in 1..9){"native-26.4.1-0.$n-dev"};foreach($n in 0..9){"native-26.4.1-1.$n-dev"})
$plan=@()
foreach($id in $orderedIds){
 $parent=if($id -in 'native-26.4.1-1.8-dev','native-26.4.1-1.9-dev'){$paths.Inbox}else{$historical}
 Assert-PlainPath $parent -Directory
 $file=Join-Path $parent "$id.json"
 $event=Read-CheckpointEvent $file -RequireFileName
 if($event.Simulated){throw "Simulated historical event refused: $id"}
 $preview=Invoke-DevlogPreview $file $channel '' $role
 if($preview.Payload.content -cne "<@&$role>" -or @($preview.Payload.allowed_mentions.roles).Count -ne 1 -or $preview.Payload.allowed_mentions.roles[0] -ne $role -or @($preview.Payload.allowed_mentions.users).Count -ne 0 -or @($preview.Payload.allowed_mentions.parse).Count -ne 0){throw 'Role-only preview invalid.'}
 $plan += [ordered]@{Checkpoint=$id;Version=$event.Manifest.version;VerifiedAtUtc=$event.Manifest.verifiedAtUtc;Summary=$event.Manifest.summary;Tests=$event.Manifest.tests;Limitations=$event.Manifest.limitations;ImageCount=$preview.Images.Count;Images=@($preview.Images|ForEach-Object {[ordered]@{label=$_.label;path=$_.pathFromQA;sha256=$_.sha256}});Hash=$preview.ApprovedContentSha256;File=$file}
}
$identity=[ordered]@{channel=$channel;role=$role;checkpoints=@($plan|ForEach-Object {[ordered]@{id=$_.Checkpoint;hash=$_.Hash}})}
$planHash=[Convert]::ToHexString([Security.Cryptography.SHA256]::HashData([Text.Encoding]::UTF8.GetBytes(($identity|ConvertTo-Json -Depth 10 -Compress)))).ToLowerInvariant()
if(!$Publish){[ordered]@{mode='DRY-RUN - NO NETWORK';channel=$channel;role=$role;count=$plan.Count;approvePlanSha256=$planHash;checkpoints=$plan}|ConvertTo-Json -Depth 15;return}
if($ApprovePlanSha256 -notmatch '^[a-fA-F0-9]{64}$' -or $ApprovePlanSha256.ToLowerInvariant() -ne $planHash){throw 'Ordered backfill manifest plan changed or not approved. No network.'}
# Prevent ongoing watcher from racing historical sequence.
if(Test-Path -LiteralPath $paths.Policy){$standing=Read-StandingPolicy $paths.Policy;if($standing.Active){throw 'Tắt watcher standing trước khi backfill.'}}
$lock=[IO.File]::Open((Join-Path $paths.State 'watcher.lock'),[IO.FileMode]::OpenOrCreate,[IO.FileAccess]::ReadWrite,[IO.FileShare]::None)
try{
 $n=0
 foreach($item in $plan){
  $n++
  $result=& pwsh -NoProfile -File (Join-Path $PSScriptRoot 'Publish-Devlog.ps1') -Manifest $item.File -ChannelId $channel -MentionRoleId $role -Publish -ApproveSha256 $item.Hash 2>&1|Out-String
  if($LASTEXITCODE -ne 0){throw "Stopped at $($item.Checkpoint): publisher reported failure or unknown outcome. Check ledger; never retry blindly."}
  try{$post=$result|ConvertFrom-Json -AsHashtable}catch{throw "Stopped at $($item.Checkpoint): unverified receipt."}
  if($post.status -notin 'sent','already_sent' -or $post.channelId -ne $channel -or $post.messageId -notmatch '^\d{16,22}$'){throw "Stopped at $($item.Checkpoint): unverified receipt."}
  if($post.Contains('receipt') -and $post.receipt){
   $r=$post.receipt
   if($r.imagesMatch -ne $true -or $r.contentMatch -ne $true -or $r.rolesMatch -ne $true -or $r.usersMatch -ne $true -or $r.mentionEveryone -ne $false){throw "Stopped at $($item.Checkpoint): Discord receipt mismatched expected images/mentions. Message already sent; do not duplicate."}
  }else{throw "Stopped at $($item.Checkpoint): missing verification receipt."}
  [ordered]@{ordinal=$n;total=$plan.Count;checkpoint=$item.Checkpoint;status=$post.status;messageId=$post.messageId;receipt=if($post.Contains('receipt')){$post.receipt}else{$null}}|ConvertTo-Json -Depth 8 -Compress
  if($n -lt $plan.Count -and $post.status -eq 'sent'){Start-Sleep -Seconds $DelaySeconds}
 }
 [ordered]@{status='backfill_complete';count=$plan.Count;lastCheckpoint=$plan[-1].Checkpoint;lastVerifiedAtUtc=$plan[-1].VerifiedAtUtc;lastHash=$plan[-1].Hash}|ConvertTo-Json -Compress
}finally{$lock.Dispose()}