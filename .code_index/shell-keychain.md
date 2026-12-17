# shell-keychain: vault và secret store (`apps/shell`, host-core)

Phần keychain của `shell.md`. Khung vỏ: `shell.md`.

| File | Vai trò |
|---|---|
| `apps/core/crates/host-core/src/vault.rs` | keychain: master key AES-256-GCM, seal `o1:` |
| `apps/core/crates/host-core/src/secret_store.rs::shared` | 1 item keychain `orrery-secrets` (JSON tên -> giá trị) dùng chung cho `vault::secrets()` và `remote::keys::store()`; đọc OS 1 lần rồi cache RAM. Lý do: app ký ad-hoc, mỗi bản mới mỗi item hỏi mật khẩu 1 lần, gộp lại còn 1 lần. Migration: bundle `NoEntry` thì đọc 8 item cũ (`BUNDLED`), ghi bundle + đọc lại khớp mới xoá item cũ; ghi lỗi thì giữ item cũ tới lần ghi bundle thành công. Bất biến: đọc lỗi (khác `NoEntry`) hoặc bundle hỏng JSON (log 1 lần, chỉ tên item) = `Failed`, không tạo key mới, không ghi, không xoá; trong `RETRY_AFTER` 60s sau lỗi trả `Failed` ngay, không gọi OS (chặn hộp thoại lặp sau Deny). Bundle đủ 8 secret < 2560 byte UTF-16 (test). `orrery-fcm-sa` (SA JSON lớn, vượt max 2560 byte Credential Manager Windows) không gộp, đi thẳng OS. Electron `Orrery Safe Storage`: `Vault::electron` chỉ cache khi đọc được (None thì lần sau thử lại), có `electron-safe-storage-key` trong bundle thì không gọi |
