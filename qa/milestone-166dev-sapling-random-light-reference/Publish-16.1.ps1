$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust';$q='qa\milestone-161dev-sapling-random-focused';$ref='qa\milestone-166dev-sapling-random-light-reference';if((Get-Content "$ref\regression-final-exit.txt" -Raw).Trim() -ne 'PASS'){throw 'Regression incomplete'}
Add-Type -AssemblyName System.Drawing;foreach($n in 'native-sapling-random-day-before','native-sapling-random-lit-night-reopened'){$img=[Drawing.Image]::FromFile((Resolve-Path "$q\$n.bmp"));try{$img.Save("$((Get-Location).Path)\$q\$n.png",[Drawing.Imaging.ImageFormat]::Png)}finally{$img.Dispose()}}
$manifest=[ordered]@{schemaVersion=1;eventType='verified_checkpoint';verified=$true;verifiedAtUtc=[DateTime]::UtcNow.ToString('o');checkpoint='native-26.4.1-16.1-dev';version='26.4.1-rust-native';status='checkpoint';summary='Cây non sồi tự phát triển theo random tick và ánh sáng gameplay gốc Minecraft 26.4.1. Phân biệt ánh sáng bầu trời theo ngày, đêm, thời tiết và ánh sáng khối; không dùng độ sáng hình ảnh để giả lập.';tests=@('216/216 bài kiểm thử Rust, dữ liệu nguồn và GPU thực tế.','120.002 giá trị ánh sáng gameplay Java/Rust sai số 0; 132 trường hợp ánh sáng cục bộ đúng độ tối; 512 ca random tick cây non, đúng ngưỡng sáng 9, xác suất 1/7 và RNG.','Trong Normal chẩn đoán: ban ngày phát triển, đêm tối không phát triển, có đèn khối ban đêm phát triển; lưu/mở lại đúng RNG và trạng thái.');limitations=@('Lịch random tick native hiện vẫn chỉ bao phủ callback khối đã port, chưa hoàn chỉnh toàn bộ vòng lặp server Vanilla. Cây khác và AI ong/mật chưa hoàn chỉnh. Không thay đổi thế giới Java hoặc XyoLauncher.');attachments=@(@{path='milestone-161dev-sapling-random-focused/native-sapling-random-day-before.png';label='Ảnh QA: cây non trước random tick ban ngày'},@{path='milestone-161dev-sapling-random-focused/native-sapling-random-lit-night-reopened.png';label='Ảnh QA: cây non phát triển nhờ đèn khối ban đêm, sau mở save'})}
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