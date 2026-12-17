use std::path::Path;
use std::sync::mpsc::{channel, Sender};
use std::sync::{Mutex, OnceLock};

use host_core::toast::{app_id, notice_xml};
use host_core::Notice;
use serde_json::json;
use tauri::{AppHandle, Manager};

use crate::state::{lock, Shell};

fn app_id_for(app: &AppHandle) -> String {
    static ID: OnceLock<String> = OnceLock::new();
    ID.get_or_init(|| {
        let exe = std::env::current_exe().ok();
        app_id(&app.config().identifier, exe.as_deref().and_then(Path::parent))
    })
    .clone()
}

type Job = Box<dyn FnOnce() + Send>;

fn run(job: Job) {
    static WORKER: OnceLock<Mutex<Sender<Job>>> = OnceLock::new();
    let tx = WORKER.get_or_init(|| {
        let (tx, rx) = channel::<Job>();
        let _ = std::thread::Builder::new().name("toasts".into()).spawn(move || {
            for job in rx {
                job();
            }
        });
        Mutex::new(tx)
    });
    let _ = lock(tx).send(job);
}

pub fn show(app: &AppHandle, notice: &Notice) {
    let Some(tag) = notice.tag.clone() else { return };
    let (id, xml) = (app_id_for(app), notice_xml(notice));
    run(Box::new(move || {
        if let Err(e) = native::show(&id, &tag, &xml) {
            eprintln!("[shell] toast show: {e}");
        }
    }));
}

pub fn hide(app: &AppHandle, tag: &str) {
    let (id, tag) = (app_id_for(app), tag.to_owned());
    run(Box::new(move || {
        let _ = native::hide(&id, &tag);
    }));
}

pub fn refresh_health(app: &AppHandle) {
    let (id, handle) = (app_id_for(app), app.clone());
    run(Box::new(move || {
        let health = native::health(&id);
        handle.state::<Shell>().core.post_to_serve(&json!({ "type": "toast.health", "health": health }));
    }));
}

mod native {
    use windows::core::HSTRING;
    use windows::Data::Xml::Dom::XmlDocument;
    use windows::UI::Notifications::{NotificationSetting, ToastNotification, ToastNotificationManager};

    use host_core::toast::GROUP;

    pub fn show(app_id: &str, tag: &str, xml: &str) -> windows::core::Result<()> {
        let doc = XmlDocument::new()?;
        doc.LoadXml(&HSTRING::from(xml))?;
        let toast = ToastNotification::CreateToastNotification(&doc)?;
        toast.SetTag(&HSTRING::from(tag))?;
        toast.SetGroup(&HSTRING::from(GROUP))?;
        ToastNotificationManager::CreateToastNotifierWithId(&HSTRING::from(app_id))?.Show(&toast)
    }

    pub fn hide(app_id: &str, tag: &str) -> windows::core::Result<()> {
        ToastNotificationManager::History()?.RemoveGroupedTagWithId(&HSTRING::from(tag), &HSTRING::from(GROUP), &HSTRING::from(app_id))
    }

    pub fn health(app_id: &str) -> &'static str {
        match ToastNotificationManager::CreateToastNotifierWithId(&HSTRING::from(app_id)).and_then(|n| n.Setting()) {
            Ok(NotificationSetting::Enabled) => "ok",
            Ok(NotificationSetting::DisabledForApplication) => "appOff",
            Ok(NotificationSetting::DisabledForUser) => "globalOff",
            _ => "unknown",
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    #[ignore]
    fn a_real_toast_shows_and_hides() {
        use host_core::toast::{notice_of, parse_full, tag_of, Answer, POWERSHELL_APP_ID};
        let mut t = parse_full(&serde_json::json!({ "type": "toast.show", "tag": "abc", "title": "T", "body": "B", "url": "agent-monitor://focus?k=a&t=b", "open": "Open", "dismiss": "Dismiss", "persistent": false })).unwrap();
        t.tag = tag_of("wp104m-probe");
        t.title = "Orrery WP-104m".into();
        t.body = "Toast probe from cargo test".into();
        t.answers = vec![Answer { label: "1. Yes".into(), url: "agent-monitor://menu?k=0".into() }];
        super::native::show(POWERSHELL_APP_ID, &t.tag, &host_core::toast::notice_xml(&notice_of(&t))).unwrap();
        assert_eq!(super::native::health(POWERSHELL_APP_ID), "ok");
        std::thread::sleep(std::time::Duration::from_secs(3));
        super::native::hide(POWERSHELL_APP_ID, &t.tag).unwrap();
    }
}
