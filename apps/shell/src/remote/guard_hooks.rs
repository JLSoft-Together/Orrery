use std::net::IpAddr;

use super::config::now_secs;
use super::ctx::Ctx;
use super::access_log::Entry;
use super::guard_ip::{norm, parse_ip};
use super::link::{Link, Out, Peer};

pub const PAIR_WHYS: [&str; 4] = ["pairing", "loopback", "pair_ip", "code"];

pub fn is_home_lan(ip: IpAddr) -> bool {
    match norm(ip) {
        IpAddr::V4(v4) => v4.is_private() || v4.is_link_local() || (v4.octets()[0] == 100 && (v4.octets()[1] & 0xC0) == 64),
        IpAddr::V6(v6) => (v6.segments()[0] & 0xFE00) == 0xFC00 || (v6.segments()[0] & 0xFFC0) == 0xFE80,
    }
}

pub fn link_ip(link: &Link) -> Option<IpAddr> {
    match link.peer {
        Peer::Lan(ip) => Some(ip),
        Peer::Relay(_) => link.origin.ip.as_deref().and_then(parse_ip),
    }
}

pub fn via(link: &Link) -> &'static str {
    match link.peer {
        Peer::Lan(_) => "lan",
        Peer::Relay(_) => "relay",
    }
}

fn clean_country(c: Option<&str>) -> Option<String> {
    c.filter(|s| s.len() == 2 && s.bytes().all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())).map(str::to_owned)
}

pub struct Seen {
    ip: Option<IpAddr>,
    row: Entry,
}

fn entry(link: &Link, result: &str, why: &str) -> Entry {
    let mut e = Entry::row(now_secs(), link_ip(link).map_or_else(|| "?".to_owned(), |ip| ip.to_string()), via(link), result, why);
    e.country = clean_country(link.origin.country.as_deref());
    e
}

impl Ctx {
    pub fn record(&self, link: &Link, result: &'static str, why: &'static str, device: Option<&str>) {
        let mut e = entry(link, result, why);
        e.device = device.map(super::text::shown_name);
        self.log_row(e);
    }

    pub fn log_row(&self, e: Entry) {
        if self.guard.log(e) {
            self.changed();
        }
    }

    pub fn record_lan(&self, ip: IpAddr, result: &'static str, why: &'static str) {
        self.log_row(Entry::row(now_secs(), ip.to_string(), "lan", result, why));
    }

    pub fn strike_lan(&self, ip: IpAddr, why: &'static str) {
        if is_home_lan(ip) {
            return;
        }
        if let Some(row) = self.guard.strike(ip, why, now_secs()) {
            self.record_lan(ip, "blocked", why);
            self.alert_blocked(&row.k, "lan");
            self.changed();
        }
    }

    pub async fn refuse(&self, link: &Link, code: u16, reason: &'static str, why: &'static str) {
        self.record(link, "fail", why, None);
        match link.peer {
            _ if PAIR_WHYS.contains(&why) => {}
            Peer::Lan(ip) => self.strike_lan(ip, why),
            Peer::Relay(_) => {
                let _ = link.out.send(Out::Strike(why)).await;
            }
        }
        link.out.close(code, reason).await;
    }

    pub fn session_opened(&self, link: &Link, device: &str) -> Seen {
        let ip = link_ip(link);
        if let Some(ip) = ip {
            self.guard.good_open(ip, now_secs());
        }
        let country = clean_country(link.origin.country.as_deref());
        let shown_ip = ip.map(|i| i.to_string());
        let relay = matches!(link.peer, Peer::Relay(_));
        self.note_place(device, shown_ip.as_deref(), country.as_deref(), relay);
        let name = crate::state::lock(&self.devices).find(device).map(|d| d.display_name().to_owned());
        let mut row = entry(link, "ok", "session");
        row.device = name.as_deref().map(super::text::shown_name);
        row.dev = Some(device.to_owned());
        self.log_row(row.clone());
        Seen { ip, row }
    }

    pub fn session_closed(&self, seen: Seen) {
        if let Some(ip) = seen.ip {
            self.guard.good_close(ip, now_secs());
        }
        let mut row = seen.row;
        row.at = now_secs();
        row.result = "closed".to_owned();
        row.why = "session_end".to_owned();
        self.log_row(row);
    }

    pub fn paired(&self, link: &Link, device: &str, name: &str) {
        let ip = link_ip(link);
        let country = clean_country(link.origin.country.as_deref());
        self.note_place(device, None, country.as_deref(), false);
        let mut row = entry(link, "ok", "paired");
        row.device = Some(super::text::shown_name(name));
        row.dev = Some(device.to_owned());
        self.log_row(row);
        let shown_ip = ip.map(|i| i.to_string());
        self.alert_paired(device, name, shown_ip.as_deref(), country.as_deref(), via(link));
    }
}
