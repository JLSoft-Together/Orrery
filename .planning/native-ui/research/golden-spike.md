# Spike WP-02.6: proxy `asserted` cho golden export

Kết luận: **proxy đạt, dùng proxy** (không cần khai tay theo từng `it`), kèm 3 hạn chế đã biết bên dưới.

## Cách đo

- Cơ chế: `setup.ts` bọc hàm export bằng `vi.spyOn` (hoạt động trên namespace module của app; `vi.spyOn` trên `vitest.expect` thì KHÔNG được: "Module namespace is not configurable in ESM"). Output object / array được trả cho test dưới dạng `Proxy` ghi path các property own mà test đọc (trong đó có phần `toEqual` / `toMatchObject` / `toContainEqual` tự duyệt). Output primitive không proxy được nên mặc định `asserted = ["$"]`.
- Chuẩn hoá path: index mảng thành `[]`, đuôi `[n]` / `.length` gộp về mảng cha, path cha bị bỏ khi có path con.
- Chuẩn so: truth đọc tay từng `expect` trong 16 cặp (test, hàm) ở `research/golden-spike-truth.json`.
- Lệnh: `node scripts/golden-export.mjs --spike` (chạy vitest 2 TZ, so với truth).

## Số đo (3 module, 16 cặp test/hàm, 45 trường truth)

| Module | Cặp | Trường truth | Bắt đúng | Thừa | Thiếu |
|---|---|---|---|---|---|
| `commit_graph` | 9 | 33 | 33 | 0 | 0 |
| `session_sort` | 4 | 5 | 5 | 0 | 0 |
| `usage` | 3 | 3 | 3 | 0 | 0 |
| Tổng | 16 | 45 | 45 | 0 | 0 |

recall 100%, precision 100% (ngưỡng spec 95%).

## Cảnh báo độ tin cậy của số đo

1. Truth do cùng người viết proxy đọc; viết truth sau khi đã thấy output proxy lần đầu (bias xác nhận). Chủ nhân hoặc agent review nên đọc lại 16 dòng truth độc lập.
2. Mẫu nhỏ (45 trường, 3 module). 29 trong 45 trường nằm ở `commit_graph`.
3. Thử thêm 7 `it` giả (không commit): `toHaveLength` ra `rows`, `toMatchObject` chỉ ra đúng các trường trong object mẫu, `toHaveProperty` ra đúng 1 trường, `toBe` identity ra `rows`. 2 trường hợp thừa: test đọc trường để dùng làm số khác ngoài `expect` (`const w = rows[0].width; expect(...).toBe(w - 1)`) và đọc mà không assert (`void r.rows[0].color`): proxy tính cả hai là asserted.

## Hạn chế đã biết

- **Đọc ngoài `expect`** bị tính là asserted (thừa trường). Chiều nguy hiểm thấp: Rust chỉ phải khớp thêm, không bao giờ thiếu. Case thừa phát hiện khi review diff JSON.
- **Output primitive** (`number`, `string`, `boolean`) luôn `asserted: ["$"]` kể cả khi test chỉ dùng làm bước trung gian. Gọi ở module scope (ngoài `it`) bị bỏ qua.
- **Thuộc tính không tồn tại** (`expect(x.foo).toBeUndefined()`) không ghi được (chỉ ghi property own); case kiểu này viết `handwritten`.
- Hàm async và output `Map` / `Set` / class instance không bọc proxy (output vẫn được ghi, `asserted` rỗng): module có kiểu này cần khai `asserted` tay trong case hoặc viết `handwritten`.
- Hàm gọi nội bộ trong cùng module (vd `freeSlot` trong `extendGraph`) không bị spy bắt (spy chỉ bắt lời gọi từ test, qua namespace).

## Đo độc lập và luật review (cập nhật)

Truth độc lập (`/private/tmp/claude-501/s/620625706917/scratchpad/golden-truth-independent.json`): 44/45 trường, recall 100%, precision 97,8%. Lệch duy nhất: `sortSessions [].status` trong `groupSessions > keeps the given sort inside each group`, do `groupSessions` đọc `status` của output gián tiếp.

Đọc gián tiếp tính là asserted là **có chủ đích**: giá trị mà code dưới test đọc từ output rồi đưa vào `expect` thì Rust cũng phải khớp; thừa trường chỉ làm cổng chặt hơn, không bao giờ để lọt.

Luật review case: (1) đọc `asserted` của từng case sinh mới, trường nào test gốc không thật sự kiểm thì ghi `known_diff` hoặc sửa test gốc; (2) trường do đọc gián tiếp được giữ nếu Rust có dùng giá trị đó; (3) case `asserted` rỗng (object output không bị đọc) phải xem lại test gốc; (4) throw được ghi `{"$throw": "Name: message"}` và test Rust phải kỳ vọng lỗi tương ứng.
`usage`: giữ `tzFree: false` vì module tính theo ngày local (`dayKey`); `dayKey`, `seriesTokens`, `seriesValue` bỏ khỏi targets vì không test nào gọi qua namespace (dayKey chỉ gọi ở module scope).
