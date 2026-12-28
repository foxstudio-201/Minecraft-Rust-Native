$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust';$q='qa\milestone-163dev-birch-sapling-focused';$ref='qa\milestone-168dev-birch-sapling-reference';if((Get-Content "$ref\regression-final-exit.txt" -Raw).Trim() -ne 'PASS'){throw 'Regression incomplete'}
Add-Type -AssemblyName System.Drawing;foreach($n in 'native-birch-sapling-before-bonemeal','native-birch-sapling-after-bonemeal','native-birch-sapling-hive-reopened'){$img=[Drawing.Image]::FromFile((Resolve-Path "$q\$n.bmp"));try{$img.Save("$((Get-Location).Path)\$q\$n.png",[Drawing.Imaging.ImageFormat]::Png)}finally{$img.Dispose()}}
$manifest=[ordered]@{schemaVersion=1;eventType='verified_checkpoint';verified=$true;verifiedAtUtc=[DateTime]::UtcNow.ToString('o');checkpoint='native-26.4.1-16.3-dev';version='26.4.1-rust-native';status='checkpoint';summary='Đã hoàn thiện nhánh cơ chế cây non bạch dương theo Minecraft 26.4.1 gốc: đặt cây, hai stage, bột xương, hoa gần tạo biến thể tổ ong, đúng chiều cao tối thiểu 5 và random tick theo ánh sáng gameplay.';tests=@('227/227 bài kiểm thử Rust, dữ liệu nguồn và GPU thực tế.','4.096 ca selector và RNG nguồn; 640 ca growth/16.266 thay đổi cell/4 tổ ong; 768 ca bone meal/5.270 thay đổi/2 tổ ong, 640 ca chấp nhận.','592 ca nền hỗ trợ, shape gốc không có va chạm; 19 lần retry, 512 random tick và đúng item rơi khi mất nền.','Chuột phải bone meal seed190 trong Normal tạo tổ ong hai cư dân tick 396/78, RNG, hàng đợi lá và lưu/mở lại đúng nguồn.');limitations=@('Ảnh chẩn đoán đặt cây trên nền Normal để cô lập cơ chế; sinh tự nhiên ở rừng bạch dương là mốc tiếp theo. Các loài cây còn lại, AI ong và mật chưa hoàn chỉnh. Không thay đổi world Java hay XyoLauncher.');attachments=@(@{path='milestone-163dev-birch-sapling-focused/native-birch-sapling-before-bonemeal.png';label='Ảnh QA: cây non bạch dương trước bón bột xương'},@{path='milestone-163dev-birch-sapling-focused/native-birch-sapling-after-bonemeal.png';label='Ảnh QA: bạch dương trưởng thành sau bột xương'},@{path='milestone-163dev-birch-sapling-focused/native-birch-sapling-hive-reopened.png';label='Ảnh QA: tổ ong lưu và mở lại'})}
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