from pathlib import Path
p=Path('qa/milestone-489dev-azalea-leaves-after-portrait-prestage');q=Path('qa/milestone-492dev-rooted-azalea-natural-prestage')
s=(p/'Run-EarlyExactAzaleaFocused.ps1').read_text(encoding='utf-8-sig').replace('milestone-489dev-azalea-leaves-after-portrait-prestage','milestone-492dev-rooted-azalea-natural-prestage').replace('milestone-489dev-azalea-runtime-focused','milestone-492dev-v36-old-azalea-cold-smoke').replace('azalea-leaves-after-portrait-private','rooted-azalea-natural-private')
s=s.replace(';(Get-FileHash $exe).Hash',';if((Get-FileHash "$q/five-leaf-species-isolated.xyo").Hash-ne\'4581BB1E2909ADE4148FF1EADBB465F164830AE4456EA269A3A7D0005A444B23\'){throw \'Old v35 actual source save changed; investigate\'};(Get-FileHash $exe).Hash')
(q/'Run-PreviewV36OldAzaleaColdSmoke.ps1').write_text(s,encoding='utf8')
s=(p/'Run-EarlyExactWeatherV4.ps1').read_text(encoding='utf-8-sig').replace('azalea-leaves-after-portrait-private','rooted-azalea-natural-private').replace('milestone-489dev-azalea-weather-iterative-focused','milestone-492dev-v36-weather-cold-smoke')
s=s.replace('$old="$q\\failed-F9DD48D7-weather-stack','$old="$r\\qa\\milestone-489dev-azalea-leaves-after-portrait-prestage\\failed-F9DD48D7-weather-stack')
s=s.replace("(Get-FileHash \"$out\\native-weather-world.xyo\").Hash-ne'F1F12B8AECFE8CC2853DD6C17FEA122195B970248B6C52C7ADE37E68EC4CCC9B'","(gc \"$out\\native-weather-world.xyo\" -Raw)-notmatch 'generator overworld_source_rooted_azalea_v36'")
s=s.replace("if((Get-FileHash $e).Hash-ne$ExpectedSha){throw 'candidate changed'}","if((Get-FileHash \"$out\\native-cave-overworld.xyo\").Hash-ne'D1180CD21C2098DD9AAB9EE3D88EBE944F486F242E71CA14665F3C05421CF873'){throw 'Old v35 cave save changed'};if((Get-FileHash $e).Hash-ne$ExpectedSha){throw 'candidate changed'}")
s=s.replace('early-weather-iterative-receipt.json','early-v36-weather-cold-smoke-receipt.json').replace('EXACT_WEATHER_ITERATIVE_ACTUAL_PASS','EXACT_V36_FRESH_WEATHER_COLD_SMOKE_PASS')
(q/'Run-PreviewV36FreshWeatherColdSmoke.ps1').write_text(s,encoding='utf8')
s=(Path('qa/milestone-491dev-azalea-tree-meal-prestage')/'Run-PreviewAzaleaMealFocused.ps1').read_text(encoding='utf-8-sig').replace('milestone-491dev-azalea-tree-meal-prestage','milestone-492dev-rooted-azalea-natural-prestage').replace('milestone-491dev-azalea-meal-runtime-focused','milestone-492dev-rooted-azalea-natural-focused').replace('azalea-tree-meal-private','rooted-azalea-natural-private')
a=s.index("$env:XYO_AZALEA_MEAL_ONLY_QA=");b=s.index('; $root=',a) if '; $root=' in s[a:] else s.index(';$root=',a)
s=s[:a]+'''$env:XYO_ROOTED_AZALEA_NATURAL_ONLY_QA='1';$env:XYO_ROOTED_AZALEA_WORLDGEN_REFERENCE="D:\\dev\\26.4.1 Rust\\qa\\milestone-218dev-rooted-azalea-worldgen-reference"'''+s[b:]
a=s.index('$names=@(Get-ChildItem');b=s.index('Get-Content "$q\\azalea-meal-focused-pass.txt"',a)
s=s[:a]+'''$names=@(Get-ChildItem $q -Filter '*.bmp' -File|% Name|Sort-Object);$required=@('native-startup-loading.bmp','native-rooted-azalea-root-natural.bmp','native-rooted-azalea-root-natural-reopened.bmp','native-rooted-azalea-surface-natural.bmp','native-rooted-azalea-surface-natural-reopened.bmp');$optional='native-rooted-azalea-root-inspection-lit.bmp';if(@($required|Where-Object {$_ -notin $names}).Count-or@($names|Where-Object {$_ -notin ($required+$optional)}).Count){throw 'Exact source natural capture names incomplete'};'''+s[b:]
s=s.replace('azalea-meal-focused-pass.txt','rooted-azalea-focused-pass.txt').replace('azalea-meal-proof.txt','native-rooted-azalea-natural-proof.txt')
(q/'Run-PreviewRootedAzaleaNaturalFocused.ps1').write_text(s,encoding='utf8')
print('V36_ACTUAL_OLD_AND_FRESH_COLD_SMOKE_AND_NATURAL_FOCUS_DRAFT_STAGED')
