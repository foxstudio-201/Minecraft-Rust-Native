# Discord Devlog — Minecraft Rust Native 26.4.1

Công cụ Windows PowerShell 7 độc lập, không sửa engine và không tự gửi tin nhắn. Không cần bot token hay package bên ngoài.

## 1. Chọn đúng kênh và cấu hình bảo mật

Trong Discord: chọn server/kênh devlog, tạo Incoming Webhook ở Edit Channel → Integrations → Webhooks. Bật Developer Mode và Copy Channel ID.

Mở Windows PowerShell 5.1 hoặc PowerShell 7 trên Windows (không gửi webhook URL vào chat, không đưa vào command line hoặc Git). Chạy:

```powershell
Set-Location 'D:\dev\26.4.1 Rust\tools\discord-devlog'
powershell.exe -NoProfile -File .\Configure-Webhook.ps1
```

Nhập Channel ID, tên nhận diện và dán URL ở dấu nhắc ẩn ký tự. URL được mã hóa DPAPI CurrentUser trong LocalAppData của tài khoản Windows, không nằm trong dự án. Bước này không kết nối Discord. Nếu cần đổi kênh, chạy cấu hình lại sau khi người dùng chọn kênh mới.

## 2. Dry-run và test hoàn toàn offline

```powershell
pwsh -NoProfile -File .\Test-Devlog.ps1
pwsh -NoProfile -File .\Publish-Devlog.ps1 -Manifest .\example.simulated.json
```

File demo là mô phỏng, không thể gửi thật. Có thể dùng cấu trúc sau cho checkpoint thật:

```json
{
  "checkpoint": "native-26.4.1-20261223-terrain-001",
  "version": "26.4.1-rust-native",
  "status": "checkpoint",
  "summary": "Mô tả công việc thực sự đã hoàn thành, không khẳng định release.",
  "tests": ["Ghi chính xác test đã chạy và kết quả."],
  "limitations": ["Ghi những phần chưa xác minh hoặc lỗi còn tồn tại."],
  "attachments": [
    {"path": "folder-capture/actual-screenshot.png", "label": "QA gameplay — kiểm terrain"}
  ]
}
```

`attachments.path` phải tương đối từ `D:\dev\26.4.1 Rust\qa`; không dùng ảnh cũ giả làm ảnh mới. Chỉ gửi ảnh do người dùng cho phép và không chứa thông tin riêng tư. Không nhận absolute path, traversal, ADS, symlink/junction, tệp nhị phân giả ảnh. Tối đa bốn PNG/JPG/WebP, mỗi file ≤8 MiB và tổng ≤20 MiB. Nếu cần dùng ảnh nằm ngoài QA, phải được người dùng cho phép rồi sao chép rõ ràng vào QA tương ứng; không tắt rào chắn.

Preview theo đúng Channel ID đã chọn:

```powershell
pwsh -NoProfile -File .\Publish-Devlog.ps1 -Manifest .\checkpoint.json -ChannelId '<CHANNEL_ID>'
```

Kết quả chứa nội dung embed, nhãn ảnh, checksum ảnh và `ApprovedContentSha256`. Gửi preview cho người dùng duyệt **nội dung và kênh**. Hash thay đổi nếu nội dung, ảnh hoặc ID kênh thay đổi.

## 3. Gửi thật chỉ sau khi người dùng duyệt

Không chạy bước này trước khi người dùng chọn kênh và phê duyệt bản preview cụ thể:

```powershell
pwsh -NoProfile -File .\Publish-Devlog.ps1 -Manifest .\checkpoint.json -ChannelId '<CHANNEL_ID>' -Publish -ApproveSha256 '<APPROVED_CONTENT_SHA256>'
```

Công cụ kiểm tra webhook thuộc đúng Channel ID bằng endpoint Discord trước khi gửi, rồi sử dụng multipart `payload_json`/ `files[n]`, embed `attachment://...` và `wait=true`. Mặc định không mention; chỉ user/role ID được duyệt rõ ràng mới có thể ping. Không có HTTP redirect. Tối đa một message mỗi checkpoint/kênh; ledger cục bộ ngăn gửi trùng. Timeout, lỗi HTTP hay phản hồi không có message ID giữ trạng thái pending; phải xác minh thủ công trên Discord trước khi xử lý, không tự retry.

13 test offline đã chạy thành công. Chưa gửi hoặc xác minh webhook trực tiếp; cần kênh, cấu hình bảo mật cục bộ và phê duyệt nội dung đầu tiên.

Tài liệu API chính thức: https://docs.discord.com/developers/resources/webhook#execute-webhook
## 4. Tự động đăng mỗi checkpoint đã kiểm chứng (standing, opt-in)

Mặc định không gửi. Quy trình cho phép một lần, sau đó không hỏi lại từng checkpoint trong phạm vi đã được duyệt.

1. Chủ sở hữu chọn kênh Discord, chạy `Configure-Webhook.ps1` cục bộ như phần 1.
2. Chuẩn bị manifest event đầu tiên **thật**, theo contract `event.example.simulated.json` (demo này không thể queue hoặc gửi; dùng timestamp UTC hiện tại và ảnh thật). Gõ preview `Publish-Devlog.ps1 -Manifest ... -ChannelId ...`. Chủ sở hữu phải duyệt cả nội dung mẫu đầu tiên, phạm vi bên dưới, kênh và thời hạn.
3. Bật standing policy (không thực hiện HTTP ở bước này):

```powershell
pwsh -NoProfile -File .\Enable-DevlogAuto.ps1 -ChannelId '<CHANNEL_ID>' -InitialManifest '<REAL_EVENT.json>' -ApproveSha256 '<APPROVED_PREVIEW_HASH>' -Days 30
```

Màn hình sẽ hiện kênh, phạm vi, hết hạn, checkpoint/hash; nhập chính xác `ENABLE <CHANNEL_ID>` nếu đã đồng ý. Tối đa 90 ngày, mặc định 30. Sau đó, chạy watcher nền:

```powershell
pwsh -NoProfile -File .\Start-DevlogAuto.ps1
```

Watcher duy nhất dùng poll 30 giây, chạy ẩn trên Windows, log cục bộ không chứa URL/token. Khi bật Live, nó chỉ đăng checkpoint được kiểm chứng từ đúng inbox, đúng kênh, đúng template/version, và gọi kiểm tra Discord channel trước mỗi lần gửi. Không đăng các checkpoint còn làm dở, không phải release, không đăng tin nhắn chung, không @everyone/@here; chỉ mention ID đã được duyệt. Backlog trước thời điểm phê duyệt bị bỏ qua ngoại trừ đúng mẫu đầu đã duyệt hash. Nội dung hoặc ảnh của mẫu đầu thay đổi sẽ bị từ chối. Mỗi checkpoint chỉ gửi một lần; lỗi/pending không retry tự động. Kênh chưa được xác minh thực tế: server sẽ được xác minh ở lần gửi thật đầu đã được duyệt.

### Producer hook cho engine agent

Sau khi hoàn tất checkpoint thật và kiểm tra thật, tạo JSON với các trường:

- `schemaVersion: 1`, `eventType: "verified_checkpoint"`, `verified: true`, `verifiedAtUtc`: UTC ISO-8601
- `checkpoint` ID duy nhất, ký tự chữ/số/dấu chấm/gạch ngang/gạch dưới
- `version` thuộc 26.4.1; `status`: `checkpoint` hoặc `blocked`
- `summary`, `tests[]`, `limitations[]` ghi đúng những gì đã kiểm chứng
- `attachments[]` 1–4 ảnh QA thật, path tương đối thư mục QA, có label; tuân thủ giới hạn đã nêu
- Không thêm trường ngoài schema; `simulated: true` luôn bị từ chối gửi.

Queue event, không cần webhook URL hay quyền đăng riêng:

```powershell
pwsh -NoProfile -File .\Submit-Checkpoint.ps1 -Manifest '<REAL_EVENT.json>'
```

Producer xác minh offline rồi atomically tạo `qa\discord-devlog-events\<checkpoint>.json`. Không sửa engine và không gọi mạng. Watcher tự đọc file mới. Nếu chưa bật standing, queue vẫn có thể tích lũy, chỉ preview; không tự đăng backlog cũ.

### Tắt ngay / hết hạn

```powershell
pwsh -NoProfile -File .\Disable-DevlogAuto.ps1
```

Watcher re-check policy trước mỗi lần gửi, không phát sinh lần gửi mới khi tắt/hết hạn. Nếu request đang in-flight, kiểm ledger trước khi quyết định gửi tiếp. Bật lại phải xác nhận standing và mẫu đầu mới. Để xem queue offline:

```powershell
pwsh -NoProfile -File .\Watch-Devlogs.ps1 -Once -PreviewChannelId '<CHANNEL_ID>'
pwsh -NoProfile -File .\Test-Standing.ps1
```

12/12 bài kiểm tra standing-mode offline đạt: template/kênh/thời hạn, initial hash, checkpoint mới, backlog cũ, simulated, release, channel mismatch, watcher offline, cấm override live bằng test inbox, disable, expiry. Chưa bật policy thật, chưa start watcher Live, chưa kết nối Discord.

## 5. Windows PowerShell mặc định và role đã chọn

Nếu lệnh `pwsh` không tồn tại trong PATH, không cần cài thêm gì trên máy này. `Configure-Webhook.ps1` chạy trực tiếp trong PowerShell 5.1; `Run-Devlog.ps1` tự tìm PowerShell 7.5+ (đã kiểm bundled Codex 7.7 từ PowerShell 5.1 không có pwsh trong PATH).

```powershell
powershell.exe -NoProfile -File "D:\dev\26.4.1 Rust\tools\discord-devlog\Configure-Webhook.ps1"
```

Chọn channel ID `1585292807156015214`, nhập webhook mới chỉ tại prompt ẩn. Nếu webhook URL từng xuất hiện trong chat, hãy rotate/regenerate trước. Không ghi URL vào dòng lệnh, chat hoặc commit.

Devlog đầu tiên thực tế được duyệt ở checkpoint 1.8: role `1558501072304214076` theo cú pháp `<@&1558501072304214076>`, allowed_mentions.roles chỉ ID này, users và parse rỗng. Preview chạy từ PowerShell mặc định:

```powershell
powershell.exe -NoProfile -File "D:\dev\26.4.1 Rust\tools\discord-devlog\Run-Devlog.ps1" -Action Preview -Manifest "D:\dev\26.4.1 Rust\qa\discord-devlog-events\native-26.4.1-1.8-dev.json" -ChannelId 1585292807156015214 -MentionRoleId 1558501072304214076
```

Chỉ khi chủ sở hữu duyệt đúng preview, channel, role, thời hạn và nội dung tự đăng, chạy `-Action Enable` với cùng Manifest/ChannelId/MentionRoleId, thêm `-ApproveSha256 <HASH_DUYET> -Days 30`. Nhập chính xác `ENABLE 1585292807156015214` ở prompt để xác nhận. Sau đó `-Action Start` mở watcher ẩn. `-Action Disable` tắt tạo lần gửi mới. Watcher kiểm đúng channel trên Discord trước lần gửi và không gửi khi sai kênh; việc role ping thực tế còn phụ thuộc quyền mention của Discord.

User mention và role mention tách riêng (`-MentionUserId` / `-MentionRoleId`), mặc định rỗng. Không dùng cùng ID cho cả hai, không @everyone/@here. Standing policy khóa đúng IDs đã duyệt; manifest không thể thay đổi IDs hoặc tạo ping mới.
