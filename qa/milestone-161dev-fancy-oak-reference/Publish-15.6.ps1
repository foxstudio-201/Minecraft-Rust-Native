$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust';$q='qa\milestone-156dev-fancy-oak-focused';$ref='qa\milestone-161dev-fancy-oak-reference';if((Get-Content "$ref\regression-final-exit.txt" -Raw).Trim() -ne 'PASS'){throw 'Regression incomplete'}
Add-Type -AssemblyName System.Drawing;foreach($n in 'native-fancy-oak-direct-feature','native-fancy-oak-reopened'){$img=[Drawing.Image]::FromFile((Resolve-Path "$q\$n.bmp"));try{$img.Save("$((Get-Location).Path)\$q\$n.png",[Drawing.Imaging.ImageFormat]::Png)}finally{$img.Dispose()}}
$manifest=[ordered]@{schemaVersion=1;eventType='verified_checkpoint';verified=$true;verifiedAtUtc=[DateTime]::UtcNow.ToString('o');checkpoint='native-26.4.1-15.6-dev';version='26.4.1-rust-native';status='checkpoint';summary='Đã dựng cây sồi lớn nhiều cành và tán theo feature Minecraft 26.4.1, đồng thời sửa thứ tự cập nhật lá sồi theo đúng thứ tự gốc khi có nhiều đường tới gỗ qua biên chunk.';tests=@('193/193 kiểm thử Rust và kiểm thử dữ liệu/GPU','336 trường hợp cây sồi lớn trực tiếp và 40.793 trạng thái thay đổi khớp nguồn, gồm hướng cành X/Y/Z, tán lá và RNG','28 ảnh chụp trạng thái và 21 sự kiện hàng đợi gốc: bỏ gỗ gần, lưu/mở lại world trước tick, bỏ gỗ xa, lá tự rụng nhưng lá persistent vẫn đúng');limitations=@('Cây sồi lớn được kiểm tra trên bệ chẩn đoán Normal. Chưa chạy bộ chọn sinh cây tự nhiên hoặc mô phỏng tổ ong, cây đổ.','Không thay đổi world Java, XyoLauncher hay shader pack.');attachments=@(@{path='milestone-156dev-fancy-oak-focused/native-fancy-oak-direct-feature.png';label='Ảnh QA: cây sồi lớn nhiều cành từ feature nguồn'},@{path='milestone-156dev-fancy-oak-focused/native-fancy-oak-reopened.png';label='Ảnh QA: cây sồi lớn sau mở lại world'})}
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