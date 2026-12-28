#Requires -Version 7.5
$ErrorActionPreference='Stop'
$lock=Join-Path $PSScriptRoot 'publisher.lock'
try{$probe=[IO.File]::Open($lock,[IO.FileMode]::OpenOrCreate,[IO.FileAccess]::ReadWrite,[IO.FileShare]::None);$probe.Dispose()}catch{Write-Host 'Git checkpoint watcher already running.';return}
$logs=Join-Path $PSScriptRoot 'logs';[IO.Directory]::CreateDirectory($logs)|Out-Null
$stamp=[DateTime]::UtcNow.ToString('yyyyMMdd-HHmmss');$script=Join-Path $PSScriptRoot 'Push-QueuedCheckpoints.ps1';$runtime=(Get-Command pwsh).Source
$proc=Start-Process -FilePath $runtime -ArgumentList @('-NoProfile','-File',('"{0}"' -f $script),'-Watch') -WindowStyle Hidden -RedirectStandardOutput (Join-Path $logs "git-$stamp.log") -RedirectStandardError (Join-Path $logs "git-$stamp.error.log") -PassThru
Write-Host "Git checkpoint watcher started PID=$($proc.Id)."