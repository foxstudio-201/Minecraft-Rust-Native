param([Parameter(Mandatory)][string]$PreviewDir,[Parameter(Mandatory)][string]$Wrapper,[Parameter(Mandatory)][string]$ManifestFile)
$ErrorActionPreference='Stop'
$root=(Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '..\..')).Path
$dir=(Resolve-Path -LiteralPath $PreviewDir).Path
if(!$dir.StartsWith((Join-Path $root 'qa')+'\',[StringComparison]::OrdinalIgnoreCase)){throw 'Unexpected preview scope'}
$script=(Resolve-Path -LiteralPath $Wrapper).Path
if(!$script.StartsWith($dir+'\',[StringComparison]::OrdinalIgnoreCase)){throw 'Wrapper outside preview'}
$manifest=(Resolve-Path -LiteralPath (Join-Path $dir $ManifestFile)).Path
if(!$manifest.StartsWith($dir+'\',[StringComparison]::OrdinalIgnoreCase)){throw 'Manifest outside preview'}
$m=Get-Content -LiteralPath $manifest -Raw|ConvertFrom-Json
if(@($m.candidateMetadata).Count-eq0){throw 'Empty metadata declaration'}
$text=Get-Content -LiteralPath $script -Raw
$matches=[regex]::Matches($text,'-SourceFixtureManifest\s+"\$q\\([^"]+)"')
if($matches.Count-ne1){throw "Explicit wrapper metadata manifest binding count $($matches.Count), expected exactly one"}
$actual=$matches[0].Groups[1].Value
if($actual-ne$ManifestFile){throw "Wrong wrapper metadata manifest: $actual, expected $ManifestFile"}
foreach($e in $m.candidateMetadata){$source=Join-Path $root $e.source;if((Get-FileHash -LiteralPath $source).Hash-ne$e.sha256){throw "Candidate source metadata changed: $($e.file)"}}
"QA_PREVIEW_METADATA_BINDING_PASS manifest=$ManifestFile files=$(@($m.candidateMetadata).Count) exact=true"