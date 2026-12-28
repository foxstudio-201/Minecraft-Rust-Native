$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust';$q='qa\milestone-165dev-birch-worldgen-focused';$ref='qa\milestone-170dev-birch-worldgen-reference';if((Get-Content "$ref\regression-final-exit.txt" -Raw).Trim() -ne 'PASS'){throw 'Regression incomplete'}
Add-Type -AssemblyName System.Drawing;foreach($n in 'native-birch-forest-natural','native-old-growth-birch-natural','native-old-growth-birch-reopened'){$img=[Drawing.Image]::FromFile((Resolve-Path "$q\$n.bmp"));try{$img.Save("$((Get-Location).Path)\$q\$n.png",[Drawing.Imaging.ImageFormat]::Png)}finally{$img.Dispose()}}
$manifest=[ordered]@{schemaVersion=1;eventType='verified_checkpoint';verified=$true;verifiedAtUtc=[DateTime]::UtcNow.ToString('o');checkpoint='native-26.4.1-16.5-dev';version='26.4.1-rust-native';status='checkpoint';summary='Đã đưa cây bạch dương và bạch dương cổ thụ vào sinh thế giới Normal tự nhiên của Minecraft Rust Native, theo đúng hai feature stage 9 số 26 và 27 của Minecraft 26.4.1 gốc. Giữ nguyên generator v24 trong thế giới cũ.';tests=@('234/234 bài kiểm thử Rust, dữ liệu nguồn và GPU thực tế.','52.452 ô ở bốn lượt sinh thuận/ngược khớp Java gốc, gồm 3.201 trạng thái gỗ/lá; đúng 28.574 yêu cầu tick (28.570 lá và 4 gravel trong hai lượt).','512 ca thân đổ cao ở bốn biên, 5.108 ô, tầm ngang tối đa 15; đúng RNG và vùng ghi.','Giữ nguyên 196.608 ô biên khi mở lại world v24, v25 có 763 trạng thái birch mới; pending gravity delay 2 và hàng đợi lá lưu/mở đúng.');limitations=@('Hai biome birch đã được kiểm tại các seed/vùng nguồn cụ thể; không tuyên bố toàn bộ hệ sinh thái, loài cây khác hay Minecraft đã hoàn chỉnh. Không thay đổi world Java và XyoLauncher.');attachments=@(@{path='milestone-165dev-birch-worldgen-focused/native-birch-forest-natural.png';label='Ảnh QA: Rừng bạch dương tự nhiên trong Normal'},@{path='milestone-165dev-birch-worldgen-focused/native-old-growth-birch-natural.png';label='Ảnh QA: Rừng bạch dương cổ thụ tự nhiên'},@{path='milestone-165dev-birch-worldgen-focused/native-old-growth-birch-reopened.png';label='Ảnh QA: Thế giới tự nhiên lưu và mở lại'})}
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
