use super::remote_model::Phone;

impl Phone {
    pub fn has_push(&self) -> bool {
        self.push != "none" && !self.push.is_empty()
    }

    pub fn confirm_name(&self) -> String {
        let chars = self.id.chars().count();
        let tail: String = self.id.chars().skip(chars.saturating_sub(4)).collect();
        match &self.model {
            Some(model) => format!("{} ({model}, {tail})", self.name),
            None => format!("{} ({tail})", self.name),
        }
    }

    pub fn content_note(&self) -> &'static str {
        match (self.push_content_phone, self.push_content_ready) {
            (false, _) => "remote.push.includePhoneOff",
            (true, false) => "remote.push.includeOld",
            (true, true) => "remote.push.includeHint",
        }
    }

    pub fn content_shown(&self) -> bool {
        self.push_content_phone && !self.push_content_blocked
    }

    pub fn content_switchable(&self) -> bool {
        self.push_content_phone && self.push_content_ready
    }
}
