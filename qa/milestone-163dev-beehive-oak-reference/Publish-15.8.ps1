$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust';$q='qa\milestone-158dev-hive-focused';$ref='qa\milestone-163dev-beehive-oak-reference';if((Get-Content "$ref\regression-final-exit.txt" -Raw).Trim() -ne 'PASS'){throw 'Regression incomplete'}
Add-Type -AssemblyName System.Drawing;foreach($n in 'native-source-bee-nest-tree','native-source-bee-nest-reopened'){$img=[Drawing.Image]::FromFile((Resolve-Path "$q\$n.bmp"));try{$img.Save("$((Get-Location).Path)\$q\$n.png",[Drawing.Imaging.ImageFormat]::Png)}finally{$img.Dispose()}}
$manifest=[ordered]@{schemaVersion=1;eventType='verified_checkpoint';verified=$true;verifiedAtUtc=[DateTime]::UtcNow.ToString('o');checkpoint='native-26.4.1-15.8-dev';version='26.4.1-rust-native';status='checkpoint';summary='Dựng bộ cây sồi có tổ ong nguyên gốc Minecraft 26.4.1, gồm hình dạng cây, tổ ong theo đúng hướng và mức mật, dữ liệu ong cư trú và bộ chọn cây Plains. Đã kiểm tra bảo toàn dữ liệu tổ qua lưu và mở lại thế giới.';tests=@('203/203 bài kiểm thử Rust, dữ liệu gốc và GPU thực tế.','1.792 trường hợp cây sồi có ong, 150.240 lượt ghi trạng thái và 71 tổ; 1.920 trường hợp bộ chọn Plains, 165.201 lượt ghi; 2.560 trường hợp đặt feature Plains, 13.527 lượt ghi. RNG đối chiếu Java chính xác.','48 trạng thái tổ ong/tổ nuôi; 558 hồ sơ ánh sáng/AO, 1.868.184 cặp. Mô hình và dữ liệu cư trú gốc được bảo toàn qua lưu/mở lại.');limitations=@('Ảnh QA dùng cây được tạo bằng feature gốc trong world Normal. Bộ chọn cây tự nhiên chưa bật ở mốc này. AI ong, ong rời tổ và tạo mật sẽ được phát triển tiếp; chưa mô phỏng giả hoặc làm mất cư dân tổ.','Không thay đổi thế giới Java của người dùng, XyoLauncher hay shader pack.');attachments=@(@{path='milestone-158dev-hive-focused/native-source-bee-nest-tree.png';label='Ảnh QA: cây sồi có tổ ong gốc'},@{path='milestone-158dev-hive-focused/native-source-bee-nest-reopened.png';label='Ảnh QA: tổ ong sau lưu và mở lại world'})}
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
