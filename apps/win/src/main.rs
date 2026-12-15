fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let opts = orrery_win::boot::args::parse_env(args.clone());
    if opts.source == orrery_win::boot::args::SourceKind::Core {
        orrery_win::vm::core_env::apply_defaults();
    }
    let key = orrery_win::app::os_hub::instance_key();
    let _guard = match orrery_win::os::acquire_instance(&key, &args) {
        orrery_win::os::Instance::Primary(g) => g,
        orrery_win::os::Instance::Secondary => return,
    };
    orrery_win::os::set_app_id(orrery_win::app::os_hub::AUMID);
    orrery_win::os::register_protocol();
    orrery_win::window::main_win::run(opts);
}
