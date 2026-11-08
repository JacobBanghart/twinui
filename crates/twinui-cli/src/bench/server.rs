//! The hook server: Maestro's scripts post `/<step>?target=<n>&iteration=<n>` here between a
//! journey's parts, and the CLI does that step on the device before answering, so the flow waits
//! for it. Plain HTTP/1.1 on 127.0.0.1, one request at a time.

use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};

/// A request: the step, the target and the iteration.
#[derive(Debug, PartialEq)]
pub struct Hook {
    pub step: String,
    pub target: usize,
    pub iteration: u32,
}

pub fn parse(request_line: &str) -> Option<Hook> {
    let path = request_line.split(' ').nth(1)?;
    let (step, query) = path.trim_start_matches('/').split_once('?')?;
    let mut hook = Hook { step: step.to_string(), target: usize::MAX, iteration: u32::MAX };
    for pair in query.split('&') {
        match pair.split_once('=')? {
            ("target", v) => hook.target = v.parse().ok()?,
            ("iteration", v) => hook.iteration = v.parse().ok()?,
            _ => {}
        }
    }
    (hook.target != usize::MAX && hook.iteration != u32::MAX).then_some(hook)
}

/// Answers hooks with `handle` until a request for `/done` (which the CLI sends itself when Maestro
/// exits).
pub fn serve(listener: &TcpListener, mut handle: impl FnMut(&Hook) -> Result<(), String>) -> Result<(), String> {
    for stream in listener.incoming() {
        let mut stream = stream.map_err(|e| format!("hook server: {e}"))?;
        let mut reader = BufReader::new(stream.try_clone().map_err(|e| e.to_string())?);
        let mut request_line = String::new();
        reader.read_line(&mut request_line).map_err(|e| format!("hook server: {e}"))?;
        // The headers, up to the blank line; the body is empty.
        let mut line = String::new();
        while reader.read_line(&mut line).map_err(|e| e.to_string())? > 2 {
            line.clear();
        }
        if request_line.starts_with("GET /done") {
            respond(&mut stream, 200, "");
            return Ok(());
        }
        let result = parse(&request_line).ok_or_else(|| format!("not a hook: {}", request_line.trim())).and_then(|hook| handle(&hook));
        match result {
            Ok(()) => respond(&mut stream, 200, "ok"),
            Err(message) => {
                eprintln!("twinui: {message}");
                respond(&mut stream, 500, &message);
            }
        }
    }
    Ok(())
}

fn respond(stream: &mut TcpStream, status: u16, body: &str) {
    let reason = if status == 200 { "OK" } else { "Internal Server Error" };
    let _ = write!(stream, "HTTP/1.1 {status} {reason}\r\nContent-Type: text/plain; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
}

/// Ends [`serve`] on the listener at `port`.
pub fn stop(port: u16) {
    if let Ok(mut s) = TcpStream::connect(("127.0.0.1", port)) {
        let _ = s.write_all(b"GET /done HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n");
        let _ = std::io::Read::read_to_end(&mut s, &mut Vec::new());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;

    #[test]
    fn hooks_parse() {
        assert_eq!(parse("POST /begin?target=1&iteration=12 HTTP/1.1\r\n"), Some(Hook { step: "begin".into(), target: 1, iteration: 12 }));
        assert_eq!(parse("POST /begin?target=1 HTTP/1.1\r\n"), None);
        assert_eq!(parse("POST /begin HTTP/1.1\r\n"), None);
    }

    /// A hook is answered after it's done, with its error as a 500; /done ends the server.
    #[test]
    fn the_server_answers_each_hook_after_doing_it() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let client = std::thread::spawn(move || {
            let post = |path: &str| {
                let mut s = TcpStream::connect(("127.0.0.1", port)).unwrap();
                write!(s, "POST {path} HTTP/1.1\r\nHost: x\r\nContent-Length: 0\r\n\r\n").unwrap();
                let mut answer = String::new();
                s.read_to_string(&mut answer).unwrap();
                answer
            };
            let answers = (post("/begin?target=0&iteration=3"), post("/end?target=0&iteration=3"));
            stop(port);
            answers
        });
        let mut seen = Vec::new();
        serve(&listener, |hook| {
            seen.push(hook.step.clone());
            if hook.step == "end" { Err("frames never went idle".into()) } else { Ok(()) }
        })
        .unwrap();
        let (begin, end) = client.join().unwrap();
        assert!(begin.starts_with("HTTP/1.1 200 OK\r\n") && begin.ends_with("\r\n\r\nok"), "{begin}");
        assert!(end.starts_with("HTTP/1.1 500 ") && end.ends_with("frames never went idle"), "{end}");
        assert_eq!(seen, ["begin", "end"]);
    }
}
