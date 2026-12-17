pub mod args;
pub mod crash;
pub mod fatal;
pub mod first_backup;
pub mod first_run;
pub mod log;
pub mod single;
pub mod tauri_compat;

use crate::vm::core_env;
use args::{SourceKind, StartOpts};

#[cfg(feature = "host")]
fn preflight(opts: &StartOpts) {
    if opts.source != SourceKind::Core {
        return;
    }
    match crate::vm::core_source::host_config() {
        Ok(cfg) if !fatal::port_frees(cfg.port, fatal::port_wait(single::just_closed())) => fatal::fail_port(cfg.port),
        Ok(_) => {}
        Err(e) => fatal::fail_start(&e),
    }
}

#[cfg(not(feature = "host"))]
fn preflight(_opts: &StartOpts) {}

pub fn run() {
    core_env::claim(core_env::identity_for(core_env::is_release(), cfg!(feature = "e2e")));
    let args: Vec<String> = std::env::args().skip(1).collect();
    let opts = args::parse_env(args.clone());
    crate::os::deeplink::set_startup(&args);
    if single::start(&args) == single::Boot::Exit {
        return;
    }
    let dir = single::data_dir();
    first_run::backup_or_stop(&dir);
    log::start(single::version(), single::channel_id(), std::process::id());
    crash::install(&dir, single::version());
    preflight(&opts);
    crate::os::set_app_id(crate::app::os_hub::aumid());
    if core_env::may_register(core_env::current(), core_env::is_release(), &|k| std::env::var(k).ok()) {
        crate::os::register_protocol();
        crate::os::heal_autostart();
    }
    crate::window::main_win::run(opts);
}
