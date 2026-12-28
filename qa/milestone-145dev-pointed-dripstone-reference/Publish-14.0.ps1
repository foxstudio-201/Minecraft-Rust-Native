$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust'
$q='qa\milestone-140dev-pointed-focused';$ref='qa\milestone-145dev-pointed-dripstone-reference'
if((Get-Content "$ref\regression-final-exit.txt" -Raw).Trim() -ne 'PASS'){throw 'Regression incomplete'}
foreach($n in 'placed','falling','landed'){python -c "from PIL import Image;import sys;Image.open(sys.argv[1]).save(sys.argv[2])" "$q\native-pointed-$n.bmp" "$q\native-pointed-$n.png";if($LASTEXITCODE){throw 'Image convert failed'}}
$manifest=[ordered]@{schemaVersion=1;eventType='verified_checkpoint';verified=$true;verifiedAtUtc=[DateTime]::UtcNow.ToString('o');checkpoint='native-26.4.1-14.0-dev';version='26.4.1-rust-native';status='checkpoint';summary='Đã tích hợp nhũ đá nhọn với hướng, độ dày, chứa nước, va chạm và cơ chế mất điểm tựa theo Minecraft 26.4.1.';tests=@('148/148 kiểm thử Rust; kiểm tra dữ liệu và GPU đạt','20 trạng thái nguồn; 396 độ lệch và 15.376 ngữ cảnh ghép nhũ đá','10 mẫu gốc, 40 mặt, 470 hồ sơ ánh sáng; tám vòng đời được kiểm tra');limitations=@('Chưa hoàn thiện sinh nhũ đá tự nhiên.','Sát thương thực thể và cơ chế lớn lên trong vạc nước chưa hoàn thiện.');attachments=@(@{path='milestone-140dev-pointed-focused/native-pointed-placed.png';label='Ảnh QA: Nhũ đá nhọn trên trần và nền'},@{path='milestone-140dev-pointed-focused/native-pointed-falling.png';label='Ảnh QA: Nhũ đá mất điểm tựa'},@{path='milestone-140dev-pointed-focused/native-pointed-landed.png';label='Ảnh QA: Nhũ đá sau khi mở lại save'})}
$manifest|ConvertTo-Json -Depth 8|Set-Content "$ref\checkpoint-manifest.json" -Encoding utf8
& pwsh -NoProfile -File tools\discord-devlog\Submit-Checkpoint.ps1 -Manifest "$ref\checkpoint-manifest.json";if($LASTEXITCODE){throw 'Local devlog queue failed'}



