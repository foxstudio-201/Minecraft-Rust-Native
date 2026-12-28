$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust';$q='qa\milestone-157dev-fallen-oak-focused';$ref='qa\milestone-162dev-fallen-oak-reference';if((Get-Content "$ref\regression-final-exit.txt" -Raw).Trim() -ne 'PASS'){throw 'Regression incomplete'}
Add-Type -AssemblyName System.Drawing;foreach($n in 'native-fallen-oak-direct-feature','native-fallen-oak-reopened-support-removed'){$img=[Drawing.Image]::FromFile((Resolve-Path "$q\$n.bmp"));try{$img.Save("$((Get-Location).Path)\$q\$n.png",[Drawing.Imaging.ImageFormat]::Png)}finally{$img.Dispose()}}
$manifest=[ordered]@{schemaVersion=1;eventType='verified_checkpoint';verified=$true;verifiedAtUtc=[DateTime]::UtcNow.ToString('o');checkpoint='native-26.4.1-15.7-dev';version='26.4.1-rust-native';status='checkpoint';summary='Đã dựng cây sồi đổ theo feature gốc Minecraft 26.4.1, gồm gốc cây, gỗ nằm ngang, dây leo đúng từng mặt và nấm đỏ/nâu, với mô hình, hướng, hỗ trợ và vật phẩm gốc.';tests=@('198/198 kiểm thử Rust và kiểm thử dữ liệu/GPU','336 trường hợp cây đổ, 2.457 trạng thái viết và RNG chính xác; 510 profile ánh sáng/AO, 1.560.600 cặp; 34 mô hình dây leo và nấm','2.640 bối cảnh đặt dây leo, 1.344 cập nhật mặt, 1.024 trường hợp treo từ trên, 384 trường hợp nền/nấm, 68 trường hợp dụng cụ; kiểm tra nhấp chuột phải, save/reopen, phá hỗ trợ và thu hoạch không trùng');limitations=@('Cây đổ được kiểm tra trên bệ chẩn đoán Normal, chưa bật bộ chọn cây tự nhiên. Sinh trưởng dây leo/nấm và leo trèo, nấm khổng lồ tiếp tục ở mốc khác.','Không thay đổi user world Java, XyoLauncher hoặc shader pack.');attachments=@(@{path='milestone-157dev-fallen-oak-focused/native-fallen-oak-direct-feature.png';label='Ảnh QA: cây sồi đổ, dây leo và nấm nguồn'},@{path='milestone-157dev-fallen-oak-focused/native-fallen-oak-reopened-support-removed.png';label='Ảnh QA: mở lại world và phá gốc, dây leo mất hỗ trợ'})}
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