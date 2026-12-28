param([Parameter(Mandatory)][string]$Manifest)
$ErrorActionPreference='Stop';$root=(Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '..\..')).Path;$m=gc -LiteralPath $Manifest -Raw|ConvertFrom-Json
if($m.schema-ne1-or$m.version-ne'26.4.1'-or!$m.envs){throw 'Unexpected source environment manifest'}
function ExactEnv([string]$actual,[string]$relative,[string]$label,[bool]$requiredExists){if([string]::IsNullOrWhiteSpace($actual)){throw "Missing exact source env $label"};$expected=[IO.Path]::GetFullPath((Join-Path $root $relative));$got=[IO.Path]::GetFullPath($actual);if(!$expected.StartsWith($root+'\',[StringComparison]::OrdinalIgnoreCase)-or!$expected.Equals($got,[StringComparison]::OrdinalIgnoreCase)-or($requiredExists-and!(Test-Path -LiteralPath $expected))){throw "Wrong original source environment $label actual=$got expected=$expected"}}
ExactEnv (Get-Location).Path $m.candidateCwd 'candidate cwd' $true;ExactEnv $env:CARGO_TARGET_DIR $m.candidateTarget 'cargo target' $false
foreach($v in $m.envs){ExactEnv ([Environment]::GetEnvironmentVariable($v.env)) $v.relative $v.env $true}
"QA_SOURCE_ENVIRONMENT_BINDING_PASS suite=$($m.suite) fixture_paths=$($m.envs.Count) before_compile=true"
