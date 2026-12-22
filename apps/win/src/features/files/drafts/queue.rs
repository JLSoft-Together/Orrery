use crate::vm::channels::{self, Reply};
use gpui::{App, AppContext, Global};
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet, VecDeque};
use std::rc::{Rc, Weak};
use std::sync::Arc;

pub(crate) const WRITE: &str = "ccm:draft-write";
pub(crate) const DELETE: &str = "ccm:draft-delete";

pub(crate) struct Job {
    pub channel: &'static str,
    pub owner: String,
    pub args: Value,
    pub then: Option<Box<Job>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    Secret,
    TooLarge,
}

#[derive(Default)]
struct Queue {
    jobs: VecDeque<Job>,
    busy: bool,
    gone: HashSet<String>,
    stored: HashSet<String>,
    refused: HashMap<String, Refusal>,
    live: Vec<(String, Weak<()>)>,
    last: u64,
}

impl Global for Queue {}

fn tick(cx: &mut App) -> u64 {
    let q = cx.default_global::<Queue>();
    q.last += 1;
    q.last
}

pub(crate) fn new_owner(cx: &mut App) -> String {
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos() as u64);
    let seq = tick(cx);
    format!("{:016x}", seq.rotate_left(48) ^ nanos.rotate_left(13) ^ (u64::from(std::process::id()) << 32))
}

pub(crate) fn hold(owner: &str, token: &Rc<()>, cx: &mut App) {
    let q = cx.default_global::<Queue>();
    let mine = Rc::downgrade(token);
    q.live.retain(|(_, t)| t.strong_count() > 0 && !t.ptr_eq(&mine));
    q.live.push((owner.to_owned(), mine));
}

pub(crate) fn live_owners(cx: &App) -> Vec<String> {
    cx.try_global::<Queue>().map_or_else(Vec::new, |q| q.live.iter().filter(|(_, t)| t.strong_count() > 0).map(|(o, _)| o.clone()).collect())
}

pub(crate) fn offerable(owner: &str, cx: &App) -> bool {
    cx.try_global::<Queue>().is_none_or(|q| !q.gone.contains(owner) && !q.live.iter().any(|(o, t)| o == owner && t.strong_count() > 0))
}

pub(crate) fn claim(owner: &str, cx: &mut App) {
    cx.default_global::<Queue>().gone.insert(owner.to_owned());
}

pub(crate) fn refusal(owner: &str, cx: &App) -> Option<Refusal> {
    cx.try_global::<Queue>().and_then(|q| q.refused.get(owner).copied())
}

pub(crate) fn write_job(mut args: Value, owner: &str, cx: &mut App) -> Job {
    args["seq"] = json!(tick(cx));
    args["live"] = json!(live_owners(cx));
    cx.default_global::<Queue>().gone.remove(owner);
    Job { channel: WRITE, owner: owner.to_owned(), args, then: None }
}

pub(crate) fn drop_job(path: &str, owner: &str, seq: u64) -> Job {
    Job { channel: DELETE, owner: owner.to_owned(), args: json!({"path": path, "owner": owner, "seq": seq}), then: None }
}

pub(crate) fn delete_job(path: &str, owner: &str, cx: &mut App) -> Job {
    let seq = tick(cx);
    claim(owner, cx);
    drop_job(path, owner, seq)
}

fn add(jobs: &mut VecDeque<Job>, mut job: Job) {
    if job.channel == WRITE {
        jobs.retain_mut(|j| {
            let older = j.channel == WRITE && j.owner == job.owner;
            if older && job.then.is_none() {
                job.then = j.then.take();
            }
            !older
        });
    }
    jobs.push_back(job);
}

pub(crate) fn push(job: Job, cx: &mut App) {
    add(&mut cx.default_global::<Queue>().jobs, job);
    pump(cx);
}

fn done(reply: &Reply) -> bool {
    reply.as_ref().is_ok_and(|v| v.get("ok") == Some(&Value::Bool(true)))
}

pub(crate) fn run(hub: &Arc<dyn channels::Channels>, job: &Job) -> Reply {
    let reply = hub.call(job.channel, std::slice::from_ref(&job.args));
    if done(&reply)
        && let Some(then) = &job.then
    {
        let _ = run(hub, then);
    }
    reply
}

fn settle(job: &Job, reply: &Reply, cx: &mut App) {
    if job.channel != WRITE {
        return;
    }
    let why = match reply.as_ref().ok().and_then(|v| v.get("error")).and_then(Value::as_str) {
        Some("secret") => Some(Refusal::Secret),
        Some("too-large") => Some(Refusal::TooLarge),
        _ => None,
    };
    let q = cx.default_global::<Queue>();
    let old = q.refused.get(&job.owner).copied();
    match why {
        Some(w) => q.refused.insert(job.owner.clone(), w),
        None => q.refused.remove(&job.owner),
    };
    if done(reply) {
        q.stored.insert(job.owner.clone());
    } else if let Some(then) = &job.then
        && then.owner != job.owner
    {
        q.gone.remove(&then.owner);
    }
    if old != why {
        cx.refresh_windows();
    }
}

fn pump(cx: &mut App) {
    let q = cx.default_global::<Queue>();
    if q.busy {
        return;
    }
    let Some(job) = q.jobs.pop_front() else { return };
    q.busy = true;
    let hub = channels::hub(cx);
    let task = cx.background_spawn(async move {
        let reply = run(&hub, &job);
        (job, reply)
    });
    cx.spawn(async move |cx| {
        let (job, reply) = task.await;
        cx.update(|cx| {
            settle(&job, &reply, cx);
            cx.default_global::<Queue>().busy = false;
            pump(cx);
        });
    })
    .detach();
}

pub(crate) fn drain(last: Vec<Job>, cx: &mut App) -> Vec<Job> {
    let q = cx.default_global::<Queue>();
    let mut jobs = std::mem::take(&mut q.jobs);
    for job in last {
        add(&mut jobs, job);
    }
    let mut jobs: Vec<Job> = jobs.into_iter().collect();
    jobs.sort_by_key(|j| match j.channel {
        WRITE if !q.stored.contains(&j.owner) => 0,
        WRITE => 1,
        _ => 2,
    });
    jobs
}
