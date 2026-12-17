# WIN-ACCESS9 (SET-054, nửa Win)

- Mục tiêu: trang Cài đặt > Dữ liệu có mục Quyền truy cập file chạy thật: công tắc "toàn quyền" và nút "quên các thư mục đã cấp". Hiện chỉ có dòng ghi chú `set.data.accessNote` (`features/settings/page_more.rs:171`).
- Nguồn hành vi: `apps/web/src/features/settings/components/SettingsAccess.vue`, text ở `apps/web/src/i18n/{en,vi}.ts` (`settings.fullAccess*`, `settings.forgetGrants*`).
- Kênh: `ccm:full-access` (null = đọc, true / false = đặt; BẬT thì core hỏi bằng hộp xác nhận), `ccm:forget-grants`. Xem `host-core/src/preview/{ipc,access,grants}.rs`.
- Luật: core là nguồn duy nhất, không lưu bản sao trong prefs; công tắc chỉ đổi sau khi core trả lời; không đổi mặc định của core; gọi kênh ở `background_spawn` (không được gọi trên thread UI, sẽ treo vì hộp xác nhận); lỗi hoặc chưa kết nối thì khoá công tắc và nói rõ, không hiện giá trị đoán.
- Phạm vi: `features/settings/**`, file mới `vm/file_access.rs`, i18n của trang settings, test mới `tests/settings_access9.rs`, 1 cảnh chụp. Cấm: `features/{gitlog,files,changes}/**`, `vm/{prefs,core_source,git_remote,file_view}.rs`, `app/**`. Ngoài gói: SET-054a (rule editor sensitive).
- Tiêu chí: (1) mở trang thấy đúng giá trị của core; (2) tắt có hiệu lực ngay: file ngoài thư mục được cấp trả denied; (3) bật lại hiện hộp xác nhận, Huỷ thì vẫn tắt; (4) mở lại app vẫn giữ; (5) quên thư mục: có phản hồi "đã xoá" 4 giây; (6) bấm chuột thật và bàn phím; (7) tìm trong Cài đặt ra mục này; (8) en + vi; (9) ảnh tối + sáng đã tự xem.
- Test: core thật qua `CoreSource` mặc định (KHÔNG `.headless()`, chế độ đó tắt desk), HOME và data dir riêng, feed cập nhật trỏ `127.0.0.1:9`; mẫu `tests/gitlog_refs/core.rs`. Thêm `--lib features::settings`, `--test arch`.
- Model: sonnet. Report: `WIN-ACCESS9-report.md`.

## Nhật ký
