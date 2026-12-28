param([Parameter(Mandatory=$true)][string]$Phase,[double]$MinFreeGiB=16)
$ErrorActionPreference='Stop';$root=(Resolve-Path 'D:\dev\26.4.1 Rust').Path;$dir="$root\tools\cleanup-completed"
if($MinFreeGiB -lt 16){throw 'Do not lower the measured safety floor below 16 GiB'}
$before=[double](Get-PSDrive D).Free;$free=$before;$ran=$false
if($free -lt $MinFreeGiB*1GB){
  $ran=$true
  & pwsh -NoProfile -File "$dir\Cleanup-Completed.ps1" -Apply
  if($LASTEXITCODE){throw "Verified eligible cleanup could not complete before $Phase"}
  $free=[double](Get-PSDrive D).Free
}
$ok=$free -ge $MinFreeGiB*1GB
$row=[ordered]@{utc=[DateTime]::UtcNow.ToString('o');phase=$Phase;beforeFreeGiB=[math]::Round($before/1GB,3);afterFreeGiB=[math]::Round($free/1GB,3);minFreeGiB=$MinFreeGiB;cleanupInvoked=$ran;passed=$ok;observedMaxExtendedScratchGiB=0.768;observedMaxCurrentBuildTargetGiB=0.184;retainedConcurrencyBudgetGiB=7.5;safetyMarginGiB=8.5}
$row|ConvertTo-Json -Compress|Add-Content -LiteralPath "$dir\disk-gate-history.jsonl" -Encoding utf8
if(!$ok){throw "Insufficient remaining D: disk space for $Phase after eligible cleanup: $([math]::Round($free/1GB,2)) GiB; need $MinFreeGiB GiB. Active/pending artifacts and user saves remain protected."}
"DISK_GATE_PASS phase=$Phase freeGiB=$([math]::Round($free/1GB,2)) floorGiB=$MinFreeGiB cleanup=$ran"