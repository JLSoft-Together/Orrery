use super::*;

impl Remote {
    pub fn enable(&self, on: bool) -> Value {
        if on {
            self.start();
        } else {
            self.stop(Control::Off);
            match lock(&self.ctx).clone() {
                Some(c) => {
                    let mut cfg = lock(&c.config);
                    cfg.enabled = false;
                    cfg.save(&self.dir);
                }
                None => {
                    let mut cfg = Config::load(&self.dir);
                    cfg.enabled = false;
                    cfg.save(&self.dir);
                }
            }
        }
        let status = self.status();
        self.host.changed(status.clone());
        status
    }

    pub(super) fn start(&self) {
        let mut running = lock(&self.running);
        if running.is_some() {
            return;
        }
        let ctx = match self.ctx() {
            Ok(c) => c,
            Err(e) => return self.set_error(Some(e)),
        };
        let Ok(rt) = tokio::runtime::Builder::new_multi_thread().worker_threads(2).thread_name("remote").enable_all().build() else {
            return self.set_error(Some("runtime"));
        };
        let cfg = lock(&ctx.config).clone();
        let port = self.opts.port.or_else(port_override).unwrap_or(cfg.port);
        let addrs = self.opts.addrs.clone().unwrap_or_else(lan::lan_addrs);
        let listeners = lan::bind(&addrs, port);
        let bound: Vec<SocketAddr> = listeners.iter().filter_map(|l| l.local_addr().ok()).collect();
        self.set_error(None);
        ctx.set_lan(bound);
        let (stop, stop_rx) = watch::channel(false);
        let plan = rebind::Plan { port, dynamic: self.opts.addrs.is_none(), mdns: self.opts.mdns };
        rt.spawn(rebind::supervise(ctx.clone(), listeners, plan, stop_rx.clone()));
        if !cfg.relay.url.is_empty() {
            rt.spawn(relay::run(ctx.clone(), stop_rx.clone()));
        }
        rt.spawn(push::run(ctx.clone(), stop_rx.clone()));
        rt.spawn(push_watch::run(ctx.clone(), stop_rx.clone()));
        rt.spawn(sweep(ctx.clone(), stop_rx));
        if cfg.keep_awake {
            self.host.awake(true);
        }
        ctx.running.store(true, Ordering::SeqCst);
        {
            let mut c = lock(&ctx.config);
            c.enabled = true;
            c.save(&self.dir);
        }
        *running = Some(Running { rt, stop });
    }

    pub(super) fn stop(&self, why: Control) {
        let Some(run) = lock(&self.running).take() else { return };
        let ctx = lock(&self.ctx).clone();
        if let Some(c) = &ctx {
            c.kick_all(why);
            let deadline = std::time::Instant::now() + DRAIN;
            while c.live_count() > 0 && std::time::Instant::now() < deadline {
                std::thread::sleep(Duration::from_millis(20));
            }
            c.pairing.cancel();
        }
        let _ = run.stop.send(true);
        run.rt.shutdown_timeout(Duration::from_millis(500));
        if let Some(c) = &ctx {
            c.running.store(false, Ordering::SeqCst);
            c.set_lan(Vec::new());
            c.set_relay_state("off");
            c.apk_relay.clear();
            if lock(&c.config).keep_awake {
                self.host.awake(false);
            }
        }
    }

    pub fn shutdown(&self) {
        self.flush_revokes();
        self.stop(Control::Restarting);
    }

    pub(super) fn running_ctx(&self) -> Result<Arc<Ctx>, String> {
        if lock(&self.running).is_none() {
            return Err("off".into());
        }
        self.ctx().map_err(str::to_owned)
    }

    pub fn publish(&self, summary: &Value) -> bool {
        if !summary.is_object() || serde_json::to_vec(summary).map_or(true, |b| b.len() > MAX_SUMMARY) {
            return false;
        }
        match lock(&self.ctx).clone() {
            Some(c) => {
                c.publish(summary.clone());
                true
            }
            None => false,
        }
    }

    pub fn viewer_event(&self, owner: &str, event: VEvent) {
        if let Some(c) = lock(&self.ctx).clone() {
            c.viewer.push(owner, event);
        }
    }

    pub fn ask_device(&self, owner: &str, needs: &Value) -> bool {
        let ctx = lock(&self.ctx).clone();
        ctx.is_some_and(|c| c.viewer.ask(owner, needs, confirm::CONFIRM_TTL))
    }

    pub fn run_event(&self, payload: &Value) {
        if let Some(c) = lock(&self.ctx).clone().filter(|c| c.running.load(std::sync::atomic::Ordering::SeqCst)) {
            c.viewer.push_run(payload);
        }
    }

    pub fn keep_awake(&self, on: bool) -> Value {
        if let Some(c) = lock(&self.ctx).clone() {
            let changed = {
                let mut cfg = lock(&c.config);
                let changed = cfg.keep_awake != on;
                cfg.keep_awake = on;
                cfg.save(&self.dir);
                changed
            };
            if changed && lock(&self.running).is_some() {
                self.host.awake(on);
            }
        } else {
            let mut cfg = Config::load(&self.dir);
            cfg.keep_awake = on;
            cfg.save(&self.dir);
        }
        let status = self.status();
        self.host.changed(status.clone());
        status
    }

    pub fn call(&self, channel: &str, args: &[Value]) -> Result<Value, String> {
        self.call_with(channel, args, &|_| {})
    }

    pub fn call_with(&self, channel: &str, args: &[Value], progress: &dyn Fn(&str)) -> Result<Value, String> {
        let arg = args.first().unwrap_or(&Value::Null);
        match channel {
            "ccm:remote-status" => Ok(self.status()),
            "ccm:remote-enable" => Ok(self.enable(arg.as_bool().unwrap_or(false))),
            "ccm:remote-pair-start" => Ok(self.pair_start_with(arg).unwrap_or(Value::Null)),
            "ccm:remote-pair-cancel" => Ok(self.pair_cancel()),
            "ccm:remote-revoke" => Ok(self.revoke_call(arg)),
            "ccm:remote-revoke-undo" => Ok(self.revoke_undo(arg)),
            "ccm:remote-check" => Ok(self.remote_check(arg)),
            "ccm:remote-device-rename" => Ok(self.rename_device(arg).unwrap_or(json!(false))),
            "ccm:remote-device-role" => Ok(self.set_device_role(arg).unwrap_or(json!(false))),
            "ccm:remote-revoke-all" => Ok(self.revoke_all().unwrap_or(json!(false))),
            "ccm:remote-publish" => Ok(json!(self.publish(arg))),
            "ccm:remote-keep-awake" => Ok(self.keep_awake(arg.as_bool().unwrap_or(true))),
            "ccm:remote-relay-status" => Ok(self.relay_status()),
            "ccm:remote-relay-token" => Ok(self.relay_token(arg)),
            "ccm:remote-relay-deploy" => Ok(self.relay_deploy(arg, progress)),
            "ccm:remote-relay-remove" => Ok(self.relay_remove(arg)),
            "ccm:remote-relay-quick" => Ok(self.relay_quick(arg, progress)),
            "ccm:remote-relay-cancel" => Ok(self.relay_cancel()),
            "ccm:remote-relay-clipboard" => Ok(self.relay_clipboard()),
            "ccm:remote-push-status" => Ok(self.push_status()),
            "ccm:remote-push-setup" => Ok(self.push_setup(arg)),
            "ccm:remote-push-test" => Ok(self.push_test(arg)),
            "ccm:remote-push-remove" => Ok(self.push_remove()),
            "ccm:remote-push-device" => Ok(self.push_device(arg)),
            "ccm:remote-guard" => Ok(self.guard_call(arg)),
            "ccm:remote-guest" => Ok(self.guest_call(arg)),
            "ccm:remote-install" => Ok(self.install_call(arg)),
            "ccm:remote-send-pane" => Ok(self.send_pane(arg)),
            "ccm:remote-offer-apk" => Ok(self.offer_apk(arg)),
            "ccm:remote-clip-send" => Ok(self.clip_send()),
            "ccm:remote-push-clash" => Ok(self.push_clash(arg)),
            _ => Err("unknown channel".into()),
        }
    }
}
