#Requires -Version 7.0
[CmdletBinding()]
param(
 [Parameter(Mandatory)][string]$ChannelId,
 [Parameter(Mandatory)][string]$InitialManifest,
 [Parameter(Mandatory)][string]$ApproveSha256,
 [string]$MentionUserId,
 [string]$MentionRoleId,
 [ValidateRange(1,90)][int]$Days=30,
 [switch]$ContinueAfterBackfill
)
$ErrorActionPreference='Stop'
Import-Module (Join-Path $PSScriptRoot 'Devlog-Standing.psm1') -Force
$paths=Get-DevlogPaths
if($ChannelId -notmatch '^\d{16,22}$' -or $ApproveSha256 -notmatch '^[a-fA-F0-9]{64}$'){throw 'Channel ID hoặc hash không hợp lệ.'}
$event=Read-CheckpointEvent $InitialManifest
if($event.Simulated){throw 'Không cho phép bật posting thật từ demo mô phỏng.'}
$preview=Invoke-DevlogPreview $InitialManifest $ChannelId $MentionUserId $MentionRoleId
if($preview.ApprovedContentSha256 -ne $ApproveSha256.ToLowerInvariant()){throw 'Preview không trùng hash mà người dùng đã duyệt.'}
$cfg=Join-Path $paths.State 'channel.json';$secret=Join-Path $paths.State 'webhook.dpapi'
if(!(Test-Path -LiteralPath $cfg) -or !(Test-Path -LiteralPath $secret)){throw 'Hãy cấu hình webhook cục bộ trước.'}
$config=Get-Content -LiteralPath $cfg -Raw|ConvertFrom-Json -AsHashtable
if($config.channelId -ne $ChannelId){throw 'Kênh cấu hình khác kênh đã chọn.'}
Write-Host "Standing scope: $($paths.Scope)"
Write-Host "Kênh: $($config.label) ($ChannelId); thời hạn $Days ngày."
Write-Host "Chỉ checkpoint Minecraft Rust Native 26.4.1 đã kiểm chứng, template cố định, ảnh QA, không @everyone/release/general messages."
Write-Host "Mention được phép: user=$MentionUserId role=$MentionRoleId"
Write-Host "Checkpoint đầu: $($preview.Checkpoint), SHA256 $($preview.ApprovedContentSha256)"
$confirm=Read-Host "Chỉ khi bạn đã duyệt nội dung đầu và cho phép tự đăng tiếp đúng phạm vi, gõ ENABLE $ChannelId"
if($confirm -cne "ENABLE $ChannelId"){throw 'Không bật: chưa được xác nhận standing.'}
$now=[DateTime]::UtcNow
$includeSince=$now
if($ContinueAfterBackfill){
 # Continue only from the already-sent final approved historical record; no arbitrary backdating.
 $record=Join-Path (Join-Path $paths.State 'ledger') "$ChannelId-$($preview.Checkpoint).json"
 if(!(Test-Path -LiteralPath $record -PathType Leaf)){throw 'Chưa có receipt hoàn tất backfill; không mở rộng mốc thời gian.'}
 $receipt=Get-Content -Raw -LiteralPath $record|ConvertFrom-Json -AsHashtable
 if($receipt.state -ne 'sent' -or $receipt.channelId -ne $ChannelId -or $receipt.fingerprint -ne $preview.ApprovedContentSha256){throw 'Receipt cuối backfill không khớp; không tiếp tục.'}
 if(!$receipt.Contains('receipt') -or $receipt.receipt.imagesMatch -ne $true -or $receipt.receipt.contentMatch -ne $true -or $receipt.receipt.rolesMatch -ne $true -or $receipt.receipt.usersMatch -ne $true -or $receipt.receipt.mentionEveryone -ne $false){throw 'Checkpoint cuối chưa đủ receipt verified.'}
 $includeSince=$event.VerifiedAt
}
$policy=[ordered]@{enabled=$true;template=$paths.Template;scope=$paths.Scope;channelId=$ChannelId;mentionUserId=$MentionUserId;mentionRoleId=$MentionRoleId;approvedAtUtc=$now.ToString('o');includeVerifiedSinceUtc=$includeSince.ToString('o');expiresAtUtc=$now.AddDays($Days).ToString('o');initialCheckpoint=$preview.Checkpoint;initialHash=$preview.ApprovedContentSha256}
[IO.Directory]::CreateDirectory($paths.State)|Out-Null
$tmp="$($paths.Policy).tmp"
$policy|ConvertTo-Json|Set-Content -LiteralPath $tmp -Encoding UTF8
Move-Item -LiteralPath $tmp -Destination $paths.Policy -Force
Write-Host 'Đã bật policy cục bộ. Chưa gọi Discord. Watcher phải chạy -Live mới đăng; nó sẽ kiểm đúng channel trước khi gửi.'