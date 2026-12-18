# Ký bản mac bằng cert tự ký

Bản mac ký ad-hoc có designated requirement = cdhash, đổi mỗi bản, nên Keychain hỏi lại mật khẩu sau mỗi lần cập nhật. Cert tự ký ổn định giữ designated requirement là `certificate leaf = H"..."` qua mọi bản. Không notarize, không cần Apple Developer.

## Làm 1 lần

1. `node scripts/mac-sign-cert.mjs` tạo `~/.orrery-signing/orrery-sign.p12`, `orrery-sign.pass`, `orrery-sign.p12.base64` (quyền 0600, CN "Orrery Self Signed", hạn 20 năm). `--out <dir>` đổi thư mục, `--check` xem trạng thái, `--force` tạo lại.
2. Thêm 2 GitHub secret:
   - `gh secret set MAC_SIGN_P12_BASE64 < ~/.orrery-signing/orrery-sign.p12.base64`
   - `gh secret set MAC_SIGN_P12_PASSWORD < ~/.orrery-signing/orrery-sign.pass`
3. Backup thư mục `~/.orrery-signing/` ra chỗ an toàn ngoài repo.

Job Tauri trong `.github/workflows/desktop.yml` từng dùng 2 secret này (tạo keychain tạm, import p12, ký bằng "Orrery Self Signed"); job đó đã bỏ cùng vỏ Tauri ngày 18/12/2026. Bản native (`scripts/dist-native.mjs` `codesignPlan`) hiện ký ad-hoc, chưa nối cert tự ký.

## Build local

`node scripts/mac-sign-cert.mjs --import-login` import p12 vào login keychain. Bản Tauri cũ (đã xoá) chạy `ORRERY_MAC_SIGN_IDENTITY="Orrery Self Signed" npm run dist:mac`, script `dist-tauri.mjs` đọc `ORRERY_MAC_SIGN_IDENTITY` hoặc `APPLE_SIGNING_IDENTITY` (mặc định `-`), đặt `APPLE_SIGNING_IDENTITY` cho Tauri và in dòng `designated =>` của từng arch sau build. Phải thấy `certificate leaf = H"..."`, không phải `cdhash`. Không set `APPLE_ID` nên Tauri không notarize.

## Lưu ý

- Đổi từ ad-hoc sang cert lần đầu: Keychain hỏi lại 1 lần cho item cũ, bấm "Always Allow", sau đó không hỏi nữa qua mọi bản cập nhật.
- Mất p12 hoặc tạo lại cert: designated requirement đổi, Keychain hỏi lại 1 lần nữa. Nên backup p12 và file mật khẩu.
- Gatekeeper vẫn cảnh báo app không notarize ở lần mở đầu (chuột phải, Open), cert tự ký không đổi điều đó.
