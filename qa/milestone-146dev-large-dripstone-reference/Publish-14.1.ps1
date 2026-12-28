$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust'
$q='qa\milestone-141dev-large-dripstone-focused';$ref='qa\milestone-146dev-large-dripstone-reference'
if((Get-Content "$ref\regression-final-exit.txt" -Raw).Trim() -ne 'PASS'){throw 'Regression incomplete'}
foreach($n in 'native-source-large-dripstone','native-source-large-dripstone-reopened'){python -c "from PIL import Image;import sys;Image.open(sys.argv[1]).save(sys.argv[2])" "$q\$n.bmp" "$q\$n.png";if($LASTEXITCODE){throw 'Image convert failed'}}
$manifest=[ordered]@{schemaVersion=1;eventType='verified_checkpoint';verified=$true;verifiedAtUtc=[DateTime]::UtcNow.ToString('o');checkpoint='native-26.4.1-14.1-dev';version='26.4.1-rust-native';status='checkpoint';summary='Đã sinh cột nhũ đá lớn theo nguồn ở bước 2, giữ nguyên trình sinh của save cũ v16 khi cập nhật lên v17.';tests=@('151/151 kiểm thử Rust; kiểm tra dữ liệu và GPU đạt','40 ca trực tiếp, 25.732 ô và chuỗi ngẫu nhiên khớp nguồn','48 dấu vết bước 2, 48.012 ô; 196.608 ô biên thế giới v16 không thay đổi');limitations=@('Nhũ đá cụm và nhũ đá nhọn riêng lẻ là các bước tiếp theo.','Nguồn sáng chẩn đoán chỉ làm rõ hình thành tự nhiên, không sửa hình thành.');attachments=@(@{path='milestone-141dev-large-dripstone-focused/native-source-large-dripstone.png';label='Ảnh QA: Cột nhũ đá lớn tự nhiên'},@{path='milestone-141dev-large-dripstone-focused/native-source-large-dripstone-reopened.png';label='Ảnh QA: Cột nhũ đá sau khi mở lại save'})}
$manifest|ConvertTo-Json -Depth 8|Set-Content "$ref\checkpoint-manifest.json" -Encoding utf8
& pwsh -NoProfile -File tools\discord-devlog\Submit-Checkpoint.ps1 -Manifest "$ref\checkpoint-manifest.json";if($LASTEXITCODE){throw 'Local devlog queue failed'}




