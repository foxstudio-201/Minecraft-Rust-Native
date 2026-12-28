$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust';$q='qa\milestone-162dev-birch-focused';$ref='qa\milestone-167dev-birch-tree-reference';if((Get-Content "$ref\regression-final-exit.txt" -Raw).Trim() -ne 'PASS'){throw 'Regression incomplete'}
Add-Type -AssemblyName System.Drawing;foreach($n in 'native-birch-source-tree','native-birch-hive-reopened'){$img=[Drawing.Image]::FromFile((Resolve-Path "$q\$n.bmp"));try{$img.Save("$((Get-Location).Path)\$q\$n.png",[Drawing.Imaging.ImageFormat]::Png)}finally{$img.Dispose()}}
$manifest=[ordered]@{schemaVersion=1;eventType='verified_checkpoint';verified=$true;verifiedAtUtc=[DateTime]::UtcNow.ToString('o');checkpoint='native-26.4.1-16.2-dev';version='26.4.1-rust-native';status='checkpoint';summary='Đã thêm nguồn cây bạch dương, bạch dương cao và biến thể có tổ ong, với texture/model Minecraft 26.4.1 gốc, tint lá cố định 80a755 chính xác. Lá bạch dương có trạng thái, waterlogged, phân rã, vật phẩm rơi và lịch tick riêng so với lá sồi.';tests=@('221/221 bài kiểm thử Rust, dữ liệu nguồn và GPU thực tế.','1.008 ca cấu hình cây và 45.331 thay đổi cell; 48 ca có tổ ong, 3.108 thay đổi cell và dữ liệu cư dân/RNG chính xác.','3.072 ca loot lá bạch dương không rơi táo; 28 trạng thái, 1.176 distance, 36 placement, 28 decay, 28 shears. 16 ca tick lẫn loài đúng nguồn.','QA Normal chẩn đoán tạo cây seed 7296, 60 thay đổi, tổ ong 117/348 tick, lá và hàng đợi giữ nguyên qua lưu/mở lại.');limitations=@('Đây là cây cấu hình nguồn được đặt chẩn đoán trong Normal; sinh tự nhiên của bạch dương và cơ chế trồng cây non sẽ là mốc tiếp theo. AI ong và mật chưa hoàn chỉnh. Không thay đổi world Java hay XyoLauncher.');attachments=@(@{path='milestone-162dev-birch-focused/native-birch-source-tree.png';label='Ảnh QA: cây bạch dương theo cấu hình nguồn'},@{path='milestone-162dev-birch-focused/native-birch-hive-reopened.png';label='Ảnh QA: tổ ong trên cây bạch dương sau mở lại save'})}
# Discord contract: preserve full meaning while splitting text fields into <=200-character lines.
foreach($field in @('tests','limitations')) {
 $out=[Collections.Generic.List[string]]::new()
 foreach($entry in @($manifest[$field])) {
  $text=[string]$entry
  while($text.Length -gt 200) {
   $cut=$text.LastIndexOf(';',190)
   if($cut -lt 80){$cut=$text.LastIndexOf(' ',190)}
   if($cut -lt 1){throw "Cannot split checkpoint text field $field safely"}
   $out.Add($text.Substring(0,$cut+1).Trim())
   $text=$text.Substring($cut+1).Trim()
  }
  if($text.Length){$out.Add($text)}
 }
 if($out.Count -gt 8){throw "Checkpoint field $field exceeds 8 items"}
 $manifest[$field]=$out.ToArray()
}
$manifest|ConvertTo-Json -Depth 8|Set-Content "$ref\checkpoint-manifest.json" -Encoding utf8
& pwsh -NoProfile -File tools\discord-devlog\Submit-Checkpoint.ps1 -Manifest "$ref\checkpoint-manifest.json";if($LASTEXITCODE){throw 'Local devlog queue failed'}