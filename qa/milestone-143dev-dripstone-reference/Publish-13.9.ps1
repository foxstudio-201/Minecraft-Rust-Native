$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust'
$q='qa\milestone-139dev-dripstone-focused';$ref='qa\milestone-143dev-dripstone-reference'
if((Get-Content "$ref\regression-final-exit.txt" -Raw).Trim() -ne 'PASS'){throw 'Regression incomplete'}
foreach($n in 'lichen-host','mined'){python -c "from PIL import Image;import sys;Image.open(sys.argv[1]).save(sys.argv[2])" "$q\native-dripstone-$n.bmp" "$q\native-dripstone-$n.png";if($LASTEXITCODE){throw 'Image convert failed'}}
$manifest=[ordered]@{schemaVersion=1;eventType='verified_checkpoint';verified=$true;verifiedAtUtc=[DateTime]::UtcNow.ToString('o');checkpoint='native-26.4.1-13.9-dev';version='26.4.1-rust-native';status='checkpoint';summary='Đã tích hợp khối dripstone nguyên bản, hỗ trợ glow lichen, cơ chế khai thác và lưu trạng thái rộng.';tests=@('144/144 kiểm thử Rust; kiểm tra dữ liệu và GPU đạt','450 hồ sơ ánh sáng gốc và 12 trường hợp khai thác','98.304 ô biên save cũ và 1.154 trạng thái palette, độ rộng 0–11 bit');limitations=@('Chưa có nhũ đá tự nhiên và toàn bộ tính năng thế giới nguyên bản.','Các trạng thái đã đăng ký chưa đồng nghĩa tất cả đã chơi được.');attachments=@(@{path='milestone-139dev-dripstone-focused/native-dripstone-lichen-host.png';label='Ảnh QA: Khối dripstone với glow lichen'},@{path='milestone-139dev-dripstone-focused/native-dripstone-mined.png';label='Ảnh QA: Khai thác khối dripstone'})}
$manifest|ConvertTo-Json -Depth 8|Set-Content "$ref\checkpoint-manifest.json" -Encoding utf8
& pwsh -NoProfile -File tools\discord-devlog\Submit-Checkpoint.ps1 -Manifest "$ref\checkpoint-manifest.json";if($LASTEXITCODE){throw 'Local devlog queue failed'}


