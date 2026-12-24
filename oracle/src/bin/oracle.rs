use std::io::{self, BufRead, Write};

use oracle::protocol::process_line;

fn main() {
    let stdin = io::stdin();
    let mut reader = io::BufReader::new(stdin.lock());
    let stdout = io::stdout();
    let mut out = io::BufWriter::new(stdout.lock());
    let mut buf = Vec::new();

    loop {
        buf.clear();
        match reader.read_until(b'\n', &mut buf) {
            Ok(0) => break,
            Ok(_) => {}
            Err(_) => break,
        }
        if buf.last() == Some(&b'\n') {
            buf.pop();
            if buf.last() == Some(&b'\r') {
                buf.pop();
            }
        }
        let response = match std::str::from_utf8(&buf) {
            Ok(line) => process_line(line),
            Err(_) => "bad utf8".to_string(),
        };
        // A response never contains a newline, but guard anyway.
        let response = response.replace(['\n', '\r'], " ");
        if writeln!(out, "{response}").is_err() || out.flush().is_err() {
            break;
        }
    }
}
