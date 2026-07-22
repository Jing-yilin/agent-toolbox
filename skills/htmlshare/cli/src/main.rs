use anyhow::{anyhow, bail, Context, Result};
use base64::{engine::general_purpose::STANDARD, Engine};
use clap::{Parser, Subcommand};
use rand::Rng;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

const API: &str = "https://api.cloudflare.com/client/v4";

#[derive(Parser)]
#[command(
    name = "htmlshare",
    about = "Deploy any HTML to Cloudflare KV and get a share URL"
)]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Upload & share an HTML file or a folder (entry must be index.html)
    Up {
        /// Path to a .html file or a directory
        path: String,
        /// Expire after a duration, e.g. 7d, 24h, 30m, 3600s (default: never)
        #[arg(long)]
        expire: Option<String>,
        /// Allow search engines to index it (default: noindex)
        #[arg(long)]
        public: bool,
        /// Override the auto-generated slug
        #[arg(long)]
        slug: Option<String>,
        /// Open the URL in the browser after upload
        #[arg(long)]
        open: bool,
        /// Do not copy the URL to the clipboard
        #[arg(long = "no-copy")]
        no_copy: bool,
    },
    /// List all shared items
    List,
    /// Delete a shared item by slug
    Rm { slug: String },
    /// Show details for one slug
    Info { slug: String },
}

struct Cfg {
    token: String,
    account: String,
    ns: String,
    base: String,
}

type UploadFiles = Vec<(String, Vec<u8>)>;

fn cfg() -> Result<Cfg> {
    let token = std::env::var("HTMLSHARE_TOKEN").map_err(|_| anyhow!("set HTMLSHARE_TOKEN"))?;
    let account =
        std::env::var("HTMLSHARE_ACCOUNT_ID").map_err(|_| anyhow!("set HTMLSHARE_ACCOUNT_ID"))?;
    let ns = std::env::var("HTMLSHARE_KV_NS").map_err(|_| anyhow!("set HTMLSHARE_KV_NS"))?;
    let base =
        std::env::var("HTMLSHARE_BASE_URL").map_err(|_| anyhow!("set HTMLSHARE_BASE_URL"))?;
    Ok(Cfg {
        token,
        account,
        ns,
        base: base.trim_end_matches('/').to_string(),
    })
}

fn client() -> reqwest::blocking::Client {
    reqwest::blocking::Client::new()
}

fn main() {
    // Allow bare-path upload: `htmlshare ./x.html` == `htmlshare up ./x.html`
    let mut args: Vec<String> = std::env::args().collect();
    let known = [
        "up",
        "list",
        "rm",
        "info",
        "help",
        "-h",
        "--help",
        "-V",
        "--version",
    ];
    if args.len() > 1 && !known.contains(&args[1].as_str()) {
        args.insert(1, "up".into());
    }
    let cli = Cli::parse_from(args);
    let r = match cli.cmd {
        Cmd::Up {
            path,
            expire,
            public,
            slug,
            open,
            no_copy,
        } => cmd_up(
            &path,
            expire.as_deref(),
            public,
            slug.as_deref(),
            open,
            no_copy,
        ),
        Cmd::List => cmd_list(),
        Cmd::Rm { slug } => cmd_rm(&slug),
        Cmd::Info { slug } => cmd_info(&slug),
    };
    if let Err(e) = r {
        eprintln!("error: {e:#}");
        std::process::exit(1);
    }
}

// ---------- up ----------

fn cmd_up(
    path: &str,
    expire: Option<&str>,
    public: bool,
    slug: Option<&str>,
    open: bool,
    no_copy: bool,
) -> Result<()> {
    let p = Path::new(path);
    if !p.exists() {
        bail!("no such path: {path}");
    }
    if p.is_file() && !is_html(p) {
        bail!("single-file uploads must be HTML; use a directory for sites with assets");
    }
    let ttl = expire.map(parse_expire).transpose()?;
    let date = chrono::Local::now().format("%Y%m%d").to_string();

    let (title, files) = if p.is_dir() {
        collect_dir(p)?
    } else {
        let bytes = std::fs::read(p).with_context(|| format!("read {path}"))?;
        let title = html_title(&bytes).unwrap_or_else(|| stem(p));
        (title, vec![("index.html".to_string(), bytes)])
    };
    if p.is_dir() && !files.iter().any(|(k, _)| k == "index.html") {
        bail!("folder must contain an index.html at its root");
    }

    let slug = match slug {
        Some(s) => slugify(s),
        None => format!("{date}-{}-{}", slugify(&title), rand4()),
    };
    if !list_keys(&format!("{slug}/"))?.is_empty() {
        bail!("slug already exists: {slug}");
    }
    let created = chrono::Local::now().format("%Y-%m-%d %H:%M").to_string();

    let items: Vec<Value> = files
        .iter()
        .map(|(rel, bytes)| {
            let key = format!("{slug}/{rel}");
            let mut meta = json!({
                "ct": guess_ct(rel),
                "public": public,
                "created": created,
            });
            if rel == "index.html" {
                meta["title"] = json!(title);
            }
            let mut obj = json!({
                "key": key,
                "value": STANDARD.encode(bytes),
                "base64": true,
                "metadata": meta,
            });
            if let Some(t) = ttl {
                obj["expiration_ttl"] = json!(t);
            }
            obj
        })
        .collect();

    bulk_write(&items)?;

    let url = format!("{}/{slug}", cfg()?.base);
    println!("{url}");
    if !no_copy {
        let _ = clipboard(&url);
    }
    if open {
        let _ = std::process::Command::new("open").arg(&url).status();
    }
    eprintln!(
        "✓ shared {} file(s) · slug {} · {}{}",
        files.len(),
        slug,
        if public { "public" } else { "noindex" },
        ttl.map(|_| format!(" · expires in {}", expire.unwrap_or("")))
            .unwrap_or_default()
    );
    Ok(())
}

fn collect_dir(dir: &Path) -> Result<(String, UploadFiles)> {
    let mut files = Vec::new();
    let mut title = None;
    for entry in walkdir::WalkDir::new(dir) {
        let entry = entry.with_context(|| format!("walk {}", dir.display()))?;
        if !entry.file_type().is_file() {
            continue;
        }
        let rel = entry
            .path()
            .strip_prefix(dir)?
            .to_string_lossy()
            .replace('\\', "/");
        if rel.starts_with('.') || rel.contains("/.") {
            continue; // skip dotfiles
        }
        let bytes = std::fs::read(entry.path())?;
        if rel == "index.html" {
            title = html_title(&bytes);
        }
        files.push((rel, bytes));
    }
    let title = title.unwrap_or_else(|| file_name(dir));
    Ok((title, files))
}

// ---------- list ----------

fn cmd_list() -> Result<()> {
    let keys = list_keys("")?;
    if keys.is_empty() {
        println!("(no shares yet)");
        return Ok(());
    }
    // group by slug (segment before first '/')
    use std::collections::BTreeMap;
    let mut slugs: BTreeMap<String, (Value, u64, Option<i64>)> = BTreeMap::new();
    for k in &keys {
        let name = k["name"].as_str().unwrap_or("");
        let slug = name.split('/').next().unwrap_or(name).to_string();
        let is_index = name.ends_with("/index.html");
        let exp = k["expiration"].as_i64();
        let e = slugs.entry(slug).or_insert((Value::Null, 0, None));
        e.1 += 1;
        if exp.is_some() {
            e.2 = exp;
        }
        if is_index {
            e.0 = k["metadata"].clone();
        }
    }
    let base = cfg()?.base;
    println!(
        "{:<32} {:<8} {:<7} {:<18} TITLE",
        "SLUG", "FILES", "VIS", "EXPIRES"
    );
    for (slug, (meta, n, exp)) in slugs {
        let public = meta
            .get("public")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        let title = meta.get("title").and_then(|v| v.as_str()).unwrap_or("");
        let exp_s = match exp {
            Some(ts) => chrono::DateTime::from_timestamp(ts, 0)
                .map(|d| d.format("%Y-%m-%d").to_string())
                .unwrap_or_else(|| "?".into()),
            None => "never".into(),
        };
        println!(
            "{:<32} {:<8} {:<7} {:<18} {}",
            slug,
            n,
            if public { "public" } else { "noindex" },
            exp_s,
            title
        );
        let _ = &base;
    }
    Ok(())
}

fn cmd_info(slug: &str) -> Result<()> {
    let keys = list_keys(&format!("{slug}/"))?;
    if keys.is_empty() {
        bail!("no such slug: {slug}");
    }
    println!("url:   {}/{slug}", cfg()?.base);
    println!("files: {}", keys.len());
    for k in &keys {
        let name = k["name"].as_str().unwrap_or("");
        let exp = k["expiration"]
            .as_i64()
            .and_then(|ts| chrono::DateTime::from_timestamp(ts, 0))
            .map(|d| d.format(" (expires %Y-%m-%d %H:%M)").to_string())
            .unwrap_or_default();
        println!("  {name}{exp}");
    }
    Ok(())
}

// ---------- rm ----------

fn cmd_rm(slug: &str) -> Result<()> {
    let names: Vec<String> = list_keys(&format!("{slug}/"))?
        .iter()
        .filter_map(|k| k["name"].as_str().map(String::from))
        .collect();
    if names.is_empty() {
        bail!("no such slug: {slug}");
    }
    bulk_delete(&names)?;
    eprintln!("✓ deleted {slug} ({} keys)", names.len());
    Ok(())
}

// ---------- KV API ----------

fn bulk_write(items: &[Value]) -> Result<()> {
    let c = cfg()?;
    let url = format!(
        "{API}/accounts/{}/storage/kv/namespaces/{}/bulk",
        c.account, c.ns
    );
    let resp = client()
        .put(&url)
        .bearer_auth(&c.token)
        .json(&items)
        .send()
        .context("KV bulk write request failed")?;
    check(resp)?;
    Ok(())
}

fn bulk_delete(names: &[String]) -> Result<()> {
    let c = cfg()?;
    let url = format!(
        "{API}/accounts/{}/storage/kv/namespaces/{}/bulk",
        c.account, c.ns
    );
    let resp = client()
        .delete(&url)
        .bearer_auth(&c.token)
        .json(&names)
        .send()
        .context("KV bulk delete request failed")?;
    check(resp)?;
    Ok(())
}

fn list_keys(prefix: &str) -> Result<Vec<Value>> {
    let c = cfg()?;
    let mut out = Vec::new();
    let mut cursor = String::new();
    loop {
        let mut url = format!(
            "{API}/accounts/{}/storage/kv/namespaces/{}/keys?limit=1000&prefix={}",
            c.account,
            c.ns,
            urlencode(prefix)
        );
        if !cursor.is_empty() {
            url.push_str(&format!("&cursor={}", urlencode(&cursor)));
        }
        let resp = client()
            .get(&url)
            .bearer_auth(&c.token)
            .send()
            .context("KV list request failed")?;
        let v: Value = parse(resp)?;
        if let Some(arr) = v["result"].as_array() {
            out.extend(arr.iter().cloned());
        }
        cursor = v["result_info"]["cursor"]
            .as_str()
            .unwrap_or("")
            .to_string();
        if cursor.is_empty() {
            break;
        }
    }
    Ok(out)
}

fn check(resp: reqwest::blocking::Response) -> Result<()> {
    parse(resp).map(|_| ())
}

fn parse(resp: reqwest::blocking::Response) -> Result<Value> {
    let status = resp.status();
    let v: Value = resp.json().context("invalid JSON from Cloudflare")?;
    if !status.is_success() || !v["success"].as_bool().unwrap_or(false) {
        let errs = v["errors"].to_string();
        bail!("Cloudflare API error ({status}): {errs}");
    }
    Ok(v)
}

// ---------- helpers ----------

fn parse_expire(s: &str) -> Result<u64> {
    let s = s.trim();
    let (num, mult) = if let Some(n) = s.strip_suffix('d') {
        (n, 86400)
    } else if let Some(n) = s.strip_suffix('h') {
        (n, 3600)
    } else if let Some(n) = s.strip_suffix('m') {
        (n, 60)
    } else if let Some(n) = s.strip_suffix('s') {
        (n, 1)
    } else {
        (s, 1)
    };
    let n: u64 = num.parse().with_context(|| format!("bad duration: {s}"))?;
    let secs = n * mult;
    if secs < 60 {
        bail!("expire must be >= 60s (KV minimum)");
    }
    Ok(secs)
}

fn slugify(s: &str) -> String {
    let mut out = String::new();
    let mut prev_dash = false;
    for ch in s.to_lowercase().chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch);
            prev_dash = false;
        } else if !prev_dash {
            out.push('-');
            prev_dash = true;
        }
    }
    let out = out.trim_matches('-').to_string();
    let out: String = out.chars().take(40).collect();
    let out = out.trim_matches('-').to_string();
    if out.is_empty() {
        "page".into()
    } else {
        out
    }
}

fn rand4() -> String {
    let mut rng = rand::thread_rng();
    (0..4)
        .map(|_| {
            let c = b"abcdefghijklmnopqrstuvwxyz0123456789"[rng.gen_range(0..36)];
            c as char
        })
        .collect()
}

fn is_html(p: &Path) -> bool {
    matches!(
        p.extension()
            .and_then(|e| e.to_str())
            .map(|e| e.to_lowercase())
            .as_deref(),
        Some("html") | Some("htm")
    )
}

fn stem(p: &Path) -> String {
    p.file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("page")
        .to_string()
}
fn file_name(p: &Path) -> String {
    p.file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("file")
        .to_string()
}

fn html_title(bytes: &[u8]) -> Option<String> {
    let s = String::from_utf8_lossy(bytes);
    let lower = s.to_ascii_lowercase();
    let start = lower.find("<title>")? + 7;
    let end = lower[start..].find("</title>")? + start;
    let t = s[start..end].trim().to_string();
    if t.is_empty() {
        None
    } else {
        Some(t)
    }
}

fn guess_ct(key: &str) -> &'static str {
    let ext = Path::new(key)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();
    match ext.as_str() {
        "html" | "htm" => "text/html; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "js" => "text/javascript; charset=utf-8",
        "json" => "application/json",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "ico" => "image/x-icon",
        "pdf" => "application/pdf",
        "woff2" => "font/woff2",
        "woff" => "font/woff",
        "txt" => "text/plain; charset=utf-8",
        _ => "application/octet-stream",
    }
}

fn urlencode(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char)
            }
            _ => out.push_str(&format!("%{:02X}", b)),
        }
    }
    out
}

fn clipboard(s: &str) -> Result<()> {
    use std::io::Write;
    let mut child = std::process::Command::new("pbcopy")
        .stdin(std::process::Stdio::piped())
        .spawn()?;
    child
        .stdin
        .as_mut()
        .ok_or_else(|| anyhow!("pbcopy stdin"))?
        .write_all(s.as_bytes())?;
    child.wait()?;
    Ok(())
}

// silence unused import warning for PathBuf in some build configs
#[allow(dead_code)]
fn _unused(_: PathBuf) {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn helpers_cover_public_inputs() {
        assert_eq!(parse_expire("7d").unwrap(), 604_800);
        assert!(parse_expire("59s").is_err());
        assert_eq!(slugify("Hello, World!"), "hello-world");
        assert_eq!(
            html_title(b"<TITLE> Report </TITLE>").as_deref(),
            Some("Report")
        );
        assert_eq!(
            html_title("<title>İstanbul</title>".as_bytes()).as_deref(),
            Some("İstanbul")
        );
    }
}
