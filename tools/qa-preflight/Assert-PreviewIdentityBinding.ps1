# Read-only prospective stage identity gate. Call before any build, fixture staging,
# or existing source/profile guards; pass independent planned values, not values
# copied from the manifest being checked. Never edits/repairs a manifest.
[CmdletBinding()]
param(
 [Parameter(Mandatory)][string]$PreviewDir,
 [Parameter(Mandatory)][string]$Manifest,
 [Parameter(Mandatory)][string]$ExpectedCandidateCwd,
 [Parameter(Mandatory)][string]$ExpectedCandidateTarget,
 [Parameter(Mandatory)][string]$ExpectedCandidateHashFile,
 [Parameter(Mandatory)][ValidateNotNullOrEmpty()][string]$ExpectedSuite,
 [switch]$PreBuild
)
$ErrorActionPreference='Stop'
Set-StrictMode -Version Latest
$project=(Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '..\..')).Path

function Assert-PathSegments([string]$tail){
 if([string]::IsNullOrWhiteSpace($tail)){throw 'Empty path'}
 foreach($part in ($tail -split '[\\/]')){
  if(!$part -or $part -eq '.' -or $part -eq '..' -or $part.EndsWith('.') -or $part.EndsWith(' ') -or
     $part -match '[<>:"|?*\x00-\x1F]' -or $part -match '^(CON|PRN|AUX|NUL|COM[1-9]|LPT[1-9])(?:\.|$)'){
   throw "Unsafe path segment: $part"
  }
 }
}
function Resolve-IdentityPath(
 [string]$Project,[string]$Value,[string]$Scope,
 [ValidateSet('Directory','File')][string]$Kind,
 [bool]$MustExist,[bool]$ProjectRelative
){
 if([string]::IsNullOrWhiteSpace($Value)){throw 'Path is unset'}
 $raw=$Value.Replace('/','\')
 if($ProjectRelative){
  if([IO.Path]::IsPathRooted($raw) -or $raw -match '^[A-Za-z]:'){throw 'Manifest path must be project-relative'}
  Assert-PathSegments $raw
  $lex=[IO.Path]::GetFullPath([IO.Path]::Combine($Project,$raw))
 }else{
  if($raw -cnotmatch '^[A-Za-z]:\\'){throw 'Expected path must be an absolute local drive path'}
  Assert-PathSegments $raw.Substring(3)
  $lex=[IO.Path]::GetFullPath($raw)
 }
 $prefix=$Scope.TrimEnd('\')+'\'
 if(!$lex.StartsWith($prefix,[StringComparison]::OrdinalIgnoreCase)){throw "Outside exact scope: $lex"}
 # Walk every existing ancestor using literal paths; missing prebuild leaves
 # are legal only when the caller explicitly chooses PreBuild.
 $cursor=$lex;$first=$true;$exists=$false
 while($cursor){
  if(Test-Path -LiteralPath $cursor -ErrorAction Stop){
   $item=Get-Item -LiteralPath $cursor -Force -ErrorAction Stop
   if($item.Attributes -band [IO.FileAttributes]::ReparsePoint){throw "Reparse point refused: $cursor"}
   if($first){$exists=$true;if(($Kind-eq'Directory')-ne[bool]$item.PSIsContainer){throw "Expected ${Kind}: $cursor"}}
   elseif(!$item.PSIsContainer){throw "Non-directory ancestor: $cursor"}
  }
  $parent=[IO.Path]::GetDirectoryName($cursor)
  if(!$parent -or $parent-eq$cursor){break}
  $cursor=$parent;$first=$false
 }
 if($MustExist -and !$exists){throw "Missing expected ${Kind}: $lex"}
 if($exists){
  $resolved=(Resolve-Path -LiteralPath $lex -ErrorAction Stop).Path
  if(![string]::Equals($resolved,$lex,[StringComparison]::OrdinalIgnoreCase)){throw "Path alias refused: $lex"}
 }
 [pscustomobject]@{path=$lex;exists=$exists}
}
function Exact-Property($object,[string]$name){
 $p=@($object.PSObject.Properties|Where-Object Name -CEQ $name)
 if($p.Count-ne1){throw "Missing or ambiguous field: $name"}
 $p[0].Value
}
function Assert-CandidateIdentity(
 $document,[string]$Project,[string]$Preview,
 [string]$Cwd,[string]$Target,[string]$HashFile,[string]$Suite,[bool]$BeforeBuild
){
 if([string]::IsNullOrWhiteSpace($Suite) -or $Suite.Length-gt1024 -or $Suite -match '[\x00-\x1F]'){throw 'Invalid independent expected suite identity'}
 $qa=Join-Path $Project 'qa';$targets=Join-Path $Project 'target'
 $stage=Resolve-IdentityPath $Project $Preview $qa Directory $true $false
 $expected=[ordered]@{
  candidateCwd=(Resolve-IdentityPath $Project $Cwd $stage.path Directory $true $false)
  candidateTarget=(Resolve-IdentityPath $Project $Target $targets Directory (!$BeforeBuild) $false)
  candidateHashFile=(Resolve-IdentityPath $Project $HashFile $stage.path File (!$BeforeBuild) $false)
 }
 if((Exact-Property $document 'schema') -ne 1 -or (Exact-Property $document 'version') -cne '26.4.1' -or
    (Exact-Property $document 'referenceSha1') -cne 'C51EE711A01FE08367403248F57AB6BE85B372AC'){
  throw 'Unexpected source fixture schema/version/reference identity'
 }
 $errors=[Collections.Generic.List[string]]::new()
 foreach($name in $expected.Keys){
  try{
   $value=Exact-Property $document $name
   if($value-isnot[string]){throw 'Field must be a string'}
   $kind=if($name-eq'candidateHashFile'){'File'}else{'Directory'}
   # Compare safe absolute identities even if the stale manifest points to
   # an earlier stage. Existence of the explicit expected path is checked above.
   $actual=Resolve-IdentityPath $Project $value $Project $kind $false $true
   if(![string]::Equals($actual.path,$expected[$name].path,[StringComparison]::OrdinalIgnoreCase)){
    $errors.Add("STALE $name manifest=$($actual.path) expected=$($expected[$name].path)")
   }
  }catch{$errors.Add("$name invalid: $($_.Exception.Message)")}
 }
 try{
  $value=Exact-Property $document 'suite'
  if($value-isnot[string] -or $value-cne$Suite){$errors.Add("STALE suite manifest=$value expected=$Suite")}
 }catch{$errors.Add("suite invalid: $($_.Exception.Message)")}
 if($errors.Count){throw ('QA_PREVIEW_IDENTITY_HOLD '+($errors -join ' | '))}
 $candidateSha=$null
 if(!$BeforeBuild){
  $candidate=Resolve-IdentityPath $Project (Join-Path $expected.candidateTarget.path 'release\xyocraft2641.exe') $expected.candidateTarget.path File $true $false
  $candidateSha=(Get-Content -LiteralPath $expected.candidateHashFile.path -Raw).Trim()
  if($candidateSha-notmatch'^[0-9A-Fa-f]{64}$' -or (Get-FileHash -LiteralPath $candidate.path -Algorithm SHA256).Hash-ne$candidateSha){
   throw 'QA_PREVIEW_IDENTITY_HOLD candidateHashFile content does not bind the expected target release executable'
  }
 }
 [pscustomobject]@{
  preview=$stage.path;candidateCwd=$expected.candidateCwd.path
  candidateTarget=$expected.candidateTarget.path;candidateTargetExists=$expected.candidateTarget.exists
  candidateHashFile=$expected.candidateHashFile.path;candidateHashFileExists=$expected.candidateHashFile.exists
  suite=$Suite;preBuild=$BeforeBuild;candidateSha256=$candidateSha
 }
}

# The input manifest is itself within the explicit preview. This also permits
# an archived stale fixture under that preview for read-only negative QA.
$preview=Resolve-IdentityPath $project $PreviewDir (Join-Path $project 'qa') Directory $true $false
$manifestPath=Resolve-IdentityPath $project $Manifest $preview.path File $true $false
$manifestHash=(Get-FileHash -LiteralPath $manifestPath.path -Algorithm SHA256).Hash
$doc=Get-Content -LiteralPath $manifestPath.path -Raw|ConvertFrom-Json
$result=Assert-CandidateIdentity $doc $project $preview.path $ExpectedCandidateCwd $ExpectedCandidateTarget $ExpectedCandidateHashFile $ExpectedSuite ([bool]$PreBuild)
if((Get-FileHash -LiteralPath $manifestPath.path -Algorithm SHA256).Hash-ne$manifestHash){throw 'QA_PREVIEW_IDENTITY_HOLD manifest changed during check'}
"QA_PREVIEW_IDENTITY_PASS manifestSha256=$manifestHash preBuild=$([bool]$PreBuild) cwd=$($result.candidateCwd) target=$($result.candidateTarget) hashFile=$($result.candidateHashFile) suite=$($result.suite)"
$result

