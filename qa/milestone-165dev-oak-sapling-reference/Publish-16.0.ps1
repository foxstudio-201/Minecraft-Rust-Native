$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust';$q='qa\milestone-160dev-sapling-focused';$ref='qa\milestone-165dev-oak-sapling-reference';if((Get-Content "$ref\regression-final-exit.txt" -Raw).Trim() -ne 'PASS'){throw 'Regression incomplete'}
Add-Type -AssemblyName System.Drawing;foreach($n in 'native-sapling-before-bonemeal','native-sapling-after-bonemeal','native-sapling-hive-reopened'){$img=[Drawing.Image]::FromFile((Resolve-Path "$q\$n.bmp"));try{$img.Save("$((Get-Location).Path)\$q\$n.png",[Drawing.Imaging.ImageFormat]::Png)}finally{$img.Dispose()}}
$manifest=[ordered]@{schemaVersion=1;eventType='verified_checkpoint';verified=$true;verifiedAtUtc=[DateTime]::UtcNow.ToString('o');checkpoint='native-26.4.1-16.0-dev';version='26.4.1-rust-native';status='checkpoint';summary='Đã port cơ chế cây non sồi và bón bột xương theo nguồn Minecraft 26.4.1: hai giai đoạn, sồi thường/cổ thụ, biến thể có tổ ong khi gần hoa, đúng điều kiện cản trở và giới hạn độ cao.';tests=@('212/212 bài kiểm thử Rust, dữ liệu nguồn và GPU thực tế.','4096 ca chọn cây, 640 ca tiến cây và 768 ca bột xương Java đối chiếu chính xác; 640 ca tiêu thụ, 128 ca từ chối, 5698 thay đổi cell.','Chuỗi thử bị cản rồi gỡ vật cản tiếp tục đúng RNG; chuột phải bột xương trong Normal tạo tổ ong với dữ liệu 396/78 tick hai cư dân; lưu/mở lại chính xác.');limitations=@('Ảnh chẩn đoán trên Normal với nền đặt cây để cô lập cơ chế. Random tick tự nhiên là mốc 16.1 riêng; chưa hoàn thành các loài cây khác, AI ong và mật. Không thay đổi thế giới Java hay XyoLauncher.');attachments=@(@{path='milestone-160dev-sapling-focused/native-sapling-before-bonemeal.png';label='Ảnh QA: cây non sồi trước khi bón bột xương'},@{path='milestone-160dev-sapling-focused/native-sapling-after-bonemeal.png';label='Ảnh QA: cây sồi sau bón bột xương'},@{path='milestone-160dev-sapling-focused/native-sapling-hive-reopened.png';label='Ảnh QA: tổ ong sau lưu và mở lại'})}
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