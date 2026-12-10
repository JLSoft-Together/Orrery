use std::cell::RefCell;

use s5core::msg::Msg;

use crate::win32::now_ms;

#[derive(Debug, Clone)]
pub enum Ev {
    Page(Msg),
    Accel(String),
    FocusOut(i32),
    Crash(i32),
    Loaded(String),
}

#[derive(Debug, Clone)]
pub struct Rec {
    pub slot: u32,
    pub at: f64,
    pub ev: Ev,
}

thread_local! {
    static LOG: RefCell<Vec<Rec>> = const { RefCell::new(Vec::new()) };
}

pub fn push(slot: u32, ev: Ev) {
    let at = now_ms();
    LOG.with(|l| l.borrow_mut().push(Rec { slot, at, ev }));
}

pub fn mark() -> usize {
    LOG.with(|l| l.borrow().len())
}

pub fn since(cursor: usize) -> Vec<Rec> {
    LOG.with(|l| l.borrow().iter().skip(cursor).cloned().collect())
}

pub fn find_page(cursor: usize, slot: u32, kind: &str) -> Option<(usize, Rec)> {
    LOG.with(|l| {
        l.borrow().iter().enumerate().skip(cursor).find_map(|(i, r)| match &r.ev {
            Ev::Page(m) if r.slot == slot && m.kind == kind => Some((i, r.clone())),
            _ => None,
        })
    })
}

pub fn find_where(cursor: usize, f: impl Fn(&Rec) -> bool) -> Option<(usize, Rec)> {
    LOG.with(|l| l.borrow().iter().enumerate().skip(cursor).find(|(_, r)| f(r)).map(|(i, r)| (i, r.clone())))
}

pub fn count_page(cursor: usize, slot: u32, kind: &str) -> usize {
    LOG.with(|l| {
        l.borrow()
            .iter()
            .skip(cursor)
            .filter(|r| r.slot == slot && matches!(&r.ev, Ev::Page(m) if m.kind == kind))
            .count()
    })
}

pub fn pages(cursor: usize, slot: u32, kind: &str) -> Vec<Rec> {
    LOG.with(|l| {
        l.borrow()
            .iter()
            .skip(cursor)
            .filter(|r| r.slot == slot && matches!(&r.ev, Ev::Page(m) if m.kind == kind))
            .cloned()
            .collect()
    })
}

pub fn clear() {
    LOG.with(|l| l.borrow_mut().clear());
}
