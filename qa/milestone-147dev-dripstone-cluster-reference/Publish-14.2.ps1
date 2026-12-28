$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust'
$q='qa\milestone-142dev-cluster-focused';$ref='qa\milestone-147dev-dripstone-cluster-reference'
if((Get-Content "$ref\regression-final-exit.txt" -Raw).Trim() -ne 'PASS'){throw 'Regression incomplete'}
foreach($n in 'native-source-dripstone-cluster','native-source-dripstone-cluster-reopened'){python -c "from PIL import Image;import sys;Image.open(sys.argv[1]).save(sys.argv[2])" "$q\$n.bmp" "$q\$n.png";if($LASTEXITCODE){throw 'Image convert failed'}}
$manifest=[ordered]@{schemaVersion=1;eventType='verified_checkpoint';verified=$true;verifiedAtUtc=[DateTime]::UtcNow.ToString('o');checkpoint='native-26.4.1-14.2-dev';version='26.4.1-rust-native';status='checkpoint';summary='Đã sinh cụm nhũ đá ở bước 7, chỉ số 8 theo nguồn; trình sinh v18 giữ nguyên save v17 cũ.';tests=@('154/154 kiểm thử Rust; kiểm tra dữ liệu và GPU đạt','40 ca trực tiếp, 3.849 ô ghi và chuỗi ngẫu nhiên khớp nguồn','48 dấu vết, 48.848 ô kết hợp và 184 trạng thái nhũ đá; giữ 196.608 ô biên v17');limitations=@('Nhũ đá nhọn riêng lẻ ở bước 7 chỉ số 9 là bước tiếp theo.','Nguồn sáng chẩn đoán làm rõ nhũ đá, không sửa hình thành.');attachments=@(@{path='milestone-142dev-cluster-focused/native-source-dripstone-cluster.png';label='Ảnh QA: Cụm nhũ đá tự nhiên'},@{path='milestone-142dev-cluster-focused/native-source-dripstone-cluster-reopened.png';label='Ảnh QA: Cụm nhũ đá sau khi mở lại save'})}
$manifest|ConvertTo-Json -Depth 8|Set-Content "$ref\checkpoint-manifest.json" -Encoding utf8
& pwsh -NoProfile -File tools\discord-devlog\Submit-Checkpoint.ps1 -Manifest "$ref\checkpoint-manifest.json";if($LASTEXITCODE){throw 'Local devlog queue failed'}





