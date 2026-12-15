fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let opts = orrery_win::boot::args::parse_env(args.clone());
    if orrery_win::boot::single::start(&args) == orrery_win::boot::single::Boot::Exit {
        return;
    }
    orrery_win::os::set_app_id(orrery_win::app::os_hub::AUMID);
    orrery_win::os::register_protocol();
    orrery_win::window::main_win::run(opts);
}
