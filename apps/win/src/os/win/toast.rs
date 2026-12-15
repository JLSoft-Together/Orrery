use std::sync::mpsc::{Sender, channel};

use windows::Data::Xml::Dom::XmlDocument;
use windows::UI::Notifications::{ToastNotification, ToastNotificationManager};
use windows::core::HSTRING;

use crate::os::toast::{toast_group, toast_tag, toast_xml};
use crate::vm::notify::{Notification, Notifier};

struct Job {
    tag: String,
    group: String,
    xml: String,
}

pub struct ToastNotifier {
    tx: Option<Sender<Job>>,
}

impl ToastNotifier {
    pub fn new(aumid: &str) -> ToastNotifier {
        let (tx, rx) = channel::<Job>();
        let aumid = aumid.to_owned();
        let spawned = std::thread::Builder::new().name("toasts".into()).spawn(move || {
            for job in rx {
                if let Err(e) = show(&aumid, &job) {
                    eprintln!("orrery-win: toast show: {e}");
                }
            }
        });
        ToastNotifier { tx: spawned.ok().map(|_| tx) }
    }
}

fn show(aumid: &str, job: &Job) -> windows::core::Result<()> {
    let doc = XmlDocument::new()?;
    doc.LoadXml(&HSTRING::from(job.xml.as_str()))?;
    let toast = ToastNotification::CreateToastNotification(&doc)?;
    toast.SetTag(&HSTRING::from(job.tag.as_str()))?;
    toast.SetGroup(&HSTRING::from(job.group.as_str()))?;
    ToastNotificationManager::CreateToastNotifierWithId(&HSTRING::from(aumid))?.Show(&toast)
}

impl Notifier for ToastNotifier {
    fn post(&self, n: &Notification) {
        let job = Job { tag: toast_tag(n), group: toast_group(n), xml: toast_xml(n) };
        if let Some(tx) = &self.tx {
            let _ = tx.send(job);
        }
    }
}
