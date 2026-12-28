#Requires -Version 7.0
$ErrorActionPreference='Stop'
Import-Module (Join-Path $PSScriptRoot 'Devlog-Standing.psm1') -Force
$paths=Get-DevlogPaths
if(Test-Path -LiteralPath $paths.Policy){
 $p=Get-Content -LiteralPath $paths.Policy -Raw|ConvertFrom-Json -AsHashtable
 $p.enabled=$false
 $tmp="$($paths.Policy).tmp"
 $p|ConvertTo-Json|Set-Content -LiteralPath $tmp -Encoding UTF8
 Move-Item -LiteralPath $tmp -Destination $paths.Policy -Force
}
Write-Host 'Đã tắt tự đăng. Watcher sẽ không tạo lần gửi mới; lượt đang gửi trước đó phải hoàn tất hoặc được kiểm thủ công.'