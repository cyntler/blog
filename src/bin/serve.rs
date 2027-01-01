//! Local-only preview. Rebuilds on navigation when an input has changed.

use std::collections::BTreeMap;
use std::path::{Component, Path, PathBuf};
use std::process::Command;
use std::sync::{Mutex, PoisonError};
use std::time::SystemTime;
use std::{env, fs, io, thread};

use anyhow::{Context, Result, anyhow, ensure};
use percent_encoding::percent_decode_str;
use tiny_http::{Header, Method, Request, Response, Server};

const WORKERS: usize = 4;

type Inputs = BTreeMap<PathBuf, SystemTime>;
type Reply = Response<io::Cursor<Vec<u8>>>;

fn main() -> Result<()> {
    let port: u16 = match env::var("PORT") {
        Ok(port) if !port.is_empty() => port.parse().context("Nieprawidłowy PORT")?,
        _ => 4173,
    };
    let server = Server::http(("127.0.0.1", port))
        .map_err(|error| anyhow!("Nie można otworzyć portu {port}: {error}"))?;

    // The lock also keeps requests from reading dist while a build replaces it.
    let built = Mutex::new(Inputs::new());
    if let Err(error) = rebuild(&mut built.lock().unwrap_or_else(PoisonError::into_inner)) {
        eprintln!("{error:#}");
    }
    println!("http://127.0.0.1:{port}/");

    thread::scope(|scope| {
        for _ in 0..WORKERS {
            scope.spawn(|| {
                for request in server.incoming_requests() {
                    handle(request, &built);
                }
            });
        }
    });
    Ok(())
}

fn handle(request: Request, built: &Mutex<Inputs>) {
    let reply = if matches!(request.method(), Method::Get | Method::Head) {
        let mut built = built.lock().unwrap_or_else(PoisonError::into_inner);
        respond(request.url(), &mut built).unwrap_or_else(|error| {
            eprintln!("{error:#}");
            text(500, "Błąd budowania. Sprawdź terminal i odśwież stronę.")
        })
    } else {
        text(405, "Method Not Allowed")
    };
    // The browser may close the connection early. That is not an error here.
    let _ = request.respond(reply.with_header(header("Cache-Control", "no-store")));
}

fn respond(url: &str, built: &mut Inputs) -> Result<Reply> {
    let path = url.split(['?', '#']).next().unwrap_or_default();
    let Some(mut file) = local_path(path) else {
        return not_found(path);
    };
    if file.extension().is_none_or(|ext| ext == "html") {
        rebuild(built)?;
    }
    if file.is_dir() {
        if !path.ends_with('/') {
            // One leading slash only, so the target always stays on this host.
            let target = format!("/{}/", path.trim_start_matches('/'));
            return Ok(text(301, "").with_header(header("Location", &target)));
        }
        file.push("index.html");
    }
    if !file.is_file() {
        return not_found(path);
    }
    let mut kind = mime_guess::from_path(&file)
        .first_or_octet_stream()
        .to_string();
    if kind.starts_with("text/") {
        kind.push_str("; charset=utf-8");
    }
    Ok(Response::from_data(fs::read(file)?).with_header(header("Content-Type", &kind)))
}

/// Maps a URL path to a file in dist. Anything that could leave dist is refused.
fn local_path(path: &str) -> Option<PathBuf> {
    let decoded = percent_decode_str(path).decode_utf8().ok()?;
    let relative = Path::new(decoded.trim_start_matches('/'));
    relative
        .components()
        .all(|part| matches!(part, Component::Normal(_)))
        .then(|| Path::new("dist").join(relative))
}

fn not_found(path: &str) -> Result<Reply> {
    let page = if path.starts_with("/en/") {
        "dist/en/404.html"
    } else {
        "dist/404.html"
    };
    Ok(Response::from_data(fs::read(page)?)
        .with_status_code(404)
        .with_header(header("Content-Type", "text/html; charset=utf-8")))
}

fn text(status: u16, message: &str) -> Reply {
    Response::from_data(message)
        .with_status_code(status)
        .with_header(header("Content-Type", "text/plain; charset=utf-8"))
}

fn header(name: &str, value: &str) -> Header {
    Header::from_bytes(name, value).expect("valid header")
}

/// Templates are compiled into the generator, so Cargo has to run it.
fn rebuild(built: &mut Inputs) -> Result<()> {
    let current = inputs()?;
    if *built == current {
        return Ok(());
    }
    let status = Command::new("cargo")
        .args(["run", "--quiet", "--locked", "--bin", "cyntler-blog"])
        .status()
        .context("Nie można uruchomić cargo")?;
    ensure!(status.success(), "Budowanie nie powiodło się");
    *built = current;
    Ok(())
}

fn inputs() -> Result<Inputs> {
    let mut files = Inputs::new();
    for path in [
        "blog.toml",
        "Cargo.toml",
        "Cargo.lock",
        "content",
        "static",
        "templates",
        "src",
    ] {
        collect(Path::new(path), &mut files)?;
    }
    Ok(files)
}

fn collect(path: &Path, files: &mut Inputs) -> Result<()> {
    let meta = fs::metadata(path).with_context(|| path.display().to_string())?;
    if meta.is_dir() {
        for item in fs::read_dir(path)? {
            collect(&item?.path(), files)?;
        }
    } else {
        files.insert(path.to_path_buf(), meta.modified()?);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_stay_inside_dist() {
        assert_eq!(local_path("/"), Some("dist".into()));
        assert_eq!(local_path("/en/a%20b.pdf"), Some("dist/en/a b.pdf".into()));
        for path in [
            "/../blog.toml",
            "/%2e%2e/blog.toml",
            "/en/..%2f..%2fx",
            "/%ff",
        ] {
            assert_eq!(local_path(path), None, "{path}");
        }
    }
}
