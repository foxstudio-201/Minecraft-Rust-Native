param([Parameter(Mandatory)][ValidatePattern('^[0-9A-Fa-f]{64}$')][string]$CandidateSha,[Parameter(Mandatory)][ValidatePattern('^[0-9a-f]{40}$')][string]$GitCommit)
$ErrorActionPreference='Stop';[Console]::OutputEncoding=[Text.UTF8Encoding]::new($false);$OutputEncoding=[Console]::OutputEncoding
$r='D:\dev\26.4.1 Rust';$q=$PSScriptRoot;$event="$q\discord-event-19.5.8.json";$channel='1585292807156015214';$checkpoint='native-26.4.1-19.5.8-dev';$state=Join-Path ([Environment]::GetFolderPath('LocalApplicationData')) 'MinecraftRustDevlog';$record=Join-Path $state "ledger\$channel-$checkpoint.json"
if((Get-FileHash "$r\target\release\xyocraft2641.exe").Hash-ne$CandidateSha){throw 'Canonical mismatch'}
$ledger=gc $record -Raw -Encoding utf8|ConvertFrom-Json -AsHashtable;if($ledger.state-ne'sent'-or$ledger.channelId-ne$channel-or$ledger.checkpoint-ne$checkpoint-or$ledger.messageId-notmatch'^\d{16,22}$'){throw 'Actual ledger absent or invalid'}
Import-Module "$r\tools\discord-devlog\Devlog-Standing.psm1" -Force
$preview=Invoke-DevlogPreview $event $channel;if($preview.ApprovedContentSha256-ne$ledger.fingerprint){throw 'Preview and sent fingerprint differ'}
$config=gc (Join-Path $state 'channel.json') -Raw|ConvertFrom-Json -AsHashtable;if($config.channelId-ne$channel){throw 'Wrong webhook destination'}
$secret=(gc (Join-Path $state 'webhook.dpapi') -Raw).Trim()|ConvertTo-SecureString;$ptr=[Runtime.InteropServices.Marshal]::SecureStringToBSTR($secret);try{$uri=[Runtime.InteropServices.Marshal]::PtrToStringBSTR($ptr)}finally{[Runtime.InteropServices.Marshal]::ZeroFreeBSTR($ptr)}
if($uri-notmatch'^https://discord\.com/api(?:/v10)?/webhooks/\d{16,22}/[A-Za-z0-9_-]{40,200}$'){throw 'Invalid API credential'}
$c=[Net.Http.HttpClient]::new();try{$res=$c.GetAsync([Uri]("$uri/messages/$($ledger.messageId)")).GetAwaiter().GetResult();try{if([int]$res.StatusCode-ne200){throw 'Actual receipt GET did not return 200'};$raw=$res.Content.ReadAsByteArrayAsync().GetAwaiter().GetResult();$got=[Text.Encoding]::UTF8.GetString($raw)|ConvertFrom-Json -AsHashtable}finally{$res.Dispose()}}finally{$c.Dispose();$uri=$null}
if($got.id-ne$ledger.messageId-or$got.channel_id-ne$channel){throw 'Actual Discord identity differs'}
$want=$preview.Payload;if([string]$got.content-cne[string]$want.content-or@($got.embeds).Count-ne@($want.embeds).Count){throw 'Content mismatch'}
for($i=0;$i-lt$want.embeds.Count;$i++){$a=$want.embeds[$i];$b=$got.embeds[$i];if($a.title-cne$b.title-or($a.Contains('description')-and$a.description-cne$b.description)){throw 'Embed title or description mismatch'};if($a.Contains('fields')){if(@($a.fields).Count-ne@($b.fields).Count){throw 'Field length mismatch'};for($j=0;$j-lt$a.fields.Count;$j++){if($a.fields[$j].name-cne$b.fields[$j].name-or$a.fields[$j].value-cne$b.fields[$j].value){throw 'Embed field mismatch'}}}}
if(@($got.mention_roles|Where-Object {$_}).Count-or@($got.mentions|Where-Object {$_}).Count-or$got.mention_everyone-ne$false){throw 'Unexpected ping'}
$ids=@();foreach($image in $preview.Images){$matches=@($got.embeds|Where-Object {$_.title-ceq$image.label-and$_.image.url});if($matches.Count-ne1){throw 'Missing actual image label'};$u=[Uri]$matches[0].image.url;$parts=$u.AbsolutePath.Split('/');if($parts.Length-lt5-or$parts[1]-ne'attachments'-or$parts[2]-ne$channel-or$parts[3]-notmatch'^\d{16,22}$'-or[Uri]::UnescapeDataString($parts[4])-cne$image.name){throw 'Actual attachment identity mismatch'};$ids+=$parts[3]}
if($ids.Count-ne4-or@($ids|Select-Object -Unique).Count-ne4){throw 'Four distinct actual diagnostic image attachments required'}
$proof=[ordered]@{messageId=$got.id;channelId=$channel;httpStatus=200;attachmentIds=$ids;actualGetVerified=$true;contentMatch=$true;noPing=$true;receiptSha256=(Get-FileHash $record).Hash;sourceGitCommit=$GitCommit;candidateSha256=$CandidateSha};$proof|ConvertTo-Json|Set-Content "$q\discord-19.5.8-actual-get-proof.json" -Encoding utf8;$proof|ConvertTo-Json





