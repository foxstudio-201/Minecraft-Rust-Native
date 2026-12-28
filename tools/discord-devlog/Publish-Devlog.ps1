#Requires -Version 7.0
[CmdletBinding()]
param(
 [Parameter(Mandatory)][string]$Manifest,
 [string]$ChannelId,
 [string]$MentionUserId,
 [string]$MentionRoleId,
 [switch]$Publish,
 [string]$ApproveSha256
)
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
$project = [IO.Path]::GetFullPath((Join-Path $PSScriptRoot '..\..'))
$qa = [IO.Path]::GetFullPath((Join-Path $project 'qa'))
$state = Join-Path ([Environment]::GetFolderPath('LocalApplicationData')) 'MinecraftRustDevlog'

function Require-Text([object]$v,[string]$name,[int]$max) {
 if ($v -isnot [string] -or [string]::IsNullOrWhiteSpace($v) -or $v.Length -gt $max) {throw "Trường ${name} phải là văn bản 1–${max} ký tự."}
 if ($v -match '(?i)https?://(?:www\.)?(?:discord(?:app)?\.com)/api(?:/v\d+)?/webhooks/' -or $v -match '[\x00-\x08\x0b\x0c\x0e-\x1f]') {throw "Trường ${name} không được chứa webhook URL hoặc ký tự điều khiển."}
 return $v.Trim()
}
function Require-List($v,[string]$name,[int]$maxItems) {
 if ($v -is [string] -or $null -eq $v -or @($v).Count -lt 1 -or @($v).Count -gt $maxItems) {throw "Trường ${name} cần 1–${maxItems} mục."}
 $rows = foreach ($item in $v) { Require-Text $item $name 200 }
 $joined = ($rows | ForEach-Object { "• $_" }) -join "`n"
 if ($joined.Length -gt 1024) {throw "Trường ${name} quá dài (tối đa 1024 ký tự sau định dạng)."}
 return $joined
}
function Get-Hash([byte[]]$bytes) {
 return [Convert]::ToHexString([Security.Cryptography.SHA256]::HashData($bytes)).ToLowerInvariant()
}
function Assert-NotReparse([string]$path) {
 $entry = Get-Item -LiteralPath $path -Force
 if (($entry.Attributes -band [IO.FileAttributes]::ReparsePoint) -ne 0) {throw 'Không cho phép symlink, junction hoặc reparse point.'}
}
function Read-Attachment($item,[int]$index) {
 $label = Require-Text $item.label 'attachments.label' 80
 $relative = Require-Text $item.path 'attachments.path' 240
 if ([IO.Path]::IsPathRooted($relative) -or $relative -match '[:\x00]' -or ($relative -split '[\\/]') -contains '..' -or ($relative -split '[\\/]') -contains '.') {
   throw 'Từ chối đường dẫn tuyệt đối, traversal hoặc alternate data stream.'
 }
 $full = [IO.Path]::GetFullPath((Join-Path $qa $relative))
 $prefix = $qa.TrimEnd([IO.Path]::DirectorySeparatorChar) + [IO.Path]::DirectorySeparatorChar
 if (!$full.StartsWith($prefix,[StringComparison]::OrdinalIgnoreCase)) {throw 'Tệp nằm ngoài thư mục QA của dự án.'}
 Assert-NotReparse $qa
 $current = $qa
 foreach ($part in ($relative -split '[\\/]')) {
   if ([string]::IsNullOrWhiteSpace($part)) {throw 'Đường dẫn không hợp lệ.'}
   $current = Join-Path $current $part
   Assert-NotReparse $current
 }
 $f = Get-Item -LiteralPath $full -Force
 if ($f.PSIsContainer -or $f.Length -lt 12 -or $f.Length -gt 8MB) {throw 'Tệp ảnh phải từ 12 byte đến 8 MiB.'}
 $ext = $f.Extension.ToLowerInvariant()
 if ($ext -notin '.png','.jpg','.jpeg','.webp') {throw 'Chỉ hỗ trợ PNG, JPG, JPEG, WebP.'}
 # Read once; the approved fingerprint and sent data refer to these same immutable bytes.
 $bytes = [IO.File]::ReadAllBytes($full)
 if ($bytes.Length -gt 8MB -or $bytes.Length -lt 12) {throw 'Tệp đã thay đổi hoặc quá lớn.'}
 $valid = switch ($ext) {
  '.png' { [Convert]::ToHexString($bytes[0..7]) -eq '89504E470D0A1A0A' }
  '.jpg' { $bytes[0] -eq 255 -and $bytes[1] -eq 216 -and $bytes[2] -eq 255 }
  '.jpeg' { $bytes[0] -eq 255 -and $bytes[1] -eq 216 -and $bytes[2] -eq 255 }
  '.webp' { [Text.Encoding]::ASCII.GetString($bytes,0,4) -eq 'RIFF' -and [Text.Encoding]::ASCII.GetString($bytes,8,4) -eq 'WEBP' }
 }
 if (!$valid) {throw 'Magic bytes không khớp định dạng ảnh.'}
 $slug = ($label.Normalize([Text.NormalizationForm]::FormD) -replace '\p{Mn}','' -replace '[^A-Za-z0-9]+','-').Trim('-').ToLowerInvariant()
 if ($slug.Length -gt 48) {$slug=$slug.Substring(0,48)}
 if (!$slug) {$slug='screenshot'}
 $filename = '{0:d2}-{1}{2}' -f ($index+1),$slug,$ext
 $mime = if($ext -eq '.png'){'image/png'}elseif($ext -eq '.webp'){'image/webp'}else{'image/jpeg'}
 return [ordered]@{Id=$index;Label=$label;Filename=$filename;Mime=$mime;Bytes=$bytes;Sha256=(Get-Hash $bytes);RelativePath=$relative}
}
function Get-DiscordReceipt($result,$payload,$attachments,[string]$channel,[string]$mentionUser,[string]$mentionRole) {
 $expectedRole=@(if($mentionRole){$mentionRole});$expectedUser=@(if($mentionUser){$mentionUser})
 $roleIds=@($result.mention_roles|Where-Object {$_});$userIds=@($result.mentions|ForEach-Object {$_.id}|Where-Object {$_})
 $everyone=if($result.Contains('mention_everyone')){[bool]$result.mention_everyone}else{$null}
 $expectedContent=if($payload.Contains('content')){$payload.content}else{''}
 $contentMatch=$result.content -ceq $expectedContent -and @($result.embeds).Count -eq @($payload.embeds).Count
 if($contentMatch){
  for($i=0;$i -lt $payload.embeds.Count;$i++){
   $want=$payload.embeds[$i];$got=$result.embeds[$i]
   if($want.title -cne $got.title){$contentMatch=$false;break}
   if($want.Contains('description') -and $want.description -cne $got.description){$contentMatch=$false;break}
   if($want.Contains('fields')){
    if(@($want.fields).Count -ne @($got.fields).Count){$contentMatch=$false;break}
    for($j=0;$j -lt $want.fields.Count;$j++){
     if($want.fields[$j].name -cne $got.fields[$j].name -or $want.fields[$j].value -cne $got.fields[$j].value){$contentMatch=$false;break}
    }
   }
  }
 }
 $details=@(foreach($a in $attachments){
  $embedMatch=$false;$fileMatch=$false;$w=$null;$h=$null;$embedAttachmentId=$null;$returnedAttachmentId=$null
  if($a.Mime -eq 'image/png' -and $a.Bytes.Length -gt 24){$w=[Net.IPAddress]::NetworkToHostOrder([BitConverter]::ToInt32($a.Bytes,16));$h=[Net.IPAddress]::NetworkToHostOrder([BitConverter]::ToInt32($a.Bytes,20))}
  foreach($e in @($result.embeds)){
   if($e.title -cne $a.Label -or !$e.Contains('image')){continue}
   $img=$e.image; $parsed=$null
   if(![Uri]::TryCreate($img.url,[UriKind]::Absolute,[ref]$parsed)){continue}
   $name=[Uri]::UnescapeDataString([IO.Path]::GetFileName($parsed.AbsolutePath))
   $dimensionsOk=($img.width -gt 0 -and $img.height -gt 0 -and ($null -eq $w -or $img.width -eq $w) -and ($null -eq $h -or $img.height -eq $h))
   if($parsed.Scheme -eq 'https' -and $parsed.Host -in 'cdn.discordapp.com','media.discordapp.net' -and $parsed.AbsolutePath.StartsWith("/attachments/$channel/") -and $name -ceq $a.Filename -and $dimensionsOk -and $img.proxy_url){$embedMatch=$true;$parts=$parsed.AbsolutePath.Trim('/').Split('/');if($parts.Count -eq 4 -and $parts[0] -eq 'attachments' -and $parts[1] -eq $channel -and $parts[2] -match '^\d{16,22}$'){$embedAttachmentId=$parts[2]};break}
  }
  foreach($f in @($result.attachments)){
   if($null -eq $f){continue}
   if($f.filename -ceq $a.Filename -and $f.size -eq $a.Bytes.Length){$fileMatch=$true;if([string]$f.id -match '^\d{16,22}$'){$returnedAttachmentId=[string]$f.id};break}
  }
  $locatorMismatch=($embedAttachmentId -and $returnedAttachmentId -and $embedAttachmentId -cne $returnedAttachmentId);$attachmentId=if(!$locatorMismatch){if($returnedAttachmentId){$returnedAttachmentId}else{$embedAttachmentId}}else{$null};$sha=[Convert]::ToHexString([Security.Cryptography.SHA256]::HashData([byte[]]$a.Bytes));[ordered]@{filename=$a.Filename;attachmentId=$attachmentId;attachmentIdMismatch=[bool]$locatorMismatch;sha256=$sha;embedVerified=$embedMatch;attachmentVerified=$fileMatch;verified=($embedMatch -or $fileMatch);expectedWidth=$w;expectedHeight=$h}
 })
 $count=@($details|Where-Object {$_.verified}).Count
 return [ordered]@{
   attachmentsReturned=@($result.attachments).Count;attachmentsExpected=$attachments.Count
   attachmentCountMatches=(@($result.attachments).Count -eq $attachments.Count)
   imagesVerified=$count;imagesExpected=$attachments.Count;imagesMatch=($count -eq $attachments.Count);imageDetails=$details;durableImageLocatorsMatch=(@($details|Where-Object {$_.verified -and $_.attachmentId -and !$_.attachmentIdMismatch}).Count -eq $attachments.Count)
   contentMatch=$contentMatch
   roleIdsReturned=$roleIds;expectedRoleIds=$expectedRole
   rolesMatch=($result.Contains('mention_roles') -and (($roleIds-join ',') -ceq ($expectedRole-join ',')))
   userIdsReturned=$userIds;expectedUserIds=$expectedUser
   usersMatch=($result.Contains('mentions') -and (($userIds-join ',') -ceq ($expectedUser-join ',')))
   mentionEveryone=$everyone
 }
}
if ($MentionUserId -or $MentionRoleId) {throw 'Discord mentions are disabled by owner request.'}
if (($MentionUserId -or $MentionRoleId) -and !$ChannelId) {throw 'Mention cần ChannelId đã chọn.'}
foreach($id in @($MentionUserId,$MentionRoleId)){if($id -and $id -notmatch '^\d{16,22}$'){throw 'Mention ID không hợp lệ.'}}
if($MentionUserId -and $MentionUserId -eq $MentionRoleId){throw 'Một ID không được dùng đồng thời cho user và role.'}
if ($ChannelId -and $ChannelId -notmatch '^\d{16,22}$') {throw 'Channel ID Discord không hợp lệ.'}
if ($Publish -and (!$ChannelId -or $ApproveSha256 -notmatch '^[a-fA-F0-9]{64}$')) {throw 'Muốn gửi thật phải có ChannelId đã được phê duyệt và hash dry-run.'}
$manifestPath = [IO.Path]::GetFullPath($Manifest)
if ((Get-Item -LiteralPath $manifestPath).Length -gt 64KB) {throw 'Manifest quá lớn (64 KiB).'}
$m = Get-Content -Raw -LiteralPath $manifestPath -Encoding UTF8 | ConvertFrom-Json -AsHashtable
$checkpoint = Require-Text $m.checkpoint 'checkpoint' 80
if ($checkpoint -notmatch '^[A-Za-z0-9][A-Za-z0-9._-]{0,79}$') {throw 'Checkpoint ID không hợp lệ.'}
$version = Require-Text $m.version 'version' 80
if ($version -notmatch '^26\.4\.1(?:[-+.][A-Za-z0-9.-]+)?$') {throw 'Chỉ dùng cho dự án Minecraft Rust Native 26.4.1.'}
$status = Require-Text $m.status 'status' 40
if ($status -notin 'in_progress','checkpoint','blocked') {throw 'Đây là devlog. status chỉ nhận in_progress/checkpoint/blocked, không dùng release.'}
$summary = Require-Text $m.summary 'summary' 1200
$tests = Require-List $m.tests 'tests' 8
$limitations = Require-List $m.limitations 'limitations' 8
$simulated = $m.Contains('simulated') -and $m.simulated -eq $true
$attachments = @()
if ($m.Contains('attachments') -and $m.attachments) {
 if (@($m.attachments).Count -gt 4) {throw 'Tối đa 4 ảnh mỗi thông báo.'}
 $i=0;foreach($item in $m.attachments){$attachments += Read-Attachment $item $i; $i++}
}
if ((($attachments | ForEach-Object {$_.Bytes.Length} | Measure-Object -Sum).Sum) -gt 20MB) {throw 'Tổng dữ liệu đính kèm vượt 20 MiB.'}
$title = if ($simulated) {"MÔ PHỎNG — Minecraft Rust Native ${version}"} else {"Minecraft Rust Native ${version} — Devlog"}
$payload = [ordered]@{
 username='Minecraft Rust Native Devlog';flags=4096;allowed_mentions=[ordered]@{parse=@();users=@();roles=@();replied_user=$false}
 embeds=@([ordered]@{
   title=$title;description=$summary;color=if($status -eq 'blocked'){15158332}else{3066993}
   fields=@([ordered]@{name='Trạng thái';value=("DEV / "+$status);inline=$true},[ordered]@{name='Checkpoint';value=$checkpoint;inline=$true},[ordered]@{name='Kiểm tra đã thực hiện';value=$tests;inline=$false},[ordered]@{name='Giới hạn / chưa xác minh';value=$limitations;inline=$false})
   footer=[ordered]@{text='Không phải bản phát hành. Ảnh và kết quả chỉ thuộc checkpoint này.'}
 })
}
if ($attachments.Count) {
 $payload.attachments=@(foreach($a in $attachments){[ordered]@{id=$a.Id;filename=$a.Filename;description=$a.Label}})
 foreach ($a in $attachments) {
  $payload.embeds += [ordered]@{title=$a.Label;image=[ordered]@{url=("attachment://"+$a.Filename)};color=3066993}
 }
}
$payloadJson = $payload | ConvertTo-Json -Depth 14 -Compress
$fingerprintMaterial = [ordered]@{ChannelId=if($ChannelId){$ChannelId}else{'unselected'};Payload=$payload;Files=@(foreach($a in $attachments){[ordered]@{name=$a.Filename;sha256=$a.Sha256}})}
$fingerprint = Get-Hash ([Text.Encoding]::UTF8.GetBytes(($fingerprintMaterial|ConvertTo-Json -Depth 20 -Compress)))
$preview = [ordered]@{Mode=if($Publish){'PUBLISH'}else{'DRY-RUN - NO NETWORK'};Checkpoint=$checkpoint;ChannelId=if($ChannelId){$ChannelId}else{'unselected'};ApprovedContentSha256=$fingerprint;Payload=$payload;Images=@(foreach($a in $attachments){[ordered]@{label=$a.Label;name=$a.Filename;pathFromQA=$a.RelativePath;bytes=$a.Bytes.Length;sha256=$a.Sha256}})}
if (!$Publish) {$preview|ConvertTo-Json -Depth 20;exit 0}
if ($simulated) {throw 'Manifest mô phỏng không được phép gửi thật.'}
if ($fingerprint -ne $ApproveSha256.ToLowerInvariant()) {throw 'Hash không khớp bản preview đã phê duyệt. Dry-run và xác nhận lại trước khi gửi.'}

# No webhook credential is loaded and no network is used before all approval checks.
$cfgPath=Join-Path $state 'channel.json'
$secretPath=Join-Path $state 'webhook.dpapi'
if (!(Test-Path -LiteralPath $cfgPath) -or !(Test-Path -LiteralPath $secretPath)){throw 'Chưa cấu hình webhook cục bộ. Chạy Configure-Webhook.ps1.'}
$config=Get-Content -Raw -LiteralPath $cfgPath|ConvertFrom-Json -AsHashtable
if ($config.channelId -ne $ChannelId) {throw 'ChannelId được phê duyệt khác cấu hình cục bộ.'}
$secure=(Get-Content -Raw -LiteralPath $secretPath).Trim()|ConvertTo-SecureString
$ptr=[Runtime.InteropServices.Marshal]::SecureStringToBSTR($secure)
try{$uriText=[Runtime.InteropServices.Marshal]::PtrToStringBSTR($ptr)}finally{[Runtime.InteropServices.Marshal]::ZeroFreeBSTR($ptr)}
if ($uriText -notmatch '^https://discord\.com/api(?:/v10)?/webhooks/\d{16,22}/[A-Za-z0-9_-]{40,200}$') {throw 'Webhook URL không đúng định dạng Discord chính thức.'}
$baseUri=[Uri]$uriText
$ledger=Join-Path $state 'ledger'
[IO.Directory]::CreateDirectory($ledger)|Out-Null
$lockPath=Join-Path $ledger 'publisher.lock'
$lock=[IO.File]::Open($lockPath,[IO.FileMode]::OpenOrCreate,[IO.FileAccess]::ReadWrite,[IO.FileShare]::None)
try {
 $recordPath=Join-Path $ledger ("$ChannelId-$checkpoint.json")
 if (Test-Path -LiteralPath $recordPath) {
  $record=Get-Content -Raw -LiteralPath $recordPath|ConvertFrom-Json -AsHashtable
  if ($record.state -eq 'sent' -and $record.fingerprint -eq $fingerprint) {
   [ordered]@{status='already_sent';checkpoint=$checkpoint;messageId=$record.messageId;channelId=$ChannelId;receipt=$record.receipt}|ConvertTo-Json -Depth 8;exit 0
  }
  throw 'Checkpoint đã được gửi, thay đổi nội dung hoặc đang pending. Kiểm tra Discord thủ công; không tự gửi trùng.'
 }
 $handler=[Net.Http.HttpClientHandler]::new();$handler.AllowAutoRedirect=$false
 $client=[Net.Http.HttpClient]::new($handler);$client.Timeout=[TimeSpan]::FromSeconds(45)
 $client.DefaultRequestHeaders.UserAgent.ParseAdd('MinecraftRustDevlog/1.0')
 try{
  # Authorized publish can verify the selected channel via token endpoint before making a post.
  try{$check=$client.GetAsync($baseUri).GetAwaiter().GetResult()}catch{throw 'Không thể xác minh webhook Discord; không gửi.'}
  try {
   if(!$check.IsSuccessStatusCode){throw ("Không xác minh được webhook (HTTP "+[int]$check.StatusCode+").")}
   try{$details=$check.Content.ReadAsStringAsync().GetAwaiter().GetResult()|ConvertFrom-Json -AsHashtable}catch{throw "Phản hồi xác minh Discord không hợp lệ; không gửi."}
   if ($details.channel_id -ne $ChannelId -or $details.type -ne 1){throw 'Webhook không đúng channel đã phê duyệt hoặc không phải incoming webhook.'}
  } finally {$check.Dispose()}
  $pending=[ordered]@{state='pending';channelId=$ChannelId;checkpoint=$checkpoint;fingerprint=$fingerprint;utc=[DateTime]::UtcNow.ToString('o')}
  $pending|ConvertTo-Json|Set-Content -LiteralPath $recordPath -Encoding UTF8
  $multi=[Net.Http.MultipartFormDataContent]::new()
  try{
   $multi.Add([Net.Http.StringContent]::new($payloadJson,[Text.Encoding]::UTF8,'application/json'),'payload_json')
   foreach($a in $attachments){
    $part=[Net.Http.ByteArrayContent]::new([byte[]]$a.Bytes)
    $part.Headers.ContentType=[Net.Http.Headers.MediaTypeHeaderValue]::new($a.Mime)
    $multi.Add($part,"files[$($a.Id)]",$a.Filename)
   }
   try{$response=$client.PostAsync([Uri]($uriText+'?wait=true'),$multi).GetAwaiter().GetResult()}catch{throw 'Kết quả gửi chưa xác định (mạng/timeout). Kiểm tra Discord thủ công, không tự gửi lại.'}
   try{
    if(!$response.IsSuccessStatusCode){throw ("Discord trả HTTP "+[int]$response.StatusCode+". Trạng thái pending cần xác minh thủ công.")}
    try{$result=$response.Content.ReadAsStringAsync().GetAwaiter().GetResult()|ConvertFrom-Json -AsHashtable}catch{throw "Phản hồi Discord không đọc được; giữ trạng thái pending."}
    if ($result.channel_id -ne $ChannelId -or $result.id -notmatch '^\d{16,22}$'){throw 'Phản hồi chưa xác minh được ID tin nhắn; giữ pending.'}
    # Discord may consume uploaded attachments into image embeds; verify both representation types.
    $receipt=Get-DiscordReceipt $result $payload $attachments $ChannelId $MentionUserId $MentionRoleId
    $receipt.verificationSource='POST'
    if(!$receipt.imagesMatch -or !$receipt.contentMatch -or !$receipt.rolesMatch -or !$receipt.usersMatch -or $receipt.mentionEveryone -ne $false){
      # GET the same already-created message once, never re-POST.
      Start-Sleep -Seconds 1
      try{
       $checkMessage=$client.GetAsync([Uri]("$uriText/messages/$($result.id)")).GetAwaiter().GetResult()
       try{
        if($checkMessage.IsSuccessStatusCode){
         $verified=$checkMessage.Content.ReadAsStringAsync().GetAwaiter().GetResult()|ConvertFrom-Json -AsHashtable
         if($verified.id -eq $result.id -and $verified.channel_id -eq $ChannelId){
           $receipt=Get-DiscordReceipt $verified $payload $attachments $ChannelId $MentionUserId $MentionRoleId
           $receipt.verificationSource='GET'
         }
        }
       }finally{$checkMessage.Dispose()}
      }catch{# no retry; initial POST already produced message
      }
    }
    $sent=[ordered]@{state='sent';channelId=$ChannelId;checkpoint=$checkpoint;fingerprint=$fingerprint;messageId=$result.id;receipt=$receipt;utc=[DateTime]::UtcNow.ToString('o')}
    $sent|ConvertTo-Json -Depth 8|Set-Content -LiteralPath $recordPath -Encoding UTF8
    [ordered]@{status='sent';checkpoint=$checkpoint;messageId=$result.id;channelId=$ChannelId;receipt=$receipt}|ConvertTo-Json -Depth 8
   } finally {$response.Dispose()}
  } finally {$multi.Dispose()}
 } finally {$client.Dispose();$handler.Dispose()}
} finally {$lock.Dispose();$secure.Dispose();$uriText=$null}
