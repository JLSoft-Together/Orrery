use std::collections::BTreeMap;

const TABLE: &str = include_str!("channels.tsv");

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChannelState {
    Typed,
    Legacy,
}

#[derive(Debug, Clone)]
pub struct Registry {
    entries: BTreeMap<String, ChannelState>,
}

impl Registry {
    pub fn standard() -> Self {
        let entries = TABLE
            .lines()
            .filter_map(|line| {
                let (channel, state) = line.split_once('\t')?;
                let state = match state.trim() {
                    "typed" => ChannelState::Typed,
                    "legacy" => ChannelState::Legacy,
                    _ => return None,
                };
                Some((channel.to_string(), state))
            })
            .collect();
        Registry { entries }
    }

    pub fn state(&self, channel: &str) -> Option<ChannelState> {
        self.entries.get(channel).copied()
    }

    pub fn contains(&self, channel: &str) -> bool {
        self.entries.contains_key(channel)
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn channels(&self) -> impl Iterator<Item = (&str, ChannelState)> {
        self.entries.iter().map(|(c, s)| (c.as_str(), *s))
    }

    pub fn count(&self, state: ChannelState) -> usize {
        self.entries.values().filter(|s| **s == state).count()
    }
}

#[cfg(test)]
mod tests;
