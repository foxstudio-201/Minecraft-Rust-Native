$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust';$q='qa\milestone-166dev-spruce-pine-focused';$ref='qa\milestone-171dev-spruce-pine-reference';if((Get-Content "$ref\regression-final-exit.txt" -Raw).Trim() -ne 'PASS'){throw 'Regression incomplete'}
Add-Type -AssemblyName System.Drawing;foreach($n in 'native-spruce-pine-source','native-spruce-pine-reopened'){$img=[Drawing.Image]::FromFile((Resolve-Path "$q\$n.bmp"));try{$img.Save("$((Get-Location).Path)\$q\$n.png",[Drawing.Imaging.ImageFormat]::Png)}finally{$img.Dispose()}}
$manifest=[ordered]@{schemaVersion=1;eventType='verified_checkpoint';verified=$true;verifiedAtUtc=[DateTime]::UtcNow.ToString('o');checkpoint='native-26.4.1-16.6-dev';version='26.4.1-rust-native';status='checkpoint';summary='Đã triển khai cây spruce và pine thân đơn, cơ chế gỗ/lá, item và đặt cây non spruce theo dữ liệu Minecraft 26.4.1 gốc. Màu lá #619961 và 625 profile của registry được dùng trực tiếp.';tests=@('238/238 bài kiểm thử Rust, dữ liệu nguồn và GPU thực tế.','672 lượt tạo cây spruce/pine, 26.004 ô và RNG khớp nguồn.','3.072 lượt loot, 28 trạng thái lá, 1.176 cập nhật distance, 36 đặt, 28 decay và 28 kéo đúng Minecraft gốc.','Lá qua biên chunk, waterlogged, queue và RNG riêng, kéo hao 1 độ bền; cây non mất nền rơi đúng item. 625 profile nguồn và 2.343.750 cặp AO.');limitations=@('Ảnh QA spruce và pine trực tiếp trên nền Normal kiểm soát. Cây khổng lồ 2x2, tăng trưởng cây non và sinh tự nhiên taiga là các mốc tiếp theo, không thay giả bằng oak. Không thay đổi world Java và XyoLauncher.');attachments=@(@{path='milestone-166dev-spruce-pine-focused/native-spruce-pine-source.png';label='Ảnh QA: spruce/pine đúng tài nguyên và hình gốc'},@{path='milestone-166dev-spruce-pine-focused/native-spruce-pine-reopened.png';label='Ảnh QA: gỗ, lá và lưu/mở lại'})}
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
