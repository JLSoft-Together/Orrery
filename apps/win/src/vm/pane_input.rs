use super::machines::SessionRef;
use parking_lot::Mutex;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnswerOutcome {
    Sent,
    Unavailable,
    Refused,
}

pub trait PaneInput: Send + Sync {
    fn answer(&self, target: &SessionRef, key: &str) -> AnswerOutcome;
}

pub struct UnavailablePaneInput;

impl PaneInput for UnavailablePaneInput {
    fn answer(&self, _: &SessionRef, _: &str) -> AnswerOutcome {
        AnswerOutcome::Unavailable
    }
}

#[derive(Default)]
pub struct DevPaneInput {
    sent: Mutex<Vec<String>>,
}

impl DevPaneInput {
    pub fn sent(&self) -> Vec<String> {
        self.sent.lock().clone()
    }
}

impl PaneInput for DevPaneInput {
    fn answer(&self, target: &SessionRef, key: &str) -> AnswerOutcome {
        let line = format!("{}/{}={key}", target.machine, target.id);
        eprintln!("orrery-win: pane-input (dev stub) {line}");
        self.sent.lock().push(line);
        AnswerOutcome::Sent
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dev_stub_records_and_unavailable_refuses() {
        let dev = DevPaneInput::default();
        assert_eq!(dev.answer(&SessionRef::new("local", "t1"), "2"), AnswerOutcome::Sent);
        assert_eq!(dev.sent(), ["local/t1=2"]);
        assert_eq!(UnavailablePaneInput.answer(&SessionRef::new("local", "t1"), "1"), AnswerOutcome::Unavailable);
    }
}
