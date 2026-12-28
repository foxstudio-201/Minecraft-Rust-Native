#Requires -Version 7.0
[CmdletBinding()]
param([ValidateRange(5,300)][int]$PollSeconds=30)
$ErrorActionPreference='Stop'
Import-Module (Join-Path $PSScriptRoot 'Devlog-Standing.psm1') -Force
$paths=Get-DevlogPaths
if(!(Test-Path -LiteralPath $paths.Policy)){throw 'Chưa có standing policy do chủ sở hữu phê duyệt.'}
$policy=Read-StandingPolicy $paths.Policy
if(!$policy.Active){throw 'Standing policy đã tắt hoặc hết hạn.'}
# Existing live watcher already owns this lock.
$lock=Join-Path $paths.State 'watcher.lock'
try{$probe=[IO.File]::Open($lock,[IO.FileMode]::OpenOrCreate,[IO.FileAccess]::ReadWrite,[IO.FileShare]::None);$probe.Dispose()}catch{Write-Host 'Watcher đang chạy. Không mở phiên thứ hai.';exit 0}
$logs=Join-Path $paths.State 'logs'
[IO.Directory]::CreateDirectory($logs)|Out-Null
$stamp=[DateTime]::UtcNow.ToString('yyyyMMdd-HHmmss')
$watcher=Join-Path $PSScriptRoot 'Watch-Devlogs.ps1'
$pwsh=(Get-Command pwsh).Source
$proc=Start-Process -FilePath $pwsh -ArgumentList @('-NoProfile','-File',('"{0}"' -f $watcher),'-Live','-PollSeconds',"$PollSeconds") -WindowStyle Hidden -RedirectStandardOutput (Join-Path $logs "watch-$stamp.log") -RedirectStandardError (Join-Path $logs "watch-$stamp.error.log") -PassThru
Write-Host "Watcher started PID=$($proc.Id); project=$($paths.Project); channel=$($policy.Data.channelId); expires=$($policy.Data.expiresAtUtc)"