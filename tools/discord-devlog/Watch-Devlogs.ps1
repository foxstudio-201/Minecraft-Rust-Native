#Requires -Version 7.0
[CmdletBinding()]
param(
 [switch]$Live,
 [switch]$Once,
 [ValidateRange(5,300)][int]$PollSeconds=30,
 [string]$TestInbox,
 [string]$TestPolicy,
 [string]$PreviewChannelId='123456789012345678'
)
$ErrorActionPreference='Stop'
Import-Module (Join-Path $PSScriptRoot 'Devlog-Standing.psm1') -Force
$paths=Get-DevlogPaths
if($Live -and ($TestInbox -or $TestPolicy)){throw 'Live không cho phép override inbox/policy.'}
if($PreviewChannelId -notmatch '^\d{16,22}$'){throw 'PreviewChannelId không hợp lệ.'}
$inbox=$paths.Inbox
$policyPath=$paths.Policy
if($TestInbox){
 $testRoot=[IO.Path]::GetFullPath((Join-Path $paths.Project 'qa\discord-devlog-smoke'))
 $inbox=[IO.Path]::GetFullPath($TestInbox)
 if(!$inbox.StartsWith($testRoot.TrimEnd('\')+'\',[StringComparison]::OrdinalIgnoreCase)){throw 'Test inbox phải dưới QA discord-devlog-smoke.'}
}
if($TestPolicy){
 $testRoot=[IO.Path]::GetFullPath((Join-Path $paths.Project 'qa\discord-devlog-smoke'))
 $policyPath=[IO.Path]::GetFullPath($TestPolicy)
 if(!$policyPath.StartsWith($testRoot.TrimEnd('\')+'\',[StringComparison]::OrdinalIgnoreCase)){throw 'Test policy phải dưới QA discord-devlog-smoke.'}
}
$seen=New-Object 'System.Collections.Generic.HashSet[string]'
$rootLock=$null
if($Live){
 [IO.Directory]::CreateDirectory($paths.State)|Out-Null
 # A live watcher must be singular; publisher also has per-message ledger lock.
 $rootLock=[IO.File]::Open((Join-Path $paths.State 'watcher.lock'),[IO.FileMode]::OpenOrCreate,[IO.FileAccess]::ReadWrite,[IO.FileShare]::None)
 $attempts=Join-Path $paths.State 'watcher-attempts'
 [IO.Directory]::CreateDirectory($attempts)|Out-Null
}
try {
 do {
  $policy=$null
  if(Test-Path -LiteralPath $policyPath){try{$policy=Read-StandingPolicy $policyPath}catch{Write-Warning 'Standing policy không hợp lệ; không gửi.'}}
  if($Live -and (!$policy -or !$policy.Active)) {
    Write-Host 'LIVE idle: standing policy disabled/expired/missing. No network.'
  } elseif(Test-Path -LiteralPath $inbox -PathType Container) {
   Assert-PlainPath $inbox -Directory
   $events=Get-ChildItem -LiteralPath $inbox -Filter '*.json' -File|Sort-Object LastWriteTimeUtc,Name
   foreach($file in $events) {
    # Manifest filename and content fingerprint gate every event; never trust a manifest to select destination.
    $key=$file.Name+'|'+$file.LastWriteTimeUtc.Ticks+'|'+$file.Length
    if(!$seen.Add($key)){continue}
    try{
     $event=Read-CheckpointEvent $file.FullName -RequireFileName
     $channel=if($policy){$policy.Data.channelId}else{$PreviewChannelId}
     $mentionUser=if($policy){$policy.Data.mentionUserId}else{''}
     $mentionRole=if($policy){$policy.Data.mentionRoleId}else{''}
     $preview=Invoke-DevlogPreview $file.FullName $channel $mentionUser $mentionRole
     $decision=if($policy){Get-StandingDecision $policy $event $preview}else{'no_standing_policy'}
     if(!$Live){
      [ordered]@{mode='DRY-RUN';checkpoint=$event.Manifest.checkpoint;decision=$decision;preview=$preview}|ConvertTo-Json -Depth 24 -Compress
      continue
     }
     if($decision -notin 'approved_initial','approved_standing_verified_checkpoint'){
      Write-Host "SKIP checkpoint=$($event.Manifest.checkpoint) reason=$decision";continue
     }
     # Re-check immediately before publishing to honor disable/expiry/change of approval.
     $fresh=Read-StandingPolicy $policyPath
     $decision=Get-StandingDecision $fresh $event $preview
     if($decision -notin 'approved_initial','approved_standing_verified_checkpoint'){Write-Host 'SKIP standing approval changed.';continue}
     $attempt=Join-Path $attempts "$($fresh.Data.channelId)-$($event.Manifest.checkpoint).json"
     if(Test-Path -LiteralPath $attempt){Write-Warning "Previously attempted checkpoint=$($event.Manifest.checkpoint). Check receipt before continuing.";$prior=Get-Content -Raw -LiteralPath $attempt|ConvertFrom-Json -AsHashtable;if($prior.state -eq 'sent'){continue}else{exit 2}}
     # Write attempt state before invoking publisher; no automatic retry if interrupted.
     [ordered]@{state='attempted';checkpoint=$event.Manifest.checkpoint;sha256=$preview.ApprovedContentSha256;channelId=$fresh.Data.channelId;utc=[DateTime]::UtcNow.ToString('o')}|ConvertTo-Json -Depth 8|Set-Content -LiteralPath $attempt -Encoding UTF8
     $mentionArgs=@()
     if($fresh.Data.mentionUserId){$mentionArgs+=@('-MentionUserId',$fresh.Data.mentionUserId)}
     if($fresh.Data.mentionRoleId){$mentionArgs+=@('-MentionRoleId',$fresh.Data.mentionRoleId)}
     $result=& pwsh -NoProfile -File (Join-Path $PSScriptRoot 'Publish-Devlog.ps1') -Manifest $file.FullName -ChannelId $fresh.Data.channelId -Publish -ApproveSha256 $preview.ApprovedContentSha256 @mentionArgs 2>&1|Out-String
     if($LASTEXITCODE -ne 0){
      Write-Warning "SEND UNKNOWN/FAILED checkpoint=$($event.Manifest.checkpoint). Inspect Discord/ledger manually; no automatic retry."
      exit 2
     }
     try{
      $posted=$result|ConvertFrom-Json -AsHashtable
      if($posted.status -notin 'sent','already_sent' -or $posted.channelId -ne $fresh.Data.channelId){throw 'unexpected status'}
      if(!$posted.Contains('receipt') -or !$posted.receipt){throw 'missing verification receipt'}
      $r=$posted.receipt
      if($r.imagesMatch -ne $true -or $r.contentMatch -ne $true -or $r.rolesMatch -ne $true -or $r.usersMatch -ne $true -or $r.mentionEveryone -ne $false){throw 'receipt mismatch'}
      [ordered]@{state='sent';checkpoint=$event.Manifest.checkpoint;sha256=$preview.ApprovedContentSha256;channelId=$fresh.Data.channelId;messageId=$posted.messageId;receipt=$r;utc=[DateTime]::UtcNow.ToString('o')}|ConvertTo-Json -Depth 8|Set-Content -LiteralPath $attempt -Encoding UTF8
      @{status=$posted.status;checkpoint=$event.Manifest.checkpoint;messageId=$posted.messageId;channelId=$posted.channelId}|ConvertTo-Json -Compress
      if($posted.status -eq 'sent'){Start-Sleep -Seconds 6}
     }catch{Write-Warning "UNVERIFIED result checkpoint=$($event.Manifest.checkpoint). No automatic retry.";exit 2}
    }catch{Write-Warning "Rejected event $($file.Name): validation failed; no network for this event."}
   }
  }
  if(!$Once){Start-Sleep -Seconds $PollSeconds}
 }while(!$Once)
}finally{if($rootLock){$rootLock.Dispose()}}