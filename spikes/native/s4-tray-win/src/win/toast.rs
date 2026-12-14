use std::sync::{Arc, Mutex, OnceLock};
use std::sync::mpsc::{Sender, channel};

use windows::Data::Xml::Dom::XmlDocument;
use windows::Foundation::{IPropertyValue, TypedEventHandler};
use windows::UI::Notifications::{NotificationSetting, ToastActivatedEventArgs, ToastNotification, ToastNotificationManager};
use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx};
use windows::core::{HSTRING, IInspectable, Interface};

use crate::toast_xml::{GROUP, REPLY_INPUT_ID, Toast, xml};

pub type OnActivated = Arc<dyn Fn(String, Option<String>) + Send + Sync>;

struct Held(#[allow(dead_code)] ToastNotification);
unsafe impl Send for Held {}

static HELD: Mutex<Vec<Held>> = Mutex::new(Vec::new());
type Job = Box<dyn FnOnce() + Send>;

fn worker() -> &'static Mutex<Sender<Job>> {
    static W: OnceLock<Mutex<Sender<Job>>> = OnceLock::new();
    W.get_or_init(|| {
        let (tx, rx) = channel::<Job>();
        let _ = std::thread::Builder::new().name("toasts".into()).spawn(move || {
            unsafe {
                let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
            }
            for job in rx {
                job();
            }
        });
        Mutex::new(tx)
    })
}

pub fn run_on_worker(job: impl FnOnce() + Send + 'static) {
    let _ = worker().lock().unwrap_or_else(|e| e.into_inner()).send(Box::new(job));
}

pub fn show(aumid: &str, t: &Toast, on_activated: Option<OnActivated>) -> windows::core::Result<()> {
    let doc = XmlDocument::new()?;
    doc.LoadXml(&HSTRING::from(xml(t)))?;
    let toast = ToastNotification::CreateToastNotification(&doc)?;
    toast.SetTag(&HSTRING::from(t.tag.as_str()))?;
    toast.SetGroup(&HSTRING::from(GROUP))?;
    if let Some(cb) = on_activated {
        toast.Activated(&TypedEventHandler::<ToastNotification, IInspectable>::new(move |_, args| {
            if let Some(a) = args.as_ref().and_then(|a| a.cast::<ToastActivatedEventArgs>().ok()) {
                let arguments = a.Arguments().map(|s| s.to_string()).unwrap_or_default();
                let input = a
                    .UserInput()
                    .ok()
                    .and_then(|v| v.Lookup(&HSTRING::from(REPLY_INPUT_ID)).ok())
                    .and_then(|o| o.cast::<IPropertyValue>().ok())
                    .and_then(|p| p.GetString().ok())
                    .map(|s| s.to_string());
                cb(arguments, input);
            }
            Ok(())
        }))?;
    }
    let notifier = ToastNotificationManager::CreateToastNotifierWithId(&HSTRING::from(aumid))?;
    notifier.Show(&toast)?;
    HELD.lock().unwrap_or_else(|e| e.into_inner()).push(Held(toast));
    Ok(())
}

pub fn hide(aumid: &str, tag: &str) -> windows::core::Result<()> {
    ToastNotificationManager::History()?.RemoveGroupedTagWithId(&HSTRING::from(tag), &HSTRING::from(GROUP), &HSTRING::from(aumid))
}

pub fn health(aumid: &str) -> &'static str {
    match ToastNotificationManager::CreateToastNotifierWithId(&HSTRING::from(aumid)).and_then(|n| n.Setting()) {
        Ok(NotificationSetting::Enabled) => "ok",
        Ok(NotificationSetting::DisabledForApplication) => "appOff",
        Ok(NotificationSetting::DisabledForUser) => "globalOff",
        _ => "unknown",
    }
}

pub fn history_count(aumid: &str) -> Option<u32> {
    ToastNotificationManager::History().ok()?.GetHistoryWithId(&HSTRING::from(aumid)).ok()?.Size().ok()
}

pub fn clear(aumid: &str) -> windows::core::Result<()> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
    }
    ToastNotificationManager::History()?.ClearWithId(&HSTRING::from(aumid))
}
