$ErrorActionPreference='Stop';$q=$PSScriptRoot
$done="$q/exact-pipeline-wrapper-exit.txt"
if(Test-Path $done){throw 'Existing q519 wrapper terminal receipt; reconcile before any resume'}
try{
 & "$q/Run-ExactGroupedDryVegetationCandidate.draft.ps1" -ExpectedSourceMapSha '070AE8FFD2F3AEAA9A77271752A2D8C70419A0225DB2699F8B8E0DEA77E1803D' -ExpectedTests 523 -ExpectedNamedBmpCount 44 -CanonicalSourceMapPath "$q/canonical19.7-source-lineage.json" -CanonicalSourceMapSha256 'AE03F23547C286DA9F3BDE59C14FBD3C7674B5AB0D50F51A212D583E2AE78524' *> "$q/exact-pipeline-wrapper.log"
 $c=$LASTEXITCODE;if($null-eq$c){$c=0}
}catch{$c=1;$_|Out-String|Add-Content "$q/exact-pipeline-wrapper.log"}
$c|Set-Content $done
exit $c

