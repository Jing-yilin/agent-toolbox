mod client;
mod commands;

use clap::{Parser, Subcommand};
use serde_json::Value;
use std::thread;
use std::time::Duration;

#[derive(Parser)]
#[command(name = "mineru", about = "MinerU document extraction CLI")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
    #[arg(
        long,
        global = true,
        help = "Output JSON instead of TOON (signed URLs are redacted)"
    )]
    json: bool,
}

#[derive(Subcommand)]
enum Commands {
    /// Extract a single document by URL (Precision API, requires MINERU_API_TOKEN)
    Extract {
        /// Document URL
        url: String,
        #[command(flatten)]
        args: ExtractArgs,
        /// Poll until done
        #[arg(long)]
        wait: bool,
        /// Download result zip to directory (implies --wait)
        #[arg(long)]
        download: Option<String>,
    },
    /// Upload local file(s) for extraction (Precision API)
    Upload {
        /// Local file path(s)
        files: Vec<String>,
        #[command(flatten)]
        args: ExtractArgs,
        #[arg(long)]
        wait: bool,
        #[arg(long)]
        download: Option<String>,
    },
    /// Batch extract documents by URL (Precision API, up to 50)
    Batch {
        /// Document URLs
        urls: Vec<String>,
        #[command(flatten)]
        args: ExtractArgs,
        #[arg(long)]
        wait: bool,
        #[arg(long)]
        download: Option<String>,
    },
    /// Agent lightweight extract (no token required)
    Agent {
        #[command(subcommand)]
        cmd: AgentCmd,
    },
    /// Check task/batch status
    Status {
        /// Task or batch ID
        id: String,
        /// ID is a batch_id
        #[arg(long)]
        batch: bool,
        /// ID is an agent task_id
        #[arg(long)]
        agent: bool,
    },
    /// Download extraction result
    Download {
        /// Task ID
        id: String,
        /// Download directory (v4) or output file (agent)
        #[arg(long, default_value = ".")]
        dir: String,
        /// ID is an agent task_id
        #[arg(long)]
        agent: bool,
        /// Output file path (agent mode)
        #[arg(long)]
        out: Option<String>,
    },
}

#[derive(clap::Args, Clone)]
pub struct ExtractArgs {
    /// Model version: pipeline, vlm, MinerU-HTML
    #[arg(long, default_value = "vlm")]
    model: String,
    /// Enable OCR
    #[arg(long)]
    ocr: bool,
    /// Disable table recognition
    #[arg(long)]
    no_table: bool,
    /// Disable formula recognition
    #[arg(long)]
    no_formula: bool,
    /// Document language (ch, en, japan, korean, etc.)
    #[arg(long)]
    language: Option<String>,
    /// Page range (e.g. "1-10" or "2,4-6")
    #[arg(long)]
    pages: Option<String>,
    /// Extra output formats (comma-separated: docx,html,latex)
    #[arg(long)]
    formats: Option<String>,
}

#[derive(Subcommand)]
enum AgentCmd {
    /// Extract by URL (no token)
    Url {
        url: String,
        #[command(flatten)]
        args: AgentArgs,
        #[arg(long)]
        wait: bool,
        #[arg(long)]
        download: Option<String>,
    },
    /// Extract by file upload (no token)
    File {
        path: String,
        #[command(flatten)]
        args: AgentArgs,
        #[arg(long)]
        wait: bool,
        #[arg(long)]
        download: Option<String>,
    },
}

#[derive(clap::Args, Clone)]
pub struct AgentArgs {
    /// Document language
    #[arg(long)]
    language: Option<String>,
    /// Page range (e.g. "1-10")
    #[arg(long)]
    pages: Option<String>,
    /// Enable table recognition
    #[arg(long)]
    table: bool,
    /// Enable OCR
    #[arg(long)]
    ocr: bool,
    /// Enable formula recognition
    #[arg(long)]
    formula: bool,
}

fn redact_signed_urls(value: &mut Value) {
    match value {
        Value::Object(map) => {
            for (key, child) in map {
                if matches!(
                    key.as_str(),
                    "file_url" | "file_urls" | "full_zip_url" | "markdown_url"
                ) {
                    *child = Value::String("[redacted]".into());
                } else {
                    redact_signed_urls(child);
                }
            }
        }
        Value::Array(items) => items.iter_mut().for_each(redact_signed_urls),
        _ => {}
    }
}

fn output(value: &Value, json: bool) {
    let mut value = value.clone();
    redact_signed_urls(&mut value);
    if json {
        println!("{}", serde_json::to_string_pretty(&value).unwrap());
    } else {
        match toon_format::encode_default(&value) {
            Ok(toon) => println!("{toon}"),
            Err(_) => println!("{}", serde_json::to_string_pretty(&value).unwrap()),
        }
    }
}

fn poll_task(c: &client::MinerUClient, task_id: &str) -> anyhow::Result<Value> {
    let start = std::time::Instant::now();
    loop {
        let result = c.get_task(task_id)?;
        let state = result["data"]["state"].as_str().unwrap_or("unknown");
        let elapsed = start.elapsed().as_secs();

        match state {
            "done" => {
                eprintln!("[{elapsed}s] Done");
                return Ok(result);
            }
            "failed" => {
                let msg = result["data"]["err_msg"]
                    .as_str()
                    .unwrap_or("unknown error");
                anyhow::bail!("[{elapsed}s] Failed: {msg}");
            }
            _ => {
                let label = match state {
                    "pending" => "Queued",
                    "running" => "Extracting",
                    "converting" => "Converting",
                    _ => state,
                };
                if let Some(progress) = result["data"]["extract_progress"].as_object() {
                    let extracted = progress
                        .get("extracted_pages")
                        .and_then(|v| v.as_u64())
                        .unwrap_or(0);
                    let total = progress
                        .get("total_pages")
                        .and_then(|v| v.as_u64())
                        .unwrap_or(0);
                    eprintln!("[{elapsed}s] {label} ({extracted}/{total} pages)");
                } else {
                    eprintln!("[{elapsed}s] {label}...");
                }
            }
        }
        thread::sleep(Duration::from_secs(3));
    }
}

fn poll_batch(c: &client::MinerUClient, batch_id: &str) -> anyhow::Result<Value> {
    let start = std::time::Instant::now();
    loop {
        let result = c.get_batch(batch_id)?;
        let elapsed = start.elapsed().as_secs();

        if let Some(results) = result["data"]["extract_result"].as_array() {
            let total = results.len();
            let done = results.iter().filter(|r| r["state"] == "done").count();
            let failed = results.iter().filter(|r| r["state"] == "failed").count();
            let running = total - done - failed;

            if running == 0 {
                eprintln!("[{elapsed}s] Batch complete: {done} done, {failed} failed");
                return Ok(result);
            }
            eprintln!("[{elapsed}s] Batch: {done}/{total} done, {running} in progress...");
        } else {
            eprintln!("[{elapsed}s] Waiting...");
        }
        thread::sleep(Duration::from_secs(3));
    }
}

fn poll_agent(c: &client::MinerUClient, task_id: &str) -> anyhow::Result<Value> {
    let start = std::time::Instant::now();
    loop {
        let result = c.agent_status(task_id)?;
        let state = result["data"]["state"].as_str().unwrap_or("unknown");
        let elapsed = start.elapsed().as_secs();

        match state {
            "done" => {
                eprintln!("[{elapsed}s] Done");
                return Ok(result);
            }
            "failed" => {
                let msg = result["data"]["err_msg"]
                    .as_str()
                    .unwrap_or("unknown error");
                anyhow::bail!("[{elapsed}s] Failed: {msg}");
            }
            _ => {
                let label = match state {
                    "waiting-file" => "Waiting for upload",
                    "uploading" => "Downloading file",
                    "pending" => "Queued",
                    "running" => "Extracting",
                    _ => state,
                };
                eprintln!("[{elapsed}s] {label}...");
            }
        }
        thread::sleep(Duration::from_secs(3));
    }
}

fn main() {
    let cli = Cli::parse();
    let c = match client::MinerUClient::new() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("Error: {e}");
            std::process::exit(1);
        }
    };

    let result = match cli.command {
        Commands::Extract {
            url,
            args,
            wait,
            download,
        } => commands::extract::run(&c, url, args, wait, download),
        Commands::Upload {
            files,
            args,
            wait,
            download,
        } => commands::batch::run_upload(&c, files, args, wait, download),
        Commands::Batch {
            urls,
            args,
            wait,
            download,
        } => commands::batch::run_urls(&c, urls, args, wait, download),
        Commands::Agent { cmd } => match cmd {
            AgentCmd::Url {
                url,
                args,
                wait,
                download,
            } => commands::agent::run_url(&c, url, args, wait, download),
            AgentCmd::File {
                path,
                args,
                wait,
                download,
            } => commands::agent::run_file(&c, path, args, wait, download),
        },
        Commands::Status { id, batch, agent } => {
            if agent {
                commands::status::run_agent(&c, &id)
            } else if batch {
                commands::status::run_batch(&c, &id)
            } else {
                commands::status::run_task(&c, &id)
            }
        }
        Commands::Download {
            id,
            dir,
            agent,
            out,
        } => {
            if agent {
                let out_path = out.unwrap_or_else(|| format!("{}/result.md", dir));
                commands::download::run_agent_download(&c, &id, &out_path)
            } else {
                commands::download::run_v4(&c, &id, &dir)
            }
        }
    };

    match result {
        Ok(val) => output(&val, cli.json),
        Err(e) => {
            eprintln!("Error: {e}");
            std::process::exit(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn redacts_signed_urls_recursively() {
        let mut value = json!({
            "data": {
                "full_zip_url": "https://signed.example/result.zip",
                "items": [{"markdown_url": "https://signed.example/result.md"}],
                "file_urls": ["https://signed.example/upload"],
                "public_url": "https://example.com"
            }
        });
        redact_signed_urls(&mut value);
        assert_eq!(value["data"]["full_zip_url"], "[redacted]");
        assert_eq!(value["data"]["items"][0]["markdown_url"], "[redacted]");
        assert_eq!(value["data"]["file_urls"], "[redacted]");
        assert_eq!(value["data"]["public_url"], "https://example.com");
    }
}
