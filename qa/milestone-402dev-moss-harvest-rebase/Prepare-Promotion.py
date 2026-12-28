from pathlib import Path
import sys
q=Path(sys.argv[1]);base=Path(sys.argv[2])
s=(base/'Promote-NoiseFlowerRebase.ps1').read_text()
s=s.replace('376dev-noise-flower','402dev-moss').replace('noise-flower-harvest-rebase-private','moss-harvest-rebase-private').replace("foreach($phase in 'noise-flower','light','extended')","foreach($phase in 'moss','light','extended')").replace('278 passed; 0 failed','280 passed; 0 failed')
s=s.replace('noise-flowers-worldgen-focused-pass.txt','moss-block-focused-pass.txt').replace('native-noise-flowers-worldgen-proof.txt','native-moss-blocks-proof.txt')
a=s.index('foreach($v in ');b=s.index('foreach($m in ',a)
s=s[:a]+'''foreach($v in 'normal_source_world=true','diagnostic_platform=true','original_moss_and_pale_moss=true','actual_survival_right_click_both=true','stack_2_to_1_each=true','actual_flower_moss_support=true','saved_reopen_exact=true','actual_survival_mining_both=true','each_moss_drop_once=true','flower_support_loss_drop_once=true','grounded_raycast_verified=true','hand_airborne_progress_control=true','mining_ticks=[4, 4]','bonemeal_and_natural_moss_deferred=true'){if($actual -notmatch ([regex]::Escape($v))){throw "Missing actual $v"}}
foreach($n in 'native-moss-blocks-before.bmp','native-moss-blocks-reopened.bmp','native-moss-blocks-mined.bmp'){if(!(Test-Path "$focus\\$n")){throw "Missing actual $n"}}
'''+s[b:]
s=s.replace('source_single_flower_placement=576','source_single_flower_placement=640').replace("'source_single_flower_placement_deferred_moss=64',","'source_moss_blocks=2 sturdy_faces=12 supported_tool_loot_rows=10 higher_tier_hoe_rows_deferred=4 full_cube=true original_plant_support=true actual_right_click_mining_and_save_reopen=true',").replace('source_creative_actual_click_all_catalog_ids=156','source_creative_actual_click_all_catalog_ids=158')
s=s.replace('noise-flower-rebase-lossless-exports','moss-rebase-lossless-exports').replace("'17.6-dev'","'17.7-dev'").replace('19EBF779A80996249964E677F0949640DDB40F273A129F0895B50C0B90BAF290','6BBD70E346FF5D42BD41126D23055DBE7D0AB1F6ED1AF83702FDE4816D4F590D').replace('$contract.sourceSingleFlowerRuntime.checkpoint -ne \'17.5-dev\'','$contract.sourceNoiseFlowerRuntime.checkpoint -ne \'17.6-dev\'').replace('$contract.sourceSingleFlowerRuntime.verifiedExeSha256','$contract.sourceNoiseFlowerRuntime.verifiedExeSha256').replace("contains 'sourceNoiseFlowerRuntime'","contains 'sourceMossBlockRuntime'")
s=s.replace("if(@($delta).Count -ne 0){throw 'Unexpected metadata delta'}","if(@($delta).Count -ne 16 -or (Compare-Object $actualNames @($entries.file|Sort-Object -Unique))){throw 'Unexpected metadata delta'}")
s=s.replace('rollback-176-noise-flower-rebase','rollback-177-moss-rebase')
a=s.index('$record=[ordered]');b=s.index('$src=Join-Path',a)
s=s[:a]+'''$record=[ordered]@{checkpoint='17.7-dev';verifiedExeSha256=$new;nativeTests=280;sourceMossBlocks=2;sourceSturdyFaces=12;sourceSupportedToolLootRows=10;deferredHigherTierHoeRows=4;sourceSingleFlowerPlacement=640;sourceSingleFlowerMossSupport=64;sourceIceProfiles=650;sourceRuntimeLightProfiles=642;runtimeProof=$actual;limitations=@('Normal source world diagnostic platform, actual moss and pale moss placement, mining and save/reopen. Original flower support; higher tier hoe rows, moss bone meal, natural generation and full vanilla parity deferred.')}
$contract|Add-Member -NotePropertyName sourceMossBlockRuntime -NotePropertyValue $record
'''+s[b:]
(q/'Promote-MossRebase.ps1').write_text(s,encoding='utf8')
