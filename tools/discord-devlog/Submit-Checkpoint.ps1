#Requires -Version 7.0
[CmdletBinding()]
param([Parameter(Mandatory)][string]$Manifest)
$ErrorActionPreference='Stop'
Import-Module (Join-Path $PSScriptRoot 'Devlog-Standing.psm1') -Force
$paths=Get-DevlogPaths
$event=Read-CheckpointEvent $Manifest
if($event.Simulated){throw 'Không đưa demo vào inbox checkpoint thật.'}
# Dry-run validates payload and actual image bytes, without network.
$preview=Invoke-DevlogPreview $Manifest '123456789012345678'
[IO.Directory]::CreateDirectory($paths.Inbox)|Out-Null
Assert-PlainPath $paths.Inbox -Directory
$dest=Join-Path $paths.Inbox "$($event.Manifest.checkpoint).json"
if(Test-Path -LiteralPath $dest){throw 'Checkpoint ID đã tồn tại; không ghi đè event.'}
$tmp=Join-Path $paths.Inbox ".event-$([Guid]::NewGuid().ToString('N')).tmp"
try{
 # Preserve the event exactly as validated, and publish it using an atomic same-volume rename.
 [IO.File]::WriteAllText($tmp,($event.Manifest|ConvertTo-Json -Depth 14),[Text.UTF8Encoding]::new($false))
 [IO.File]::Move($tmp,$dest)
}finally{if(Test-Path -LiteralPath $tmp){Remove-Item -LiteralPath $tmp -Force}}
@{status='queued';checkpoint=$event.Manifest.checkpoint;eventPath=$dest}|ConvertTo-Json