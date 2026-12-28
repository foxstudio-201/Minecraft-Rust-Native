#Requires -Version 7.0
Set-StrictMode -Version Latest
$ErrorActionPreference='Stop'
$script:Project=[IO.Path]::GetFullPath((Join-Path $PSScriptRoot '..\..'))
$script:State=Join-Path ([Environment]::GetFolderPath('LocalApplicationData')) 'MinecraftRustDevlog'
$script:Inbox=Join-Path $script:Project 'qa\discord-devlog-events'
$script:Template='native-26.4.1-verified-checkpoint-v1'
$script:Scope='minecraft-rust-native-26.4.1-verified-dev-checkpoints-only'
function Get-DevlogPaths { [pscustomobject]@{Project=$script:Project;State=$script:State;Inbox=$script:Inbox;Policy=(Join-Path $script:State 'standing-policy.json');Template=$script:Template;Scope=$script:Scope} }
function Assert-PlainPath([string]$path,[switch]$Directory) {
 $item=Get-Item -LiteralPath $path -Force
 if (($item.Attributes -band [IO.FileAttributes]::ReparsePoint) -ne 0 -or ($Directory -and !$item.PSIsContainer) -or (!$Directory -and $item.PSIsContainer)) {throw 'Từ chối symlink/junction hoặc loại tệp không hợp lệ.'}
}
function Read-CheckpointEvent([string]$Path,[switch]$RequireFileName) {
 Assert-PlainPath $Path
 if ((Get-Item -LiteralPath $Path).Length -gt 64KB) {throw 'Manifest event quá 64 KiB.'}
 $m=Get-Content -LiteralPath $Path -Raw -Encoding UTF8|ConvertFrom-Json -AsHashtable -DateKind String
 $allowed=@('schemaVersion','eventType','verified','verifiedAtUtc','checkpoint','version','status','summary','tests','limitations','attachments','simulated')
 foreach($key in $m.Keys){if($key -notin $allowed){throw "Trường event không thuộc contract: $key"}}
 foreach($required in ($allowed|Where-Object {$_ -ne 'simulated'})){if(!$m.Contains($required)){throw "Thiếu trường event: $required"}}
 if($m.schemaVersion -ne 1 -or $m.eventType -ne 'verified_checkpoint' -or $m.verified -isnot [bool] -or !$m.verified){throw 'Chỉ nhận event checkpoint đã được kiểm chứng theo schema v1.'}
 if($m.checkpoint -isnot [string] -or $m.checkpoint -notmatch '^[A-Za-z0-9][A-Za-z0-9._-]{0,79}$'){throw 'Checkpoint ID sai.'}
 if($RequireFileName -and ([IO.Path]::GetFileName($Path) -cne "$($m.checkpoint).json")){throw 'Tên file phải trùng checkpoint ID.'}
 if($m.version -isnot [string] -or $m.version -notmatch '^26\.4\.1(?:[-+.][A-Za-z0-9.-]+)?$'){throw 'Version nằm ngoài dự án được duyệt.'}
 if($m.status -notin 'checkpoint','blocked'){throw 'Event tự động chỉ dùng checkpoint hoặc blocked, không gửi in-progress/release.'}
 if($m.verifiedAtUtc -isnot [string] -or $m.verifiedAtUtc -notmatch '(Z|\+00:00)$'){throw 'verifiedAtUtc phải là ISO-8601 UTC.'}
 $date=[DateTimeOffset]::MinValue
 if(![DateTimeOffset]::TryParse($m.verifiedAtUtc,[ref]$date) -or $date.UtcDateTime -gt [DateTime]::UtcNow.AddMinutes(5)){throw 'Thời điểm kiểm chứng không hợp lệ.'}
 if($null -eq $m.attachments -or @($m.attachments).Count -lt 1 -or @($m.attachments).Count -gt 4){throw 'Event cần 1–4 ảnh QA gắn nhãn thật.'}
 foreach($a in $m.attachments){
  if($a -isnot [System.Collections.IDictionary] -or $a.Keys.Count -ne 2 -or !$a.Contains('path') -or !$a.Contains('label')){throw 'Attachment chỉ có path và label.'}
 }
 if($m.Contains('simulated') -and $m.simulated -isnot [bool]){throw 'simulated phải là boolean.'}
 return [pscustomobject]@{Manifest=$m;VerifiedAt=$date.UtcDateTime;Simulated=($m.Contains('simulated') -and $m.simulated)}
}
function Invoke-DevlogPreview([string]$Manifest,[string]$ChannelId,[string]$MentionUserId,[string]$MentionRoleId) {
 if($ChannelId -notmatch '^\d{16,22}$'){throw 'Channel ID sai hoặc chưa duyệt.'}
  $mentionArgs=@()
 if($MentionUserId){$mentionArgs+=@('-MentionUserId',$MentionUserId)}
 if($MentionRoleId){$mentionArgs+=@('-MentionRoleId',$MentionRoleId)}
 $output=& pwsh -NoProfile -File (Join-Path $PSScriptRoot 'Publish-Devlog.ps1') -Manifest $Manifest -ChannelId $ChannelId @mentionArgs 2>&1|Out-String
 if($LASTEXITCODE -ne 0){throw 'Manifest/ảnh không qua kiểm tra dry-run. Không gửi.'}
 $preview=$output|ConvertFrom-Json -AsHashtable -DateKind String
 if($preview.Mode -ne 'DRY-RUN - NO NETWORK' -or $preview.ChannelId -ne $ChannelId -or $preview.ApprovedContentSha256 -notmatch '^[a-f0-9]{64}$'){throw 'Payload preview không hợp lệ.'}
 return $preview
}
function Read-StandingPolicy([string]$Path) {
 Assert-PlainPath $Path
 $p=Get-Content -LiteralPath $Path -Raw|ConvertFrom-Json -AsHashtable -DateKind String
 $keys=@('enabled','template','scope','channelId','approvedAtUtc','expiresAtUtc','initialCheckpoint','initialHash')
 foreach($key in $keys){if(!$p.Contains($key)){throw 'Chính sách standing không hợp lệ.'}}
 foreach($key in 'mentionUserId','mentionRoleId'){
   if(!$p.Contains($key)){$p[$key]=''}
   if($p[$key] -isnot [string] -or ($p[$key] -and $p[$key] -notmatch '^\d{16,22}$')){throw 'Mention ID standing không hợp lệ.'}
 }
 if($p.mentionUserId -or $p.mentionRoleId){throw 'Discord mentions are disabled by owner request.'}
 if($p.mentionUserId -and $p.mentionUserId -eq $p.mentionRoleId){throw 'Mention user và role trùng ID.'}
 if($p.enabled -isnot [bool] -or $p.template -ne $script:Template -or $p.scope -ne $script:Scope -or $p.channelId -notmatch '^\d{16,22}$' -or $p.initialCheckpoint -notmatch '^[A-Za-z0-9][A-Za-z0-9._-]{0,79}$' -or $p.initialHash -notmatch '^[a-f0-9]{64}$'){throw 'Chính sách standing không đúng phạm vi/template.'}
 $approved=[DateTimeOffset]::Parse($p.approvedAtUtc).UtcDateTime
 $expires=[DateTimeOffset]::Parse($p.expiresAtUtc).UtcDateTime
 if(($expires-$approved).TotalDays -gt 90.01 -or $expires -le $approved -or $approved -gt [DateTime]::UtcNow.AddMinutes(5)){throw 'Thời hạn standing không hợp lệ.'}
 $includeSince=if($p.Contains('includeVerifiedSinceUtc')){[DateTimeOffset]::Parse($p.includeVerifiedSinceUtc).UtcDateTime}else{$approved}
 if($includeSince -gt $approved){throw 'Mốc tiếp tục ngoài phạm vi thời gian standing.'}
 return [pscustomobject]@{Data=$p;ApprovedAt=$approved;IncludeSince=$includeSince;ExpiresAt=$expires;Active=($p.enabled -and $expires -gt [DateTime]::UtcNow)}
}
function Get-StandingDecision($Policy,$Event,$Preview) {
 if(!$Policy.Active){return 'disabled_or_expired'}
 if($Event.Simulated){return 'simulated_never_send'}
 if($Preview.ChannelId -ne $Policy.Data.channelId -or $Preview.Checkpoint -ne $Event.Manifest.checkpoint){return 'scope_mismatch'}
 $expectedUsers=@(if($Policy.Data.mentionUserId){$Policy.Data.mentionUserId})
 $expectedRoles=@(if($Policy.Data.mentionRoleId){$Policy.Data.mentionRoleId})
 $actual=$Preview.Payload.allowed_mentions
 if(@($actual.parse).Count -ne 0 -or ((@($actual.users)-join ',') -cne ($expectedUsers-join ',')) -or ((@($actual.roles)-join ',') -cne ($expectedRoles-join ','))){return 'mention_scope_mismatch'}
 $expectedContent=@(if($Policy.Data.mentionUserId){"<@$($Policy.Data.mentionUserId)>"};if($Policy.Data.mentionRoleId){"<@&$($Policy.Data.mentionRoleId)>"}) -join ' '
 $actualContent=if($Preview.Payload.Contains('content')){$Preview.Payload.content}else{''}
 if($actualContent -cne $expectedContent){return 'mention_scope_mismatch'}
 if($Event.Manifest.checkpoint -eq $Policy.Data.initialCheckpoint) {
  if($Preview.ApprovedContentSha256 -eq $Policy.Data.initialHash){return 'approved_initial'}
  return 'initial_content_changed'
 }
 if($Event.VerifiedAt -le $Policy.IncludeSince){return 'old_checkpoint_not_authorized'}
 return 'approved_standing_verified_checkpoint'
}
Export-ModuleMember -Function Get-DevlogPaths,Assert-PlainPath,Read-CheckpointEvent,Invoke-DevlogPreview,Read-StandingPolicy,Get-StandingDecision