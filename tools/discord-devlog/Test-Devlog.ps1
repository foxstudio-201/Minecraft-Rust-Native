#Requires -Version 7.0
$ErrorActionPreference='Stop'
$script=Join-Path $PSScriptRoot 'Publish-Devlog.ps1'
$demo=Join-Path $PSScriptRoot 'example.simulated.json'
$fixtureQA=Join-Path $PSScriptRoot '..\..\qa\discord-devlog-smoke'
$manifest=Join-Path $fixtureQA 'test-manifest.json'
$channel='123456789012345678' # Unused fictitious ID; all tests are offline.
function Run-Preview($path,[string[]]$extra=@()) {
 $output=& pwsh -NoProfile -File $script -Manifest $path @extra 2>&1 | Out-String
 return @{Code=$LASTEXITCODE;Output=$output}
}
function Assert($condition,[string]$message){if(!$condition){throw $message};Write-Host "PASS $message"}
function Write-Manifest($m){$m|ConvertTo-Json -Depth 12|Set-Content -LiteralPath $manifest -Encoding UTF8}
function Reset-Manifest{return (Get-Content -Raw -LiteralPath $demo|ConvertFrom-Json -AsHashtable)}
try{
 $a=Run-Preview $demo @('-ChannelId',$channel)
 $b=Run-Preview $demo @('-ChannelId',$channel)
 Assert ($a.Code -eq 0 -and $b.Code -eq 0) 'Offline dry-run succeeds'
 $one=$a.Output|ConvertFrom-Json -AsHashtable;$two=$b.Output|ConvertFrom-Json -AsHashtable
 Assert ($one.ApprovedContentSha256 -eq $two.ApprovedContentSha256) 'Stable SHA256 across processes'
 Assert ($one.Payload.allowed_mentions.parse.Count -eq 0 -and $one.Payload.embeds.Count -eq 2 -and $one.Images[0].name -eq '01-anh-mo-phong-khong-phai-gameplay.png') 'Embed, no mentions, screenshot label correct'
 $fail=Run-Preview $demo @('-Publish','-ChannelId',$channel)
 Assert ($fail.Code -ne 0) 'Publish without approval hash refused'
 $fail=Run-Preview $demo @('-Publish','-ChannelId',$channel,'-ApproveSha256',$one.ApprovedContentSha256)
 Assert ($fail.Code -ne 0 -and $fail.Output -notmatch 'HTTP') 'Simulated manifest cannot be posted even with matching hash'
 $m=Reset-Manifest;$m.simulated=$false;$m.attachments[0].path='..\outside.png';Write-Manifest $m
 Assert ((Run-Preview $manifest).Code -ne 0) 'Path traversal refused'
 $m=Reset-Manifest;$m.attachments[0].path='C:\Windows\outside.png';Write-Manifest $m
 Assert ((Run-Preview $manifest).Code -ne 0) 'Absolute path refused'
 $m=Reset-Manifest;$m.attachments[0].path='discord-devlog-smoke/synthetic.png:secret';Write-Manifest $m
 Assert ((Run-Preview $manifest).Code -ne 0) 'Alternate data stream refused'
 $m=Reset-Manifest;$m.status='release';Write-Manifest $m
 Assert ((Run-Preview $manifest).Code -ne 0) 'Release claim refused'
 $m=Reset-Manifest;$m.simulated=$false;Write-Manifest $m
 $fail=Run-Preview $manifest @('-Publish','-ChannelId',$channel,'-ApproveSha256',('0'*64))
 Assert ($fail.Code -ne 0 -and $fail.Output -notmatch 'HTTP') 'Changed/unapproved content refused before webhook load'
 $m=Reset-Manifest;$m.attachments=@($m.attachments[0],$m.attachments[0],$m.attachments[0],$m.attachments[0],$m.attachments[0]);Write-Manifest $m
 Assert ((Run-Preview $manifest).Code -ne 0) 'More than four attachments refused'
 $m=Reset-Manifest;$m.attachments[0].path='discord-devlog-smoke/test-invalid.png';Write-Manifest $m
 [IO.File]::WriteAllBytes((Join-Path $fixtureQA 'test-invalid.png'),[byte[]](1..20))
 Assert ((Run-Preview $manifest).Code -ne 0) 'Non-image bytes refused'
 $m=Reset-Manifest;$m.attachments[0].path='discord-devlog-smoke/test-large.png';Write-Manifest $m
 $f=[IO.File]::Open((Join-Path $fixtureQA 'test-large.png'),[IO.FileMode]::Create);try{$f.SetLength(8MB+1)}finally{$f.Dispose()}
 Assert ((Run-Preview $manifest).Code -ne 0) 'Attachment over 8 MiB refused'
 Write-Host '13 offline checks passed; no Discord calls made.'
}
finally{
 foreach($name in 'test-manifest.json','test-invalid.png','test-large.png'){
    $p=Join-Path $fixtureQA $name
    if(Test-Path -LiteralPath $p){Remove-Item -LiteralPath $p -Force}
 }
}