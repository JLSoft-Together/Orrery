# core-instance-turnover: mở lần hai lúc bản kia đang khởi động hoặc đang thoát (2026-12-18)

- `core-instance/src/flow.rs::second_instance`: chờ max 20s (`TURN_WAIT`) tới khi bản kia trả lời, hoặc nhả khoá thì tiếp quản.
- `core-instance/src/turnover.rs`: `begin_close` đánh dấu đang thoát (ctl trả `closing`) + ghi `instance.closed`; `closed_within` cho `apps/win/src/boot/fatal.rs::port_frees` chờ cổng max 10s, không có bản vừa thoát thì 0,5s.
- Test: `core-instance/tests/turnover.rs`, `apps/win/tests/window_reopen.rs`.
