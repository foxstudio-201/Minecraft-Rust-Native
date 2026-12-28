$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust';$q='qa\milestone-159dev-plains-tree-focused';$ref='qa\milestone-164dev-plains-tree-worldgen-reference';if((Get-Content "$ref\regression-final-exit.txt" -Raw).Trim() -ne 'PASS'){throw 'Regression incomplete'}
Add-Type -AssemblyName System.Drawing;foreach($n in 'native-plains-tree-natural','native-plains-tree-reopened'){$img=[Drawing.Image]::FromFile((Resolve-Path "$q\$n.bmp"));try{$img.Save("$((Get-Location).Path)\$q\$n.png",[Drawing.Imaging.ImageFormat]::Png)}finally{$img.Dispose()}}
$manifest=[ordered]@{schemaVersion=1;eventType='verified_checkpoint';verified=$true;verifiedAtUtc=[DateTime]::UtcNow.ToString('o');checkpoint='native-26.4.1-15.9-dev';version='26.4.1-rust-native';status='checkpoint';summary='Cây sồi Plains đã sinh tự nhiên trong thế giới Normal mới của Minecraft Rust Native, theo đúng thứ tự feature gốc stage 9 index 55. Đây là cây trong địa hình nguồn, không dùng nền chẩn đoán hay World Flat.';tests=@('205/205 bài kiểm thử Rust, dữ liệu và GPU thực tế.','18.688 lượt thay đổi cell sau toàn bộ các stage đối chiếu Java theo hai thứ tự chunk; 118 trạng thái log/lá (59 mỗi lượt), 24 trace cây, 68 trace cỏ, RNG chính xác.','Cây seed 2641 qua hai chunk có 5 log, 54 lá; 113 yêu cầu tick nguồn gộp đúng 49 tick. Hàng đợi và dữ liệu cây giữ nguyên qua lưu/mở lại; 196.608 cell và chỉnh sửa biên của world v23 giữ nguyên.');limitations=@('Đã bật riêng bộ sinh cây Plains v24 cho Normal mới; chưa hoàn thành cây và bộ chọn các biome khác. World v23 cũ vẫn dùng generator cũ.','Dữ liệu cư dân tổ ong được lưu; AI ong, rời tổ và sản xuất mật chưa hoàn thành. Không thay đổi world Java hay XyoLauncher.');attachments=@(@{path='milestone-159dev-plains-tree-focused/native-plains-tree-natural.png';label='Ảnh QA: cây sồi sinh tự nhiên trên địa hình Normal'},@{path='milestone-159dev-plains-tree-focused/native-plains-tree-reopened.png';label='Ảnh QA: cây qua biên chunk sau mở lại save'})}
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
