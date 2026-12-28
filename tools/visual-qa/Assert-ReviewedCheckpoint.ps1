param([Parameter(Mandatory)][ValidatePattern('^[0-9]+\.[0-9]+(?:\.[0-9]+)?-dev$')][string]$Checkpoint,
      [Parameter(Mandatory)][ValidatePattern('^[0-9A-Fa-f]{64}$')][string]$CandidateSha256)
$ErrorActionPreference='Stop'
$root=(Resolve-Path (Join-Path $PSScriptRoot '..\..')).Path
$path=Join-Path $root "qa\visual-checkpoint-approvals\$Checkpoint.json"
if(!(Test-Path -LiteralPath $path)){throw "HOLD: missing independent visual/content review $Checkpoint"}
$review=Get-Content -LiteralPath $path -Raw -Encoding UTF8|ConvertFrom-Json
if($review.schemaVersion -ne 1 -or $review.status -ne 'PASS' -or $review.checkpoint -ne $Checkpoint -or $review.candidateSha256 -ne $CandidateSha256){throw 'HOLD: visual approval is not for this exact candidate'}
if($review.independentReviewer -ne $true -or $review.sourceOraclePassed -ne $true -or $review.nativeContentPassed -ne $true -or $review.actualRuntimePassed -ne $true -or $review.fullRegressionPassed -ne $true){throw 'HOLD: incomplete source/native/actual/full/reviewer gate'}
if([string]::IsNullOrWhiteSpace($review.reviewScope) -or [string]::IsNullOrWhiteSpace($review.limitations) -or [string]::IsNullOrWhiteSpace($review.reviewedAtUtc)){throw 'HOLD: missing reviewed scope, limitations or time'}
function Check-Evidence($entry){
 if(!$entry.path -or $entry.sha256 -notmatch '^[0-9A-Fa-f]{64}$'){throw 'HOLD: missing evidence path/hash'}
 $file=(Resolve-Path -LiteralPath (Join-Path $root $entry.path)).Path
 if(!$file.StartsWith($root+[IO.Path]::DirectorySeparatorChar,[StringComparison]::OrdinalIgnoreCase)){throw 'HOLD: evidence outside project'}
 if((Get-FileHash -LiteralPath $file -Algorithm SHA256).Hash-ne$entry.sha256){throw "HOLD: evidence hash changed $($entry.path)"}
}
Check-Evidence $review.reviewerReport
if(@($review.sourceEvidence).Count-lt1 -or @($review.runtimeImages).Count-lt1 -or @($review.fullRegressionEvidence).Count-lt1){throw 'HOLD: source, actual image and full regression evidence required'}
foreach($e in $review.sourceEvidence){Check-Evidence $e}
foreach($e in $review.runtimeImages){Check-Evidence $e;if($e.path -notmatch '\.(bmp|png)$'){throw 'HOLD: actual lossless image required'};if([string]::IsNullOrWhiteSpace($e.fixtureMetadata)){throw 'HOLD: missing camera/state/settings metadata'}}
foreach($e in $review.fullRegressionEvidence){Check-Evidence $e}
"VISUAL_CONTENT_GATE_PASS checkpoint=$Checkpoint sha256=$CandidateSha256"
