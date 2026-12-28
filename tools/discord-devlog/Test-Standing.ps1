#Requires -Version 7.0
$ErrorActionPreference='Stop'
Import-Module (Join-Path $PSScriptRoot 'Devlog-Standing.psm1') -Force
$paths=Get-DevlogPaths
$fixture=[IO.Path]::GetFullPath((Join-Path $paths.Project 'qa\discord-devlog-smoke'))
$inbox=Join-Path $fixture 'auto-inbox'
$policyPath=Join-Path $fixture 'auto-policy.test.json'
[IO.Directory]::CreateDirectory($inbox)|Out-Null
$channel='123456789012345678'
function Assert($condition,[string]$message){if(!$condition){throw $message};Write-Host "PASS $message"}
function Test-Throws([scriptblock]$action){try{& $action|Out-Null;return $false}catch{return $true}}
function Make-Event([string]$id,[DateTime]$date,[bool]$simulated=$false,[string]$status='checkpoint'){
 # Short-lived offline test only; live watcher explicitly disallows this inbox.
 $m=[ordered]@{schemaVersion=1;eventType='verified_checkpoint';verified=$true;verifiedAtUtc=$date.ToString('o');checkpoint=$id;version='26.4.1-rust-native';status=$status;summary='OFFLINE TEST: synthetic fixture, never a real devlog.';tests=@('Simulated validation test');limitations=@('No engine build verified; no Discord network');attachments=@(@{path='discord-devlog-smoke/synthetic.png';label='Synthetic test image'});simulated=$simulated}
 $p=Join-Path $inbox "$id.json";$m|ConvertTo-Json -Depth 8|Set-Content -LiteralPath $p -Encoding UTF8
 return $p
}
try{
 $now=[DateTime]::UtcNow
 $initial=Make-Event 'test-initial' $now.AddMinutes(-5)
 $fresh=Make-Event 'test-fresh' $now
 $old=Make-Event 'test-old' $now.AddMinutes(-10)
 $sim=Make-Event 'test-simulated' $now $true
 $invalid=Make-Event 'test-invalid' $now $false 'release'
 $preview=Invoke-DevlogPreview $initial $channel
 $p=[ordered]@{enabled=$true;template=$paths.Template;scope=$paths.Scope;channelId=$channel;approvedAtUtc=$now.AddMinutes(-1).ToString('o');expiresAtUtc=$now.AddDays(1).ToString('o');initialCheckpoint='test-initial';initialHash=$preview.ApprovedContentSha256}
 $p|ConvertTo-Json|Set-Content -LiteralPath $policyPath -Encoding UTF8
 $policy=Read-StandingPolicy $policyPath
 Assert ($policy.Active) 'Standing policy explicit channel, template, scope and expiry'
 Assert ((Get-StandingDecision $policy (Read-CheckpointEvent $initial -RequireFileName) $preview) -eq 'approved_initial') 'Approved initial content eligible even before standing start'
 $freshPreview=Invoke-DevlogPreview $fresh $channel
 Assert ((Get-StandingDecision $policy (Read-CheckpointEvent $fresh -RequireFileName) $freshPreview) -eq 'approved_standing_verified_checkpoint') 'Future verified checkpoint eligible without per-message owner approval'
 Assert ((Get-StandingDecision $policy (Read-CheckpointEvent $old -RequireFileName) (Invoke-DevlogPreview $old $channel)) -eq 'old_checkpoint_not_authorized') 'Old backlog refused'
 Assert ((Get-StandingDecision $policy (Read-CheckpointEvent $sim -RequireFileName) (Invoke-DevlogPreview $sim $channel)) -eq 'simulated_never_send') 'Simulated event never send'
 Assert (Test-Throws {Read-CheckpointEvent $invalid}) 'Release event refused'
 $changed=Invoke-DevlogPreview $initial $channel;$changed.ApprovedContentSha256=('0'*64)
 Assert ((Get-StandingDecision $policy (Read-CheckpointEvent $initial) $changed) -eq 'initial_content_changed') 'Initial content change refused'
 $foreign=Invoke-DevlogPreview $fresh '999999999999999999'
 Assert ((Get-StandingDecision $policy (Read-CheckpointEvent $fresh) $foreign) -eq 'scope_mismatch') 'Other channel refused'
 $watch=Join-Path $PSScriptRoot 'Watch-Devlogs.ps1'
 $output=& pwsh -NoProfile -File $watch -Once -TestInbox $inbox -TestPolicy $policyPath 2>&1|Out-String
 Assert ($LASTEXITCODE -eq 0 -and $output -match 'approved_standing_verified_checkpoint' -and $output -match 'approved_initial' -and $output -match 'old_checkpoint_not_authorized' -and $output -match 'simulated_never_send' -and $output -match 'DRY-RUN') 'Automatic watcher evaluates events offline'
 $output=& pwsh -NoProfile -File $watch -Live -Once -TestInbox $inbox -TestPolicy $policyPath 2>&1|Out-String
 Assert ($LASTEXITCODE -ne 0) 'Live test inbox/policy override forbidden'
 $p.enabled=$false;$p|ConvertTo-Json|Set-Content -LiteralPath $policyPath -Encoding UTF8
 Assert ((Get-StandingDecision (Read-StandingPolicy $policyPath) (Read-CheckpointEvent $fresh) $freshPreview) -eq 'disabled_or_expired') 'Manual disable blocks subsequent messages'
 $p.enabled=$true;$p.approvedAtUtc=$now.AddDays(-2).ToString('o');$p.expiresAtUtc=$now.AddDays(-1).ToString('o');$p|ConvertTo-Json|Set-Content -LiteralPath $policyPath -Encoding UTF8
 Assert ((Get-StandingDecision (Read-StandingPolicy $policyPath) (Read-CheckpointEvent $fresh) $freshPreview) -eq 'disabled_or_expired') 'Expired standing policy blocks subsequent messages'
 # Owner revoked all mentions. No network or credentials accessed.
 $role='1558501072304214076';$chosen='1585292807156015214'
 $blocked=$false;try{Invoke-DevlogPreview $fresh $chosen '' $role|Out-Null}catch{$blocked=$true};Assert $blocked 'Role mention refused'
 $blocked=$false;try{Invoke-DevlogPreview $fresh $chosen '123456789012345678' ''|Out-Null}catch{$blocked=$true};Assert $blocked 'User mention refused'
 $unpinged=Invoke-DevlogPreview $fresh $chosen
 Assert (!$unpinged.Payload.Contains('content') -and @($unpinged.Payload.allowed_mentions.roles).Count -eq 0 -and @($unpinged.Payload.allowed_mentions.users).Count -eq 0 -and @($unpinged.Payload.allowed_mentions.parse).Count -eq 0 -and $unpinged.Payload.flags -eq 4096) 'No content mentions; notifications suppressed'
 $p.channelId=$chosen;$p.mentionUserId='';$p.mentionRoleId='';$p.initialHash=(Invoke-DevlogPreview $initial $chosen).ApprovedContentSha256
 $p.approvedAtUtc=$now.AddMinutes(-1).ToString('o');$p.expiresAtUtc=$now.AddDays(1).ToString('o');$p|ConvertTo-Json|Set-Content -LiteralPath $policyPath -Encoding UTF8
 Assert ((Get-StandingDecision (Read-StandingPolicy $policyPath) (Read-CheckpointEvent $fresh) $unpinged) -eq 'approved_standing_verified_checkpoint') 'No-ping standing policy works'
 $p.mentionRoleId=$role;$p|ConvertTo-Json|Set-Content -LiteralPath $policyPath -Encoding UTF8
 $blocked=$false;try{Read-StandingPolicy $policyPath|Out-Null}catch{$blocked=$true};Assert $blocked 'Stale role-enabled standing policy refused'
 Write-Host '17 standing-mode offline checks passed; no policy enabled, no Discord calls.'
}finally{
 foreach($name in 'test-initial.json','test-fresh.json','test-old.json','test-simulated.json','test-invalid.json'){
  $f=Join-Path $inbox $name;if(Test-Path -LiteralPath $f){Remove-Item -LiteralPath $f -Force}
 }
 if(Test-Path -LiteralPath $policyPath){Remove-Item -LiteralPath $policyPath -Force}
}