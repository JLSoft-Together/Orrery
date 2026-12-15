fn main() {
    let opts = orrery_win::boot::args::parse(std::env::args().skip(1));
    orrery_win::window::main_win::run(opts);
}
