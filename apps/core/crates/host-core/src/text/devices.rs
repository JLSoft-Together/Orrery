use serde_json::Value;

pub struct Text {
    pub cancel: &'static str,
    pub rec_save_title: &'static str,
    pub rec_filter: &'static str,
    pub pull_title: &'static str,
    pub push_title: &'static str,
    pub release_pick_title: &'static str,
    pub capture_pick_title: &'static str,
    pub capture_missing_title: &'static str,
    pub vi: bool,
}

pub const EN: Text = Text {
    cancel: "Cancel",
    rec_save_title: "Save screen recording",
    rec_filter: "MP4 video",
    pull_title: "Pull to folder",
    push_title: "Push files to the device",
    release_pick_title: "Choose the APK or AAB to verify",
    capture_pick_title: "Folder for screenshots and recordings",
    capture_missing_title: "Capture folder not available",
    vi: false,
};

pub const VI: Text = Text {
    cancel: "Huỷ",
    rec_save_title: "Lưu video quay màn hình",
    rec_filter: "Video MP4",
    pull_title: "Kéo về thư mục",
    push_title: "Đẩy file vào thiết bị",
    release_pick_title: "Chọn APK hoặc AAB để kiểm chữ ký",
    capture_pick_title: "Thư mục lưu ảnh chụp và video quay",
    capture_missing_title: "Không dùng được thư mục chụp / quay",
    vi: true,
};

pub fn devices_text(locale: &str) -> &'static Text {
    if locale == "en" {
        &EN
    } else {
        &VI
    }
}

pub fn clip(s: &str) -> String {
    if s.chars().count() > 300 {
        format!("{}…", s.chars().take(300).collect::<String>())
    } else {
        s.to_owned()
    }
}

fn field_text(p: &Value, key: &str) -> String {
    match p.get(key) {
        None | Some(Value::Null) => String::new(),
        Some(Value::String(s)) => s.clone(),
        Some(other) => other.to_string(),
    }
}

pub struct Ask {
    pub message: String,
    pub detail: String,
    pub ok: String,
}

impl Text {
    pub fn capture_missing_body(&self, dir: &str) -> String {
        if self.vi {
            format!("Không tìm thấy {dir} (đã rút ổ?). Video quay tạm ghi vào thư mục temp và ảnh chụp đi qua clipboard cho tới khi thư mục có lại.")
        } else {
            format!("{dir} cannot be found (drive removed?). Recordings go to the temp folder and screenshots to the clipboard until it is back.")
        }
    }

    fn who(&self, p: &Value) -> String {
        let named = field_text(p, "device");
        let (serial, pkg) = (field_text(p, "serial"), field_text(p, "pkg"));
        let name = if !named.is_empty() {
            named
        } else if serial.is_empty() {
            String::new()
        } else {
            field_text(p, "name")
        };
        let device = match (name.is_empty() || name == serial, serial.is_empty()) {
            (true, true) => String::new(),
            (true, false) => serial,
            (false, true) => name,
            (false, false) => format!("{name} ({serial})"),
        };
        let mut lines = Vec::new();
        if !device.is_empty() {
            lines.push(format!("{}: {device}", if self.vi { "Thiết bị" } else { "Device" }));
        }
        if !pkg.is_empty() {
            lines.push(format!("{}: {pkg}", if self.vi { "Ứng dụng" } else { "App" }));
        }
        lines.join("\n")
    }

    fn lead(&self, p: &Value, sep: &str) -> String {
        let w = self.who(p);
        if w.is_empty() {
            w
        } else {
            w + sep
        }
    }

    pub fn ask(&self, p: &Value) -> Option<Ask> {
        let t = |k: &str| field_text(p, k);
        let vi = self.vi;
        let ask = |message: String, detail: String, ok: &str| Some(Ask { message, detail, ok: ok.to_owned() });
        match p.get("kind").and_then(Value::as_str)? {
            "remove" => {
                let ids: Vec<String> = p.get("ids")?.as_array()?.iter().map(|v| v.as_str().map(str::to_owned)).collect::<Option<_>>()?;
                let n = ids.len();
                let message = match (vi, n) {
                    (true, 1) => "Quên thiết bị này?".to_owned(),
                    (true, _) => format!("Quên {n} thiết bị?"),
                    (false, 1) => "Forget this device?".to_owned(),
                    (false, _) => format!("Forget {n} devices?"),
                };
                let tail = if vi {
                    "Orrery sẽ không hiện và tự kết nối các thiết bị này nữa. Không có gì trên thiết bị bị thay đổi."
                } else {
                    "Orrery stops listing and auto-connecting them. Nothing on the devices changes."
                };
                ask(message, format!("{}\n\n{tail}", ids.join("\n")), if vi { "Quên" } else { "Forget" })
            }
            "wipe" => {
                let name = p.get("name")?.as_str()?;
                if vi {
                    ask(format!("Xoá toàn bộ dữ liệu của emulator {name}?"), "Ứng dụng, tài khoản, file và snapshot trong thiết bị ảo này sẽ bị xoá, rồi nó khởi động như mới. Không hoàn tác được.".into(), "Xoá và khởi động")
                } else {
                    ask(format!("Wipe all data of the emulator {name}?"), "Apps, accounts, files and snapshots inside this virtual device are erased, then it starts like new. This cannot be undone.".into(), "Wipe and start")
                }
            }
            "fs-delete" => {
                let (name, dir, at) = (t("name"), p.get("dir") == Some(&Value::Bool(true)), t("where"));
                if vi {
                    let m = if dir { format!("Xoá thư mục {name} cùng mọi thứ bên trong khỏi thiết bị?") } else { format!("Xoá {name} khỏi thiết bị?") };
                    ask(m, format!("{}{at}\n\nKhông hoàn tác được.", self.lead(p, "\n")), "Xoá")
                } else {
                    let m = if dir { format!("Delete the folder {name} and everything in it from the device?") } else { format!("Delete {name} from the device?") };
                    ask(m, format!("{}{at}\n\nThis cannot be undone.", self.lead(p, "\n")), "Delete")
                }
            }
            "fs-replace" => {
                let (name, at) = (t("name"), t("where"));
                if vi {
                    ask(format!("Thay {name} trên thiết bị?"), format!("{}{at} đã có và sẽ bị ghi đè.", self.lead(p, "\n")), "Thay")
                } else {
                    ask(format!("Replace {name} on the device?"), format!("{}{at} already exists and will be overwritten.", self.lead(p, "\n")), "Replace")
                }
            }
            "perf-cold" => {
                let pkg = t("pkg");
                if vi {
                    ask(format!("Đo thời gian mở nguội của {pkg}?"), "Ứng dụng sẽ bị dừng trước (trạng thái chưa lưu trong app sẽ mất), rồi activity khởi chạy được mở và thời gian mở được đọc lại.".into(), "Dừng và mở app")
                } else {
                    ask(format!("Measure a cold start of {pkg}?"), "The app is stopped first (unsaved state in it is lost), then its launcher activity is started and the start time is read.".into(), "Stop and start app")
                }
            }
            "clear-data" => {
                let pkg = t("pkg");
                if vi {
                    ask(format!("Xoá dữ liệu của {pkg}?"), format!("{}Ứng dụng bị dừng, mọi dữ liệu, cài đặt và tài khoản đăng nhập trong app trên thiết bị này bị xoá. Không hoàn tác được.", self.lead(p, "\n\n")), "Xoá dữ liệu")
                } else {
                    ask(format!("Clear the data of {pkg}?"), format!("{}The app is stopped and all its data, settings and signed in accounts on this device are erased. This cannot be undone.", self.lead(p, "\n\n")), "Clear data")
                }
            }
            "reinstall" => {
                let pkg = t("pkg");
                if vi {
                    ask(format!("Cài lại {pkg}?"), format!("{}Ứng dụng bị gỡ cùng toàn bộ dữ liệu, rồi bản build mới nhất được cài lại. Không hoàn tác được.", self.lead(p, "\n\n")), "Gỡ và cài lại")
                } else {
                    ask(format!("Reinstall {pkg}?"), format!("{}The app is uninstalled with all its data, then the latest build is installed again. This cannot be undone.", self.lead(p, "\n\n")), "Uninstall and reinstall")
                }
            }
            "pref-write" => {
                let (pkg, file, key) = (t("pkg"), t("file"), t("key"));
                let change = format!("{}{file}\n{key}: {} → {}", self.lead(p, "\n"), clip(&t("before")), clip(&t("after")));
                if vi {
                    ask(format!("Đổi một giá trị SharedPreferences của {pkg}?"), format!("{change}\n\nỨng dụng sẽ bị dừng (force-stop) trước, rồi file được ghi lên thiết bị. Bản gốc đầu tiên của file được giữ trong Orrery để Khôi phục bản gốc."), "Ghi và dừng ứng dụng")
                } else {
                    ask(format!("Change a SharedPreferences value of {pkg}?"), format!("{change}\n\nThe app is force-stopped first, then the file is written on the device. The first original of this file is kept in Orrery for Restore original."), "Write and stop app")
                }
            }
            "pref-restore" => {
                let (pkg, file) = (t("pkg"), t("file"));
                if vi {
                    ask(format!("Khôi phục file SharedPreferences gốc của {pkg}?"), format!("{}{file} sẽ trở về bản đã giữ trước lần đổi đầu tiên từ Orrery. Ứng dụng sẽ bị dừng (force-stop) trước.", self.lead(p, "\n")), "Khôi phục và dừng ứng dụng")
                } else {
                    ask(format!("Restore the original SharedPreferences file of {pkg}?"), format!("{}{file} goes back to the copy kept before the first change from Orrery. The app is force-stopped first.", self.lead(p, "\n")), "Restore and stop app")
                }
            }
            "appdata-import" => {
                let (pkg, file) = (t("pkg"), t("file"));
                let at = self.lead(p, "\n");
                if vi {
                    ask(format!("Ghi đè dữ liệu app {pkg} từ file sao lưu?"), format!("{at}\n{file}\n\nDữ liệu app (shared_prefs, databases, files) trên thiết bị bị ghi đè bằng nội dung file. Ứng dụng sẽ bị dừng (force-stop) trước. File không có trong bản sao được giữ nguyên; lỗi giữa chừng có thể để dữ liệu dở. Không hoàn tác được."), "Ghi đè và dừng ứng dụng")
                } else {
                    ask(format!("Overwrite the data of {pkg} from the backup file?"), format!("{at}\n{file}\n\nThe app data (shared_prefs, databases, files) on the device is overwritten with the file content. The app is force-stopped first. Files not in the backup are left unchanged; a failure midway can leave the data incomplete. This cannot be undone."), "Overwrite and stop app")
                }
            }
            _ => None,
        }
    }
}
