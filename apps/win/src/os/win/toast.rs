use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Weak};
use std::time::Instant;

use windows::Data::Xml::Dom::XmlDocument;
use windows::Foundation::{IPropertyValue, TypedEventHandler};
use windows::UI::Notifications::{ToastActivatedEventArgs, ToastDismissalReason, ToastDismissedEventArgs, ToastFailedEventArgs, ToastNotification, ToastNotificationManager};
use windows::core::{HSTRING, IInspectable, Interface};

use crate::os::reply::{self, Kept, RELEASE_DELAY, Refusal, Reply};
use crate::os::toast::{REPLY_INPUT_ID, reply_ui, tag_of, toast_group, toast_tag, toast_xml_with};
use crate::vm::notify::{Notification, Notifier};

enum Job {
    Show { tag: String, group: String, xml: String, reply: bool },
    Remove { tag: String, group: String },
    Release(u64),
    Expire(u64),
}

type Back = Weak<Sender<Job>>;

pub struct ToastNotifier {
    tx: Option<Arc<Sender<Job>>>,
}

impl ToastNotifier {
    pub fn new(aumid: &str) -> ToastNotifier {
        let (tx, rx) = channel::<Job>();
        let tx = Arc::new(tx);
        let back = Arc::downgrade(&tx);
        let aumid = aumid.to_owned();
        let spawned = std::thread::Builder::new().name("toasts".into()).spawn(move || {
            let mut kept = Kept::default();
            while let Some(job) = next_job(&rx, &mut kept) {
                if let Err(e) = run(&aumid, &job, &back, &mut kept) {
                    eprintln!("orrery-win: toast show: {e}");
                }
            }
        });
        ToastNotifier { tx: spawned.ok().map(|_| tx) }
    }
}

fn next_job(rx: &Receiver<Job>, kept: &mut Kept<ToastNotification>) -> Option<Job> {
    loop {
        let now = Instant::now();
        kept.sweep(now);
        let Some(wait) = kept.next_wait(now) else { return rx.recv().ok() };
        match rx.recv_timeout(wait) {
            Ok(job) => return Some(job),
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return None,
        }
    }
}

fn remove(aumid: &str, tag: &str, group: &str) -> windows::core::Result<()> {
    ToastNotificationManager::History()?.RemoveGroupedTagWithId(&HSTRING::from(tag), &HSTRING::from(group), &HSTRING::from(aumid))
}

fn run(aumid: &str, job: &Job, back: &Back, kept: &mut Kept<ToastNotification>) -> windows::core::Result<()> {
    match job {
        Job::Show { tag, group, xml, reply } => {
            let doc = XmlDocument::new()?;
            doc.LoadXml(&HSTRING::from(xml.as_str()))?;
            let toast = ToastNotification::CreateToastNotification(&doc)?;
            toast.SetTag(&HSTRING::from(tag.as_str()))?;
            toast.SetGroup(&HSTRING::from(group.as_str()))?;
            let seq = kept.ticket();
            if *reply {
                listen(&toast, seq, back)?;
            }
            ToastNotificationManager::CreateToastNotifierWithId(&HSTRING::from(aumid))?.Show(&toast)?;
            if !*reply {
                kept.forget(tag, group);
                return Ok(());
            }
            match kept.hold(seq, tag, group, toast) {
                Some((old_tag, old_group)) => remove(aumid, &old_tag, &old_group),
                None => Ok(()),
            }
        }
        Job::Remove { tag, group } => {
            kept.forget(tag, group);
            remove(aumid, tag, group)
        }
        Job::Release(seq) => {
            kept.release(*seq);
            Ok(())
        }
        Job::Expire(seq) => {
            kept.expire(*seq, Instant::now() + RELEASE_DELAY);
            Ok(())
        }
    }
}

fn guarded(f: impl FnOnce()) {
    let _ = catch_unwind(AssertUnwindSafe(f));
}

fn tell(back: &Back, job: Job) {
    if let Some(tx) = back.upgrade() {
        let _ = tx.send(job);
    }
}

fn typed_text(activated: &ToastActivatedEventArgs) -> windows::core::Result<String> {
    let value = activated.UserInput()?.Lookup(&HSTRING::from(REPLY_INPUT_ID))?;
    Ok(value.cast::<IPropertyValue>()?.GetString()?.to_string())
}

fn typed_reply(args: &IInspectable) -> Option<Reply> {
    let activated = args.cast::<ToastActivatedEventArgs>().ok()?;
    let arguments = activated.Arguments().ok()?.to_string();
    reply::parse_reply_args(&arguments)?;
    match typed_text(&activated) {
        Ok(typed) => reply::accept(&arguments, typed).map(Ok),
        Err(e) => {
            crate::boot::log::line(&format!("toast reply: input unreadable {:#010x}", e.code().0));
            Some(Err(Refusal::Unreadable))
        }
    }
}

fn listen(toast: &ToastNotification, seq: u64, back: &Back) -> windows::core::Result<()> {
    let tx = back.clone();
    toast.Activated(&TypedEventHandler::<ToastNotification, IInspectable>::new(move |_, args| {
        guarded(|| {
            if let Some(typed) = args.as_ref().and_then(typed_reply) {
                reply::deliver(typed);
            }
            tell(&tx, Job::Release(seq));
        });
        Ok(())
    }))?;
    let tx = back.clone();
    toast.Dismissed(&TypedEventHandler::<ToastNotification, ToastDismissedEventArgs>::new(move |_, args| {
        guarded(|| {
            let reason = args.as_ref().and_then(|a| a.Reason().ok());
            if reason != Some(ToastDismissalReason::TimedOut) {
                tell(&tx, Job::Expire(seq));
            }
        });
        Ok(())
    }))?;
    let tx = back.clone();
    toast.Failed(&TypedEventHandler::<ToastNotification, ToastFailedEventArgs>::new(move |_, _| {
        guarded(|| tell(&tx, Job::Release(seq)));
        Ok(())
    }))?;
    Ok(())
}

impl Notifier for ToastNotifier {
    fn post(&self, n: &Notification) {
        let ui = reply_ui(n);
        let job = Job::Show { tag: toast_tag(n), group: toast_group(n), xml: toast_xml_with(n, ui.as_ref()), reply: ui.is_some() };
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
