use term_proto::osc::Mark;

pub const OSC_LINKS_MAX: usize = 50;

#[derive(Debug, Default, Clone)]
pub struct OscLog {
    uris: Vec<String>,
}

impl OscLog {
    pub fn push(&mut self, uri: &str) {
        if uri.is_empty() {
            return;
        }
        if let Some(at) = self.uris.iter().position(|u| u == uri) {
            self.uris.remove(at);
        }
        self.uris.push(uri.to_string());
        if self.uris.len() > OSC_LINKS_MAX {
            self.uris.remove(0);
        }
    }

    pub fn push_mark(&mut self, mark: &Mark) {
        if let Mark::Hyperlink { uri: Some(uri), .. } = mark {
            self.push(uri);
        }
    }

    pub fn clear(&mut self) {
        self.uris.clear();
    }

    pub fn as_slice(&self) -> &[String] {
        &self.uris
    }
}
