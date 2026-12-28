#Requires -Version 5.1
[CmdletBinding()]
param(
 [Parameter(Mandatory)][ValidateSet('Preview','Enable','Start','Disable','Test','Submit','Watch','Version')][string]$Action,
 [string]$Manifest,
 [string]$ChannelId,
 [string]$ApproveSha256,
 [string]$MentionUserId,
 [string]$MentionRoleId,
 [ValidateRange(1,90)][int]$Days=30,
 [switch]$Once,
 [switch]$ContinueAfterBackfill
)
$ErrorActionPreference='Stop'
$runtime=$null
if($PSVersionTable.PSVersion.Major -ge 7){$runtime=(Get-Process -Id $PID).Path}
if(!$runtime){
 $cmd=Get-Command pwsh.exe -ErrorAction SilentlyContinue
 if($cmd){$runtime=$cmd.Source}
}
if(!$runtime -and (Test-Path 'C:\Program Files\PowerShell\7\pwsh.exe')){$runtime='C:\Program Files\PowerShell\7\pwsh.exe'}
if(!$runtime){
 $packages=Get-AppxPackage -Name 'OpenAI.CodexPrimaryRuntime*' -ErrorAction SilentlyContinue|Sort-Object Version -Descending
 foreach($package in $packages){
  $candidate=Join-Path $package.InstallLocation 'dependencies\native\powershell\pwsh.exe'
  if(Test-Path -LiteralPath $candidate){$runtime=$candidate;break}
 }
}
if(!$runtime){throw 'Không tìm thấy PowerShell 7 runtime. Hãy mở ChatGPT/Codex Desktop hoặc cài PowerShell 7 chính thức.'}
$versionOutput=& $runtime -NoProfile -Command '[Console]::WriteLine($PSVersionTable.PSVersion.ToString())'
if($LASTEXITCODE -ne 0){throw 'Không khởi động được PowerShell 7 runtime.'}
$version=[version]($versionOutput|Select-Object -Last 1)
if($version -lt [version]'7.5'){throw 'Cần PowerShell 7.5 trở lên cho standing watcher.'}
if($Action -eq 'Version'){
 Write-Host "PASS: PowerShell $version (Windows PowerShell bootstrap)."
 return
}
# Child scripts also use pwsh. Add only the verified executable directory to process PATH.
$env:Path=(Split-Path -Parent $runtime)+';'+$env:Path
function Require([string]$v,[string]$name){if([string]::IsNullOrEmpty($v)){throw "Thiếu -$name"}}
$arguments=@()
switch($Action){
 'Preview'{
  Require $Manifest 'Manifest';Require $ChannelId 'ChannelId'
  $script='Publish-Devlog.ps1';$arguments=@('-Manifest',$Manifest,'-ChannelId',$ChannelId)
 }
 'Enable'{
  Require $Manifest 'Manifest';Require $ChannelId 'ChannelId';Require $ApproveSha256 'ApproveSha256'
  $script='Enable-DevlogAuto.ps1';$arguments=@('-InitialManifest',$Manifest,'-ChannelId',$ChannelId,'-ApproveSha256',$ApproveSha256,'-Days',"$Days")
 }
 'Start'{$script='Start-DevlogAuto.ps1'}
 'Disable'{$script='Disable-DevlogAuto.ps1'}
 'Submit'{Require $Manifest 'Manifest';$script='Submit-Checkpoint.ps1';$arguments=@('-Manifest',$Manifest)}
 'Watch'{$script='Watch-Devlogs.ps1';$arguments=@('-Once');if($ChannelId){$arguments+=@('-PreviewChannelId',$ChannelId)}}
 'Test'{
  & $runtime -NoProfile -File (Join-Path $PSScriptRoot 'Test-Devlog.ps1')
  if($LASTEXITCODE -ne 0){exit $LASTEXITCODE}
  $script='Test-Standing.ps1'
 }
}
if($Action -eq 'Enable' -and $ContinueAfterBackfill){$arguments+=@('-ContinueAfterBackfill')}
if($Action -in 'Preview','Enable'){
 if($MentionUserId){$arguments+=@('-MentionUserId',$MentionUserId)}
 if($MentionRoleId){$arguments+=@('-MentionRoleId',$MentionRoleId)}
}
& $runtime -NoProfile -File (Join-Path $PSScriptRoot $script) @arguments
exit $LASTEXITCODE