//! Serves the release ZIP's files over HTTP, straight from the ZIP, so what plays locally is what ships.
//!
//! `serve ZIP [PORT]`, on 127.0.0.1 (port 8000 by default). For development only: one request at a time.

use std::fs::File;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::Path;
use std::process::ExitCode;
use zip::ZipArchive;

type Archive = ZipArchive<File>;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (zip, port) = match args.as_slice() {
        [zip] => (zip, "8000"),
        [zip, port] => (zip, port.as_str()),
        _ => {
            eprintln!("usage: serve ZIP [PORT]");
            return ExitCode::FAILURE;
        }
    };
    match run(Path::new(zip), port) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("serve: {e}");
            ExitCode::FAILURE
        }
    }
}

fn run(zip: &Path, port: &str) -> io::Result<()> {
    let mut archive = ZipArchive::new(File::open(zip)?)?;
    let listener = TcpListener::bind(format!("127.0.0.1:{port}"))?;
    println!("serving {} on http://127.0.0.1:{port}/", zip.display());
    for stream in listener.incoming() {
        if let Err(e) = respond(&mut archive, stream?) {
            eprintln!("serve: {e}");
        }
    }
    Ok(())
}

fn respond(archive: &mut Archive, mut stream: TcpStream) -> io::Result<()> {
    let mut request_line = String::new();
    BufReader::new(&stream).read_line(&mut request_line)?;
    let path = match request_line
        .split_whitespace()
        .collect::<Vec<_>>()
        .as_slice()
    {
        ["GET", target, ..] => target.split(['?', '#']).next().unwrap_or("/"),
        _ => {
            return write!(
                stream,
                "HTTP/1.1 405 Method Not Allowed\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
            );
        }
    };
    let name = match path.trim_start_matches('/') {
        "" => "index.html",
        name => name,
    };
    let Ok(mut entry) = archive.by_name(name) else {
        println!("404 {path}");
        return write!(
            stream,
            "HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
        );
    };
    let mut body = Vec::new();
    entry.read_to_end(&mut body)?;
    println!("200 {path}");
    write!(
        stream,
        "HTTP/1.1 200 OK\r\nContent-Type: {}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",
        content_type(name),
        body.len()
    )?;
    stream.write_all(&body)
}

fn content_type(name: &str) -> &'static str {
    match Path::new(name).extension().and_then(|e| e.to_str()) {
        Some("html") => "text/html; charset=utf-8",
        Some("js") => "text/javascript",
        Some("wasm") => "application/wasm",
        Some("css") => "text/css",
        Some("png") => "image/png",
        Some("ogg") => "audio/ogg",
        Some("json") => "application/json",
        _ => "application/octet-stream",
    }
}
