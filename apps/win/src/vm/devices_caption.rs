use super::devices_merge::DeviceRow;

pub fn row_caption(r: &DeviceRow) -> String {
    let link = r.adb.as_ref().map(|a| format!("{} {}", a.transport, a.id)).unwrap_or_default();
    format!("{} {link}", r.model).trim().to_owned()
}

pub fn connection_status(online: bool) -> super::status::Status {
    if online { super::status::Status::Done } else { super::status::Status::Idle }
}
