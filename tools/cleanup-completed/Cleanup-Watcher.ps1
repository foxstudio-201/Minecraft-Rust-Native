$ErrorActionPreference='Stop';$root='D:\dev\26.4.1 Rust';$dir="$root\tools\cleanup-completed";$receipt='C:\Users\user\AppData\Local\MinecraftRustDevlog\watcher-attempts'
$mutex=[Threading.Mutex]::new($false,'Local\MinecraftRustVerifiedCleanupWatcher')
if(!$mutex.WaitOne(0)){exit 0};try{while($true){
 try{
  $latest=Get-ChildItem -LiteralPath $receipt -File -Filter '*native-26.4.1-*-dev.json'|%{try{$r=Get-Content -LiteralPath $_.FullName -Raw|ConvertFrom-Json;if($r.state -eq 'sent' -and $r.receipt.imagesMatch -and $r.receipt.contentMatch -and $r.checkpoint -match 'native-26\.4\.1-(\d+\.\d+)-dev$'){[pscustomobject]@{Version=[version]$Matches[1];Key="$($r.checkpoint):$($r.messageId)"}}}catch{}}|Sort Version -Descending|Select -First 1
  if($latest){$old=if(Test-Path "$dir\watcher-state.json"){(Get-Content "$dir\watcher-state.json" -Raw|ConvertFrom-Json).key}else{''}
   if($old -ne $latest.Key){& pwsh -NoProfile -File "$dir\Cleanup-Completed.ps1" -Apply *> "$dir\watcher-last-run.log";if($LASTEXITCODE){throw 'Cleanup gate run failed'};[ordered]@{key=$latest.Key;utc=[DateTime]::UtcNow.ToString('o')}|ConvertTo-Json|Set-Content "$dir\watcher-state.json" -Encoding utf8}
  }
 }catch{$_|Out-String|Set-Content "$dir\watcher-last-error.log" -Encoding utf8}
 Start-Sleep 60
}}finally{$mutex.ReleaseMutex();$mutex.Dispose()}
