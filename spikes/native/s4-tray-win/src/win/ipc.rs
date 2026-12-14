use std::io::{BufRead, BufReader, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream};
use std::time::Duration;

pub const PORT: u16 = 47481;

fn addr() -> SocketAddr {
    SocketAddr::from((Ipv4Addr::LOCALHOST, PORT))
}

pub fn claim() -> Option<TcpListener> {
    TcpListener::bind(addr()).ok()
}

pub fn forward(line: &str) -> bool {
    let Ok(mut s) = TcpStream::connect_timeout(&addr(), Duration::from_millis(300)) else { return false };
    s.write_all(line.as_bytes()).and_then(|_| s.write_all(b"\n")).is_ok()
}

pub fn serve(listener: TcpListener, tx: async_channel::Sender<String>) {
    let _ = std::thread::Builder::new().name("link-ipc".into()).spawn(move || {
        for stream in listener.incoming().flatten() {
            let mut line = String::new();
            if BufReader::new(stream).read_line(&mut line).is_ok() {
                let _ = tx.send_blocking(line.trim().to_owned());
            }
        }
    });
}
