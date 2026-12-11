use std::fs::File;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{Ipv4Addr, TcpListener, TcpStream};
use std::path::Path;
use std::time::Duration;

use super::Result;

pub fn run(root: &Path, port: u16) -> Result {
    let root = root.canonicalize()?;
    if !root.join("strata_bg.wasm").is_file() || !root.join("index.html").is_file() {
        return Err("Compila la versión web antes de servirla con cargo strata web.".into());
    }
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, port))?;
    println!("Abre http://{}/", listener.local_addr()?);
    for connection in listener.incoming() {
        match connection {
            Ok(mut stream) => {
                if let Err(error) = respond(&root, &mut stream) {
                    eprintln!("{error}");
                }
            }
            Err(error) => eprintln!("{error}"),
        }
    }
    Ok(())
}

fn respond(root: &Path, stream: &mut TcpStream) -> io::Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(3)))?;
    stream.set_write_timeout(Some(Duration::from_secs(10)))?;
    let mut reader = BufReader::new(&mut *stream).take(8_192);
    let mut request = String::new();
    reader.read_line(&mut request)?;
    let mut fields = request.split_ascii_whitespace();
    let method = fields.next().unwrap_or_default();
    let route = fields
        .next()
        .unwrap_or_default()
        .split('?')
        .next()
        .unwrap_or_default();
    drop(reader);
    if !matches!(method, "GET" | "HEAD") {
        return write!(stream, "HTTP/1.1 405 Method Not Allowed\r\nConnection: close\r\nContent-Length: 0\r\nAllow: GET, HEAD\r\n\r\n");
    }
    let Some((path, mime)) = file_for(route) else {
        return not_found(stream);
    };
    let mut data = match File::open(root.join(path)) {
        Ok(data) => data,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return not_found(stream),
        Err(error) => return Err(error),
    };
    write!(stream, "HTTP/1.1 200 OK\r\nContent-Type: {mime}\r\nContent-Length: {}\r\nConnection: close\r\nCache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\n\r\n", data.metadata()?.len())?;
    if method == "GET" {
        io::copy(&mut data, stream)?;
    }
    Ok(())
}

/// The files of the web build: the page, its scripts and the game's module, all in one folder. Any
/// other route, a hidden file or a path into a folder is not served.
fn file_for(route: &str) -> Option<(&str, &'static str)> {
    let name = match route {
        "/" => "index.html",
        _ => route.strip_prefix('/')?,
    };
    let plain = name
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'));
    if !plain || name.starts_with('.') {
        return None;
    }
    let mime = match name.rsplit_once('.')?.1 {
        "html" => "text/html; charset=utf-8",
        "js" => "text/javascript; charset=utf-8",
        "wasm" => "application/wasm",
        _ => return None,
    };
    Some((name, mime))
}

fn not_found(stream: &mut TcpStream) -> io::Result<()> {
    stream.write_all(b"HTTP/1.1 404 Not Found\r\nConnection: close\r\nContent-Length: 0\r\n\r\n")
}

#[cfg(test)]
mod tests {
    use super::file_for;

    #[test]
    fn only_the_page_its_scripts_and_the_module_are_served() {
        assert_eq!(
            file_for("/"),
            Some(("index.html", "text/html; charset=utf-8"))
        );
        assert_eq!(
            file_for("/strata.js"),
            Some(("strata.js", "text/javascript; charset=utf-8"))
        );
        assert_eq!(
            file_for("/strata_bg.wasm"),
            Some(("strata_bg.wasm", "application/wasm"))
        );
        for route in [
            "/../Cargo.toml",
            "/Licenses/x.js",
            "/.env.js",
            "/a.txt",
            "x.js",
            "/%2e.js",
        ] {
            assert_eq!(file_for(route), None, "{route}");
        }
    }
}
