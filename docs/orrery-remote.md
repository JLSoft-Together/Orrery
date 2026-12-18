# Orrery Remote — dùng điện thoại điều khiển Orrery trên máy tính

Orrery Remote là app điện thoại (Flutter) để xem và điều khiển Workspace của Orrery trên máy tính: terminal, pane, file, Changes, Git Log, Run, danh sách session. Mọi pane vẫn chạy trên máy tính; điện thoại chỉ là màn hình + bàn phím thứ 2. Máy tính phải đang chạy Orrery (ẩn ở tray vẫn được).

Hợp đồng kỹ thuật: `docs/remote-integration.md`. Ngoại lệ rule bảo mật: `docs/claude-code-integration.md` §11au.

## 1. Tình trạng hiện tại

| Phần | Trạng thái |
|---|---|
| Gateway trên máy (Windows, native) | Có, đã test tự động |
| Relay Cloudflare (`https://orrery-relay.jinvu.workers.dev`) | Có, đã deploy; bản có "đóng đúng 1 điện thoại" chưa deploy |
| App Android | Có, build APK được; chạy được trên 1 máy thật (Galaxy A21s) |
| iPhone / iPad | Web app (PWA) tải từ relay, đang làm ở v98. Không có app iOS native, không cần tài khoản Apple Developer |
| Push thông báo native (APNs / FCM) | Phía điện thoại có (switch trong danh sách máy, Firebase do người dùng tự thiết lập trên máy tính, options gửi qua `push.config`); chạm thông báo mở thẳng pane. iPhone dùng Web Push riêng của web app (v98, §13, mã hoá đầu cuối, có nội dung). Chưa kiểm trên iPhone thật. Dùng thêm Telegram / ntfy |
| Role từng điện thoại (view / chat / full, v120, §15) | Có: desktop chặn thật; app Android khoá nút theo role (chat, terminal, pane, git, file, clip, checklist) và hiện toast khi desktop từ chối vì role |
| Push cảnh báo `clash` / `crash`, màn Pipeline, dải subagent, "Trạng thái các máy", Máy test, nhận APK (v120, §16 đến §19) | Có trong code và test tự động; chưa kiểm trên máy thật |
| Link xem chỉ-đọc cho người khác (F18, v120, §20) | Có ở desktop + relay + web app `/app/g`; chưa kiểm trên máy thật |
| Quét QR bằng camera thật, mDNS thật, hiệu năng terminal trên máy thật | Chưa kiểm xong |

## 2. Bật và ghép điện thoại

1. Orrery → Settings → **Điều khiển từ xa** → bật công tắc. Mặc định tắt.
2. Bấm **Thêm điện thoại**: hiện QR, đếm ngược **2 phút**, dùng **1 lần**. Mã chỉ có hiệu lực khi QR đang hiện. Dưới QR ghi QR có relay hay không: relay đang online lúc bấm thì QR mang thêm vé ghép relay (điện thoại khác mạng vẫn ghép được), không thì "Chỉ LAN".
3. Mở Orrery Remote trên điện thoại → thêm máy → quét QR. App thử mọi IP LAN trong QR (và mDNS) khoảng **3 giây**; không được (khác mạng, 4G) thì tự ghép qua relay bằng vé trong QR. Màn ghép hiện đường đang dùng (Wi-Fi / relay). QR cũ (v1, trước v98) vẫn quét được nhưng chỉ ghép qua LAN.
4. Orrery trên máy hỏi xác nhận "Ghép «tên điện thoại» (android) từ IP … [quốc gia] qua LAN / relay?" → chọn Cho phép. Xem kỹ IP: IP lạ hoặc bạn không vừa quét QR thì chọn Huỷ. Từ chối hoặc hết 2 phút thì quét lại QR mới.
5. Một điện thoại / IP sai mã **5 lần** thì IP đó không dùng được QR này nữa (QR vẫn dùng được cho máy khác); tổng 20 lần sai trên 1 QR thì QR bị huỷ (bấm Mã mới). Ngoài ra sai quá 5 lần / phút (theo IP) thì bị chặn tạm, và quá nhiều lỗi thì IP bị chặn hẳn (mục 12).

Một app quản lý nhiều máy tính (Windows + Mac). Tên máy hiện trong app là tên máy đã đặt ở Orrery.

## 3. Kết nối: LAN và relay

| | LAN trực tiếp | Relay |
|---|---|---|
| Khi nào | Cùng Wi-Fi | Khác mạng (4G, Wi-Fi khác) |
| Đường đi | `ws://<IP máy>:4320/remote`, tìm máy bằng mDNS `_orrery._tcp` | Máy và điện thoại đều gọi ra Cloudflare Worker; không mở port router |
| Mã hoá | Noise đầu-cuối | Noise đầu-cuối (relay chỉ thấy byte mã hoá + `machineId`) |

App thử LAN trước, **1,5 giây** không được thì sang relay. Đổi mạng giữa chừng (Wi-Fi sang 4G) thì app nối lại qua relay, attach lại pane, terminal lấy lại output cũ (replay 256 KiB). Nối lại có backoff 1 / 2 / 4 / 8 / 16 / 30 giây.

Trạng thái relay hiện ở Settings: off / connecting / online / error (icon + chữ + màu).

Port LAN mặc định **4320**; đổi bằng biến môi trường `CCM_REMOTE_PORT`.

## 4. Firewall

Lần đầu bật, hệ điều hành có thể hỏi cho phép Orrery nhận kết nối.

- **Windows**: chọn **Mạng riêng tư**, cho phép. Lỡ chọn sai: Windows Security → Firewall → Allow an app → Orrery → tick Private. Cần mở TCP **4320**.
- **macOS**: hộp "cho phép nhận kết nối mạng đến" → Allow.
- Settings → Điều khiển từ xa có dòng nhắc firewall kèm port đang dùng. Không vào được qua LAN thì relay vẫn dùng được (máy cần có Internet).

## 5. Thu hồi, hết hạn, ngắt

- Settings → **Điện thoại đã ghép nối**: xoá từng thiết bị (hỏi xác nhận ngay trên dòng) hoặc **Ngắt mọi điện thoại**.
- Thiết bị **30 ngày** không dùng tự hết hạn, phải ghép lại.
- Token relay hạn 30 ngày, tự gia hạn khi còn dưới 7 ngày và điện thoại kết nối.
- Thu hồi xong điện thoại bị đóng kết nối ngay (mã `4401`).
- Tối đa **16 phiên** cùng lúc, tối đa **32 thiết bị** đã ghép, mỗi điện thoại attach tối đa **4 pane** cùng lúc.

## 6. Giữ máy thức

Settings có công tắc **Giữ máy thức khi bật điều khiển từ xa**, mặc định **bật**. Máy ngủ thì điện thoại mất kết nối; màn hình vẫn tắt được. Giữ thức chạy cả khi dùng pin. Tắt remote hoặc thoát Orrery thì thôi giữ.

Chưa xử lý: macOS App Nap. Tham số giảm tốc nền của cửa sổ chỉ áp khi remote đã bật lúc mở app (bật giữa chừng cần khởi động lại Orrery; Settings chưa có chữ báo).

## 7. Mở pane từ Telegram / ntfy

Tin của 1 pane (chờ, hỏi, xin quyền, xong việc) có nút **Mở trên điện thoại** (Telegram) hoặc bấm vào thông báo (ntfy). Link dạng `https://orrery-relay.jinvu.workers.dev/o/<machineId>/<paneKey>` hoặc `orrery-remote://m/<máy>/p/<pane>`; app mở thẳng pane đó.

- Link chỉ có khi remote đang chạy, đã ghép ít nhất 1 điện thoại, và pane còn mở. Tin `job` / `limit` / `disk` / `note` không có link.
- Máy chưa ghép trong app: báo "Chưa ghép máy này". Pane đã đóng: báo pane không còn mở.
- Android App Links tự mở app cần relay trả `assetlinks.json`; chưa kiểm trên máy thật, và lệnh deploy relay kèm cert debug chưa chạy. iPhone dùng web app nên không dùng App Links.

## 8. Giới hạn

| Mục | Giá trị |
|---|---|
| Port LAN | 4320 |
| Mã QR ghép | 2 phút, 1 lần |
| Lỗi trước khi bị chặn IP | 20 / 10 phút → chặn 1 giờ, tái phạm 24 giờ, rồi 7 ngày |
| Kết nối relay cùng 1 IP | max 4 |
| Thiết bị không dùng | 30 ngày thì hết hạn |
| Phiên cùng lúc | max 16 |
| Attach pane / điện thoại | max 4 |
| Xác nhận trên điện thoại | 60 giây, max 4 xác nhận chờ |
| Prompt gửi từ điện thoại | max 2000 ký tự; gõ và submit ngay, kể cả khi agent đang chạy (chủ nhân 20/11/2026); dừng bằng phím stop / esc |
| Lệnh `ws.*` | 30 / phút (hợp đồng); gateway đếm chung max 240 lệnh / phút / phiên |
| Ghi file | 20 / phút, chỉ ghi đè file có sẵn, báo conflict nếu file đổi trên đĩa |
| Kích thước tin | 1 MiB |
| Không có dữ liệu trên LAN | 45 giây thì máy đóng phiên (app gửi ping ≤ 30 giây) |
| Relay Free plan | 100k request Durable Object / ngày; vượt thì lên Paid 5 USD / tháng |

Cỡ terminal: bên nào **đang gõ** thì cỡ bên đó áp vào terminal. Điện thoại chỉ xem thì giữ cỡ máy tính và cuộn ngang trong khung terminal. Điện thoại và máy tính focus riêng: lệnh từ điện thoại không đổi tab / pane đang xem trên máy. Không khoá app bằng vân tay; dựa vào khoá màn hình điện thoại.

Thao tác nguy hiểm (xoá branch, bỏ thay đổi, push, commit amend, chạy config lạ, cài đặt lại bản Android) hỏi xác nhận **trên điện thoại**, không hiện hộp trên máy. Ghép thiết bị mới vẫn xác nhận trên máy.

## 9. Máy tính thấy gì

- Chip điện thoại trên pane điện thoại vừa ra lệnh hoặc đang giữ cỡ (60 giây).
- Settings → "Lệnh từ điện thoại": 50 dòng gần nhất; thêm ghi chú trong inbox của session.
- Nút Ngắt mọi điện thoại.

## 10. Lỗi thường gặp

| Triệu chứng | Nguyên nhân hay gặp | Cách xử |
|---|---|---|
| Quét QR báo hết hạn | Quá 5 phút hoặc đã dùng | Bấm Thêm điện thoại lấy QR mới |
| Ghép không thấy máy | Khác Wi-Fi, hoặc router chặn mDNS (client isolation) | Cùng Wi-Fi, tắt AP isolation; QR có sẵn IP máy |
| LAN không vào được | Firewall chặn 4320 | Mục 4; hoặc dùng relay |
| Relay `error` | Máy không ra Internet, hoặc relay giới hạn | Kiểm mạng; `https://orrery-relay.jinvu.workers.dev/health` trả `ok` |
| Báo "máy đang khởi động lại" | Orrery thoát / reload renderer | Chờ, app tự nối lại |
| Settings báo lỗi keyring | OS không cho lưu key | Remote không bật được; mở khoá keyring / Credential Manager rồi thử lại |
| Điện thoại bị đóng `4401` | Thiết bị bị thu hồi hoặc hết 30 ngày | Ghép lại |
| Điện thoại bị đóng `4426` | App quá cũ so với máy | Cài bản app mới |
| Sửa file báo conflict | File đổi trên máy sau khi mở | Tải lại, không ghi đè |
| Gõ tiếng Việt lỗi trong terminal | Bàn phím gửi composition | Dùng khung nhập dòng (mặc định), gửi cả dòng |

## 11. Cài app

**Android (APK, chưa lên store)**: `cd apps/mobile && flutter build apk` (hoặc `--profile` để đo hiệu năng), file ở `apps/mobile/build/app/outputs/flutter-apk/`; cài bằng `adb install -r <file>.apk`. Package `dev.ccm.orrery.remote`, minSdk 24. Cần Rust toolchain (cargokit build 3 ABI).

**Build release và keystore cố định**: `cd apps/mobile && flutter build apk --release` (ký bằng key ở `apps/mobile/android/key.properties`). Thiếu `key.properties` hoặc thiếu 1 trong `storeFile`, `storePassword`, `keyAlias`, `keyPassword` thì Gradle dừng ở `validateSigningRelease` với thông báo rõ. Build debug / profile vẫn ký bằng debug key. Version app lấy từ `version:` trong `apps/mobile/pubspec.yaml`, đặt bằng version nguồn của desktop (trường `source` trong `apps/core/version.json`) cộng `+<build>`.
- Keystore: `D:\keys\orrery\orrery-remote.jks` (RSA 4096, alias `orrery-remote`, hạn 36500 ngày). `key.properties` đã gitignore, KHÔNG commit. Mật khẩu chỉ nằm trong `key.properties` và nơi chủ nhân cất.
- Sao lưu: copy file `.jks` và `key.properties` sang 2 nơi riêng (ví dụ ổ ngoài và password manager). Mất keystore thì mọi máy phải gỡ app rồi cài lại và ghép đôi lại. Build trên Mac và Windows phải dùng cùng keystore.
- Bản Compose (`apps/android`, song song tới cutover MC-H5): `node scripts/remote-apk.mjs --compose` (hoặc `ORRERY_PHONE_BUILD=compose`, `npm run dist:native` cũng nhận) ghi `apps/android/version.properties`, chạy `./gradlew :app:assembleRelease -Porrery.abis=arm64-v8a` ở `apps/android`, ký bằng `apps/android/key.properties`, kiểm cert với `apps/android/cert.sha256`, APK ở `apps/android/app/build/outputs/apk/release/app-release.apk`. Mặc định vẫn Flutter (`--flutter`); `--dry` in kế hoạch không build.
- Chữ ký đúng: SHA-256 của cert nằm ở `apps/mobile/android/cert.sha256` (1 dòng hex). Kiểm APK: `apksigner verify --print-certs <file>.apk` rồi so dòng `SHA-256 digest`.
- Máy đang cài bản ký debug key phải gỡ app trước khi cài bản mới (lỗi chữ ký), rồi ghép đôi lại.
- Hello của điện thoại gửi thêm `appVersion`, `appBuild`, `model`, `os`; welcome của desktop có `caps` (hiện `["devinfo"]`). Thiếu field thì coi như rỗng, bản cũ vẫn chạy.

**iPhone / iPad (web app, đang làm ở v98)**: dùng web app tải từ relay của bạn, không có app iOS native, không cần Mac hay tài khoản Apple Developer. Các bước cài web app lên màn hình chính và cài CA cho LAN sẽ bổ sung ở v98.

**Cài từ Settings (v106, card "Cài app lên điện thoại", trang Điều khiển từ xa, ngay dưới "Thêm điện thoại")**: 2 tab.

- **iPhone / iPad**: mã QR = `<relayUrl>/app/` lấy từ status (`relayUrl`), relay của chính người dùng, không hardcode domain nào. Chưa có relay thì card chỉ hiện ghi chú + nút "Cài relay" (cuộn tới mục relay cùng trang). 3 bước: mở link bằng Safari, bấm Chia sẻ, Thêm vào MH chính.
- **Android, "Qua Wi-Fi"**: chọn file APK một lần (hộp thoại chọn file của máy; nếu có `apps/mobile/build/app/outputs/flutter-apk/*.apk` trong repo lúc build app thì gợi ý file mới nhất). Đường dẫn lưu trong `config.json` của remote (`apkPath`). Bấm "Hiện mã QR" tạo token ngẫu nhiên 128 bit, hạn 10 phút (tạo token mới thì token cũ hết hiệu lực, đổi / bỏ file cũng huỷ token). QR = `http://<IP LAN>:<port>/install/<token>/orrery.apk`; máy có nhiều IP LAN thì chọn IP trong ô chọn. Cần bật điều khiển từ xa (dùng chung listener LAN port 4320). Android có thể hỏi cho phép cài từ trình duyệt: cho phép một lần rồi bấm Cài đặt.
- **Android, "Link tải"**: dán link tải APK của bạn (cloud riêng), chỉ nhận `https://`, lưu ở `apkUrl`; QR = link đó.
- Cài xong: ghép đôi bằng mã QR ghép đôi ở mục "Thêm điện thoại".

Bảo mật đường `/install/`: chỉ phục vụ đúng 1 file đã chọn (đuôi `.apk`, ≤ 1 GiB), chỉ `GET` / `HEAD`, đường dẫn phải khớp tuyệt đối, so token constant-time; IP điện thoại phải là IPv4 riêng (10/8, 172.16/12, 192.168/16), IP khác nhận 403; sai token, hết hạn, đường khác nhận 404. Vẫn qua guard chặn IP + rate limit LAN như kết nối WS. Không có thư mục, env, khoá hay dữ liệu PTY nào đi qua đường này. Chi tiết giao thức: `docs/remote-integration.md` §1.

### Web app iPhone và relay: đánh đổi

- Web app được relay phát: code chạy trên iPhone đến từ relay Cloudflare của chính bạn, không đến từ store.
- Ai kiểm soát tài khoản Cloudflare đó có thể sửa code web app. Bật 2FA cho tài khoản Cloudflare, giữ API token kín.
- Mã hoá đầu cuối vẫn là Noise giữa iPhone và máy tính. Nhưng code chạy Noise trên iPhone do relay phát, nên tin relay = tin code đó.

## 12. Dữ liệu và bảo mật

- Trên máy: `<data>/remote/config.json` + `devices.json` (key bí mật nằm trong keyring OS, không nằm trong 2 file này).
- Trên điện thoại: key và token relay trong Keychain / Keystore (flutter_secure_storage); cache snapshot trong thư mục cache của app, không backup.
- Relay không log, không đọc nội dung.
- Env, secret, app key, token PTY không bao giờ ra điện thoại.

### Chặn IP, danh sách tin cậy, nhật ký, cảnh báo (v98)

- **Tự chặn**: một IP gây 20 lỗi trong 10 phút (bắt tay sai, token sai / hết hạn / bị thu hồi, mã hoặc vé ghép sai, thử quá nhanh, gói tin sai / quá cỡ) bị chặn **1 giờ**; bị chặn lại trong 7 ngày sau đó thì **24 giờ**, rồi **7 ngày**. Áp ở cả cổng LAN của máy và relay. IPv6 bị chặn theo cả dải /64.
- **Không bao giờ tự chặn**: IP trong **danh sách tin cậy**, và IP đang có (hoặc vừa có trong 10 phút) phiên hợp lệ của điện thoại đã ghép — tức là cả các máy khác sau cùng router / NAT (IPv4) hoặc cùng dải /64 (IPv6) với điện thoại đó. Trên relay, điện thoại đã ghép vẫn vào được dù IP của nó bị tự chặn nếu nó vừa mở phiên thành công trong 24 giờ qua (ví dụ dùng chung IP 4G với kẻ dò); chỉ có token mà không có khoá của điện thoại thì không được miễn.
- **Xem và gỡ**: Settings → Điều khiển từ xa → **IP bị chặn**: IP / dải — IPv6 theo /64, nơi chặn (LAN / relay / chặn tay), lý do, số lỗi, lúc chặn, hết hạn, bậc. **Gỡ** từng IP hoặc **Gỡ hết** (hỏi lại). Máy tính luôn gỡ được vì đây là thao tác trên chính máy, không cần điện thoại nối được; chặn chỉ áp cho điện thoại, không bao giờ áp cho kết nối relay của máy tính.
- Huỷ mã ghép: một IP sai mã 5 lần thì IP đó không dùng được mã đang hiện; tổng 20 lần sai thì mã bị huỷ. Trong cùng Wi-Fi, 4 máy là đủ huỷ mã của bạn — chỉ làm hỏng lượt ghép đó, bấm Mã mới.
- **Chặn tay**: nhập IP hoặc dải CIDR (IPv4 tối thiểu /8, IPv6 tối thiểu /16), chọn 1 giờ / 1 ngày / 7 ngày / 30 ngày / vĩnh viễn. Không chặn được dải đang có điện thoại nối (thu hồi điện thoại thay vào đó). Chặn tay áp cho mọi kết nối, kể cả điện thoại đã ghép, và máy tính tự áp cả khi relay chưa cập nhật. Gỡ 1 IP không gỡ dải chặn tay rộng hơn chứa nó.
- **Tin cậy**: thêm mạng nhà / văn phòng (IP hoặc CIDR, max 32). Danh sách tin cậy và chặn tay lưu trên máy (`<data>/remote/guard.json`) và tự đồng bộ lên relay mỗi lần nối.
- **Nhật ký truy cập**: 500 lần nối / lỗi gần nhất (giờ, IP, quốc gia nếu qua relay, đường, thiết bị, kết quả, lý do, số lần lặp). Không ghi mã ghép, vé, token, khoá. Lưu trên máy (`<data>/remote/access.json`), không gửi đi đâu. Mỗi dòng có nút "Không phải tôi": hỏi lại rồi thu hồi điện thoại và chặn IP đó. Điện thoại xem được 20 lần nối gần nhất của chính nó (Cài đặt > Nhật ký truy cập), IP che một phần.
- **Cảnh báo** (thông báo trên máy + Telegram nếu đã bật Telegram và bật cảnh báo + thông báo đẩy tới các điện thoại khác đã bật push): thiết bị mới vừa ghép; có IP bị chặn (gộp, tối đa 1 lần / giờ); điện thoại đã ghép nối qua relay từ quốc gia chưa thấy (tối đa 1 lần / giờ / thiết bị). Tin Telegram (có thể vào nhóm có người khác) và thông báo đẩy không chứa IP hay tên thiết bị; chi tiết xem trên máy tính.
- Relay dựng trước v98: bấm **Cập nhật relay** để có chặn IP và giới hạn 4 kết nối / IP ở relay; chưa cập nhật thì chỉ cổng LAN chặn.

## 13. Dựng relay và thông báo đẩy trong Settings

Settings → Điều khiển từ xa có hai khối, không cần đọc docs hay chạy lệnh.

**Relay (ngoài mạng nhà)** — dùng tài khoản Cloudflare miễn phí của bạn:

Cách nhanh (máy có Node.js): bấm **"Cài relay 1 chạm"**. Đã đăng nhập wrangler thì relay được deploy luôn; chưa thì trình duyệt mở trang Cloudflare, bấm Allow rồi quay lại. Nhiều account thì chọn một rồi bấm "Dựng relay". Tiến độ: đăng nhập Cloudflare, deploy relay, chờ relay phản hồi; có nút Huỷ. Lỗi deploy hiện kèm vài dòng cuối của wrangler (đã che email và chuỗi dài giống secret). Account chưa có địa chỉ workers.dev thì app hiện nút mở Cloudflare Workers, mở một lần rồi thử lại.

Không có Node.js, hoặc muốn dùng token: bấm **"Dùng token"**.

1. Bấm "Tạo token": trang Cloudflare mở với đúng 2 quyền đã điền sẵn (Workers Scripts Edit, Account Settings Read). Bấm Continue, Create Token, Copy.
2. Quay lại Orrery: app tự đọc token vừa copy (chỉ nhận token Cloudflare dạng `cfut_` / `cfat_`, trong 15 phút sau khi bấm "Tạo token") và kiểm tra. Vẫn dán tay được vào ô rồi "Kiểm tra". Token được cất trong Keychain / Credential Manager của máy, không hiện lại trên màn hình.
3. Chỉ có một account thì app dựng relay luôn; nhiều account thì chọn rồi "Dựng relay". Rời trang giữa chừng không dừng việc dựng; mở lại sẽ thấy tiến độ.
4. Xong: địa chỉ relay (nút Sao chép), account, và "Cập nhật relay" khi bản kèm app mới hơn (relay dựng 1 chạm cập nhật bằng wrangler, không cần token). Nếu relay chưa phản hồi ngay, đó là DNS đang lan, chờ vài phút.

"Gỡ" hỏi hai kiểu: chỉ gỡ khỏi máy này, hoặc xoá luôn Worker trên Cloudflare (app hỏi xác nhận thêm một lần). Chưa xoá Worker thì nó vẫn nằm trong account của bạn.

Điện thoại ghép nối trước khi có relay cần ghép lại để dùng relay; điện thoại đã ghép với relay này không cần làm gì thêm.

**Thông báo đẩy** — dùng project Firebase của bạn:

1. Firebase console → Add app → Android, package `dev.ccm.orrery.remote` → tải `google-services.json`.
2. Project settings → Service accounts → Generate new private key → tải file khoá.
3. Thả cả hai file vào vùng thả (hoặc "chọn file"). App nhận diện theo nội dung nên không cần đúng tên file; mỗi loại hiện dấu ✓ kèm tên project. Hai file khác project, file quá 64 KB hay không phải JSON Firebase đều bị báo ngay trên màn hình.
4. "Cài thông báo đẩy". Xong: project id, số điện thoại đã đăng ký, "Gửi thử" (chọn điện thoại khi có nhiều máy), "Gỡ".

Nội dung hai file chỉ nằm trong bộ nhớ của trang đến lúc gửi cho app, rồi app cất khoá trong Keychain; không lưu vào localStorage hay log.

**Thông báo trên iPhone / iPad (web app, v98)** — không cần Firebase. Mỗi máy tính tự tạo một khoá VAPID cất trong Keychain / Credential Manager và gửi Web Push thẳng tới Apple (hoặc Edge / Chrome / Firefox nếu mở web app trên máy khác), không qua relay:

1. iPhone / iPad: mở web app từ relay, Chia sẻ → Thêm vào Màn hình chính, rồi mở từ biểu tượng đó (Safari chỉ cho bật thông báo khi chạy từ Màn hình chính).
2. Cài đặt → Thông báo → dòng "Thông báo đẩy" → "Bật" → cho phép. Mỗi máy tính đang nối được đăng ký riêng ("Đang bật · 2 máy tính").
3. Chuông trên thẻ từng máy ở Home tắt / bật thông báo từ máy đó; 3 nhóm (chờ / xong / lỗi) và "Kèm nội dung" áp cho mọi máy.

Thông báo có nội dung (ngoại lệ thứ 8 trong `CLAUDE.md`): tiêu đề `agent · session · dự án`, thân là câu hỏi / quyền đang chờ, "Xong sau 12m" hoặc lỗi; secret bị che, cắt 120 ký tự, hiện cả trên màn khoá. Tắt "Kèm nội dung" thì về chữ cố định. Nội dung Web Push được mã hoá đầu cuối (RFC 8291): Apple / Microsoft / Google chỉ thấy gói mã hoá. Thông báo Android (FCM) có nội dung được mã hoá bằng khoá của chính điện thoại (X25519 + ChaCha20-Poly1305, Google chỉ thấy gói mã hoá); app tự giải mã rồi hiện, không mở được thì hiện chữ cố định. Thông báo đầu tiên sau khi cài / cập nhật app vẫn là chữ cố định: điện thoại phải nhận được một tin khi app chạy nền thì máy tính mới chuyển sang gửi nội dung (để không mất thông báo nếu Android chặn app chạy nền); không mở app quá 48 giờ thì lại về chữ cố định cho tới lần mở sau. Chỉ máy đã ghép mới tạo được nội dung mà điện thoại mở được. Trên Android: Cài đặt → Thông báo → "Kèm nội dung". Cảnh báo bảo mật luôn là chữ cố định. Không push khi app đang mở trên điện thoại; chạm thông báo mở thẳng pane.

Trên máy tính: Settings → Điều khiển từ xa → khối thiết bị → nút **Thông báo điện thoại** (chuông, "Bật 2 / 3") mở danh sách điện thoại đã ghép; mỗi dòng có trạng thái (biểu tượng + chữ + màu: đang bật · Web Push / FCM · kèm nội dung, tắt trên máy tính này, chưa bật trên điện thoại) và công tắc bật / tắt push cho riêng điện thoại đó, không cần huỷ ghép. Chi tiết giao thức: `docs/remote-integration.md` §7.6.

Đổi tên hiển thị: desktop sửa tên điện thoại đã ghép ngay trong list (alias lưu trong `devices.json`, giữ tên gốc điện thoại gửi), điện thoại đổi tên máy tính cục bộ; hai bên không đồng bộ tên. Điện thoại đổi tên session bằng lệnh `terminal.alias` có sẵn, cùng alias với desktop.

## 14. Khoá app điện thoại

App Orrery Remote khoá bằng vân tay / khuôn mặt hoặc PIN / mẫu hình / mật khẩu khoá màn hình của máy (`local_auth`), lớp 2 cạnh khoá ghép Noise. Bật mặc định; lần đầu mở app phải xác thực, sau đó phiên mở khoá có hạn mặc định 1 giờ (Mỗi lần mở · 15 phút · 1 giờ · 4 giờ, chỉnh ở nút khoá trên màn danh sách máy; đổi hoặc tắt phải xác thực trước).

Khi khoá app đóng mọi kết nối tới máy tính (LAN và relay), không mở kết nối mới và không hiện session / terminal; tap thông báo hoặc deep link lúc đang khoá được giữ lại, xác thực xong mới mở. Android đặt `FLAG_SECURE` nên recent apps không lộ nội dung. Mốc mở khoá chỉ nằm trong RAM (đồng hồ đơn điệu + giờ máy, lấy số lớn hơn nên chỉnh giờ lùi không kéo dài phiên); process chết hoặc reboot thì khoá lại. Máy chưa đặt khoá màn hình: màn khoá báo cần đặt, có nút mở cài đặt bảo mật; chỉ ở trạng thái đó mới có nút "Tắt khoá app" kèm cảnh báo.

### Web app (iPhone / iPad) (WP-65)

Sau khi ghép xong máy đầu tiên, nếu thiết bị có WebAuthn platform authenticator và khoá chưa bật, web app hỏi một lần "Bật khoá Face ID?" (Face ID / Touch ID / khoá màn hình theo nền tảng): Bật tạo passkey, Để sau bỏ qua. Huỷ hoặc lỗi chỉ báo nhẹ, không chặn dùng app; đã hỏi một lần là không hỏi lại (Cài đặt vẫn bật được). Trong editor, file đang sửa mà đổi trên máy tính (`fs.changed`, đã `fs.watch` root) thì hiện banner "File đã đổi trên máy": Tải lại bỏ bản đang sửa, Giữ bản của tôi lấy mốc mới rồi cho Lưu đè.

## 15. Quyền từng điện thoại (role, v120)

Mỗi điện thoại đã ghép có 1 role, đặt ở Orrery → Settings → Điều khiển từ xa → danh sách điện thoại (Chỉ xem / Chat / Toàn quyền mỗi dòng). Điện thoại mới ghép là `full`; thiết bị cũ không có role cũng là `full`. Đổi role khi phiên đang mở có hiệu lực ngay, không phải ghép lại.

| Role | Được | Không được |
|---|---|---|
| `view` | Xem: danh sách session, chat, terminal, file, Changes, Git Log, Run log, Pipeline, "Trạng thái các máy"; tải APK được gửi tới | Gõ, gửi tin, trả lời menu |
| `chat` | Như `view` + gửi tin vào agent (kể cả slash command như `/model`, `/clear`), trả lời menu quyền (approve / deny / stop / esc / 1-9), snooze, dismiss | Gõ terminal tuỳ ý, gửi tin bắt đầu bằng `!`, mở / đóng / đổi tên pane, ghi file, git ghi, Run start / stop, Máy test |
| `full` | Toàn quyền như trước | |

- Chỉ `full` mới ghi hoặc gửi được text bắt đầu bằng `!` (shell mode của Claude Code / Codex, chạy lệnh thẳng không qua agent).
- Desktop là nơi chặn thật: lệnh bị từ chối trả lỗi `denied` / `role` và ghi vào nhật ký truy cập. App Android đọc role từ `hello` (và event `device.role` khi đổi giữa phiên) rồi khoá nút tương ứng: composer, terminal input, phím menu quyền, Run start / stop / reload, Máy test, mở / đóng / đổi tên / chuyển / mở lại / compact pane, sửa và lưu file, gửi ảnh, stage / commit / discard, fetch / push / tạo / xoá branch, checklist, gửi clipboard. Gõ `!` khi không đủ quyền thì app hiện toast báo cần quyền Toàn quyền. Lệnh nào bị desktop từ chối với lý do `role` (vd lưu prompt) thì app hiện toast "điện thoại này không đủ quyền".
- Desktop cũ không gửi `role` thì app coi là `full`.

## 16. Cảnh báo đẩy mới (v120): đụng file và crash

Hai loại push thêm vào cùng kênh thông báo `alerts` (Android, importance cao, hiện cả khi app đang mở). Theo công tắc "Kèm nội dung" của từng điện thoại (mục 13); tắt thì chỉ có chữ cố định, không tên file / app / máy.

- **Đụng file xuyên project (clash)**: 2 project khác nhau cùng sửa 1 file trong 10 phút. Có nội dung: "Đụng file xuyên project", `<file>: <a> và <b> cùng sửa trong 10 phút`. Chạm thông báo mở pane vừa sửa (không có pane thì mở máy).
- **Crash trên máy test (crash)**: QA lab trên máy tính theo dõi crash nền của thiết bị adb; khi có crash, điện thoại nhận `<app> bị crash` kèm số lần, tên máy và 2 dòng exception. Tên máy giống serial (`emulator-*`, có `:`, hoặc từ 8 ký tự chữ số liền) bị bỏ. Chạm thông báo mở màn Máy test (máy có cap `qadev`), không thì mở máy.
- Giới hạn: mỗi loại max 1 push / 60 giây, các cảnh báo trong 60 giây đó gộp thành "+N file khác" / "+N lỗi khác" ở push kế tiếp; cùng file + cặp project chỉ 1 lần / 10 phút; vẫn qua quota 20 / giờ / thiết bị và công tắc push của điện thoại. Nội dung max 120 ký tự, secret bị che.
- Chi tiết: `docs/remote-integration.md` §7.8.

## 17. Pipeline, gói việc, dải subagent, trạng thái các máy (v120)

- **Pipeline và gói việc**: màn "Pipeline và gói việc" liệt kê, theo từng project của các pane đang mở (max 6), pipeline (phase, trạng thái, gate đang chờ) và gói việc `WP-<n>` (spec, report `DONE` / `PARTIAL` / `BLOCKED`, thay đổi so với nhánh gốc). Mọi role xem được. Nút **Merge** của gói việc (cần `full`) chỉ **điền sẵn** lệnh `node ~/.claude/jin/scripts/wp-pane.mjs merge <n> --repo <root>` vào shell pane mới, không bao giờ nhấn Enter: bạn phải tự chạy, giống nút Merge trên desktop. Không gửi đường dẫn; ghi chú và gate đã che secret, cắt 200 ký tự.
- **Dải subagent trong chat**: chat của 1 session có dải thời gian các subagent (tên hoặc loại, trạng thái, thụt lề theo parent). App tự dựng từ snapshot của agent, không gọi thêm lệnh, không hiện mô tả, tool args hay đường dẫn file.
- **"Trạng thái các máy"**: tile ở Home và trang riêng, mỗi project trên mỗi máy một dòng: branch, ahead / behind, handoff mới nhất (tên + giờ), số phase pipeline chưa xong, các agent đang chạy. Lấy từ lệnh `machine.state` (mọi role). Nút handoff (cần `full`) cũng chỉ điền sẵn câu `Read .planning/<tên> and continue the work from where it stops.`, không nhấn Enter.

## 18. Gửi APK / AAB tới điện thoại (v120)

Từ Bảng Release trên máy tính: chọn file APK (phải nằm trong project đã cấp quyền, qua kiểm build) → Gửi → Điện thoại. Điện thoại nhận push "APK sẵn sàng để cài" (chi tiết chỉ khi có "Kèm nội dung").

- Cùng Wi-Fi: tải thẳng qua LAN. Khác mạng: tải qua relay bằng **vé dùng 1 lần**, hết hạn sau **600 giây**, gắn với đúng 1 điện thoại (điện thoại khác dùng vé đó nhận `used`), tải theo khúc 256 KiB qua phiên mã hoá, vé đóng khi xong khúc cuối. Tối đa 4 vé cùng lúc.
- Điện thoại kiểm kích thước + SHA-256 trước khi cài. File đổi hoặc mất giữa chừng thì báo lỗi.
- Không có đường dẫn nào ra điện thoại. Chậm hơn LAN vì mỗi khúc là 1 vòng hỏi đáp qua relay.

## 19. Điều khiển máy test adb từ điện thoại (v120, role `full`)

Màn **Máy test** (chỉ hiện khi máy tính báo cap `qadev`): thiết bị adb online của máy tính (max 16) và app build gần nhất (max 8). Cần role `full`.

- 5 hành động: ảnh chụp màn hình (JPEG tĩnh, không stream video, không logcat mới; log xem ở Run log), cài, mở, xoá dữ liệu, cài lại.
- **Xoá dữ liệu** (wipe) và **cài lại** (reinstall) hỏi xác nhận trên điện thoại trước khi chạy.
- Lỗi trả mã ngắn (`not-connected`, `no-apk`, `signature`, `storage`...), không kèm serial.

## 20. Link xem chỉ-đọc cho người khác (v120, F18)

Orrery → Settings → Điều khiển từ xa → **Chia sẻ xem**: chọn 1 đến 16 pane terminal (Claude / Codex / shell) và hạn từ **30 phút đến 24 giờ**. Cần relay đã dựng. Link dạng `<relay>/app/g#<code>`; mã nằm sau dấu `#` nên không bao giờ tới relay.

- Vé dùng **1 lần**; max 5 link sống, max 10 lần tạo / giờ. Người nhận không cần ghép đôi.
- Khách chỉ thấy danh sách pane được chọn, trạng thái, và chat đã che secret (đường dẫn file chỉ còn tên). Không gõ, không mở pane khác.
- Hết hạn hoặc bấm **Thu hồi** thì phiên khách đóng ngay. Link chỉ nằm trong RAM của Orrery: tắt app là mọi link chết.
- Mỗi lần khách mở / đóng / bị từ chối ghi vào nhật ký truy cập (thiết bị `guest`).
