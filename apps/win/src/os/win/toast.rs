use std::sync::mpsc::{Sender, channel};

use windows::Data::Xml::Dom::XmlDocument;
use windows::UI::Notifications::{ToastNotification, ToastNotificationManager};
use windows::core::HSTRING;

use crate::os::toast::{tag_of, toast_group, toast_tag, toast_xml};
use crate::vm::notify::{Notification, Notifier};

enum Job {
    Show { tag: String, group: String, xml: String },
    Remove { tag: String, group: String },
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
    match job {
        Job::Show { tag, group, xml } => {
            let doc = XmlDocument::new()?;
            doc.LoadXml(&HSTRING::from(xml.as_str()))?;
            let toast = ToastNotification::CreateToastNotification(&doc)?;
            toast.SetTag(&HSTRING::from(tag.as_str()))?;
            toast.SetGroup(&HSTRING::from(group.as_str()))?;
            ToastNotificationManager::CreateToastNotifierWithId(&HSTRING::from(aumid))?.Show(&toast)
        }
        Job::Remove { tag, group } => {
            ToastNotificationManager::History()?.RemoveGroupedTagWithId(&HSTRING::from(tag.as_str()), &HSTRING::from(group.as_str()), &HSTRING::from(aumid))
        }
    }
}

impl Notifier for ToastNotifier {
    fn post(&self, n: &Notification) {
        let job = Job::Show { tag: toast_tag(n), group: toast_group(n), xml: toast_xml(n) };
        if let Some(tx) = &self.tx {
            let _ = tx.send(job);
        }
    }

    fn withdraw(&self, id: &str, thread: &str) {
        if let Some(tx) = &self.tx {
            let _ = tx.send(Job::Remove { tag: tag_of(id), group: tag_of(thread) });
        }
    }
}
