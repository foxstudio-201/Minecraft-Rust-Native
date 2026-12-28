$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust';$q='qa\milestone-164dev-fallen-birch-focused';$ref='qa\milestone-169dev-fallen-birch-reference';if((Get-Content "$ref\regression-final-exit.txt" -Raw).Trim() -ne 'PASS'){throw 'Regression incomplete'}
Add-Type -AssemblyName System.Drawing;foreach($n in 'native-birch-placed-forest','native-fallen-birch-log','native-fallen-birch-reopened'){$img=[Drawing.Image]::FromFile((Resolve-Path "$q\$n.bmp"));try{$img.Save("$((Get-Location).Path)\$q\$n.png",[Drawing.Imaging.ImageFormat]::Png)}finally{$img.Dispose()}}
$manifest=[ordered]@{schemaVersion=1;eventType='verified_checkpoint';verified=$true;verifiedAtUtc=[DateTime]::UtcNow.ToString('o');checkpoint='native-26.4.1-16.4-dev';version='26.4.1-rust-native';status='checkpoint';summary='Đã triển khai đúng hai bộ cây bạch dương thường và cao, cây đổ, quy tắc chọn cây và đặt rừng của Minecraft 26.4.1 gốc. Xác minh điều kiện sống của cây con, mặt nền đầy đủ, chiều dài thân đổ, hướng trục gỗ, khoảng cách lá và phần tổ ong.';tests=@('230/230 bài kiểm thử Rust, dữ liệu nguồn và GPU thực tế.','672 ca cây đổ trực tiếp, 1.536 ca chọn loại cây, 640 ca đặt rừng với 233.871 ô và 11 payload tổ ong khớp Java gốc.','Cặp hồi quy seed 17 chỉ thay một ô farmland thành mặt UP đầy: nhánh đầu chỉ có gốc, nhánh thứ hai có thêm ba thân Z; toàn bộ ô, tổ ong và RNG khớp nguồn.','Normal chẩn đoán seed đặt 0: 424 ô đúng nguồn, 6 thân ngang, RNG và lưu/mở lại chính xác.');limitations=@('Ảnh QA đặt rừng theo bộ dữ liệu gốc trên nền Normal kiểm soát; sinh rừng tự nhiên từ biome là mốc tiếp theo. Cây khác và AI ong vẫn đang triển khai. Không thay đổi world Java hoặc XyoLauncher.');attachments=@(@{path='milestone-164dev-fallen-birch-focused/native-birch-placed-forest.png';label='Ảnh QA: quần thể bạch dương từ placed feature gốc'},@{path='milestone-164dev-fallen-birch-focused/native-fallen-birch-log.png';label='Ảnh QA: thân bạch dương đổ'},@{path='milestone-164dev-fallen-birch-focused/native-fallen-birch-reopened.png';label='Ảnh QA: rừng lưu và mở lại'})}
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
