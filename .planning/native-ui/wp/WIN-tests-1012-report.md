# WIN tests 10/12 - bao cao

1. ui-api contract_*: fake adb theo nen tang (adb sh tren unix, adb.cmd tren Windows), with_base/with_root escape JSON, strip_verbatim cho temp dir, set LOCALAPPDATA/APPDATA/ProgramFiles trong world (adb that cua may lot vao), serve() http doc het body, norm them dang dau gach cheo. File: ui-api/tests/rd/mod.rs, pv/mod.rs, repo/mod.rs, repo/script.rs, contract_tools.rs.
2. core-prefs: do checkout autocrlf (khong phai production). apps/core/.gitattributes: fixtures/** va golden/** la -text; working tree da doi ve LF.
3. e2e-host security.rs: ham home() dung USERPROFILE tren Windows.
4. term-core: blob .bin da mat CR (commit tu Windows autocrlf), generator sinh CRLF. Chay gen_fixtures --ignored sinh lai 21 file .bin (CRLF), -text giu nguyen byte. expect khop.
5. telegram ci_done: test race, poll thread gui getUpdates lam last() khong phai sendMessage. Them last_sent() loc sendMessage. File core-desk/src/telegram/tests.rs.
6. core-disk: scan level light/balanced dung THREAD_MODE_BACKGROUND_BEGIN tren Windows, doi CPU bi doi khi may tai. Test doi sang level max (BELOW_NORMAL). File core-disk/tests/dupes.rs.
7. accounts_prepare_40_items_is_fast: chay rieng 3 lan pass (50-60 ms cho ca test). Chi fail khi chay song song toan workspace. Khong sua nguong.
8. clippy core-procs/src/win/mod.rs: dung as_chunks::<2>().
