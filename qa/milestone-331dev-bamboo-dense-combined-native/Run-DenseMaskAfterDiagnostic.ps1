$ErrorActionPreference='Stop'
$r=$PSScriptRoot;$source='D:\dev\26.4.1 Rust\qa\milestone-305dev-jungle-worldgen-native-reference'
$marker="$r\private-bamboo-dense-source-exit.txt"
$deadline=(Get-Date).AddHours(2)
while(!(Test-Path $marker) -or (Get-Process -Id 19936 -EA SilentlyContinue)){if((Get-Date)-gt $deadline){throw 'Prior diagnostic not finished'};Start-Sleep 15}
if((Get-Content $marker -Raw).Trim() -eq '0'){throw 'Unexpected prior success; review before modifying'}
if((Get-Content "$source\private-jungle-worldgen-source-exit.txt" -Raw).Trim() -ne '0' -or (Get-Content "$source\native-worldgen-overlap-v7.stdout.log" -Raw) -notmatch 'exact_combined_changed_cells=162891'){throw 'Original overlap correction not validated'}
Copy-Item -LiteralPath $marker -Destination "$r\private-bamboo-dense-source-exit.txt.failed-mask-v2";Copy-Item -LiteralPath "$r\native-dense-v2.stdout.log" -Destination "$r\native-dense.failed-mask-v2.stdout.log"
foreach($name in 'oak_tree.rs','decorators.rs','jungle_tree.rs'){Copy-Item -LiteralPath "$r\native-run\src\$name" -Destination "$r\prior-overlap-$name.txt";Copy-Item -LiteralPath "$source\native-run\src\$name" -Destination "$r\native-run\src\$name" -Force}
$p="$r\native-run\src\worldgen.rs";$s=[IO.File]::ReadAllText($p)
$old='& if self.jungle_tree.is_some(){(1u64<<48)-1}'
if(!$s.Contains($old)){throw 'Original mask anchor missing'}
$s=$s.Replace($old,'& if self.bamboo_dense.is_some(){(1u64<<49)-1}else if self.jungle_tree.is_some(){(1u64<<48)-1}')
[IO.File]::WriteAllText($p,$s)
Remove-Item -LiteralPath $marker
& pwsh -NoProfile -File "$r\Run-BambooDenseNative.ps1" *> "$r\native-dense-v3.stdout.log"
exit $LASTEXITCODE