use crate::client::MinerUClient;
use crate::{poll_agent, poll_task};
use anyhow::{Context, Result};
use serde_json::{json, Value};
use std::fs;
use std::io::Write;
use std::path::Path;

pub fn run_v4(c: &MinerUClient, task_id: &str, dir: &str) -> Result<Value> {
    let result = poll_task(c, task_id)?;
    if let Some(zip_url) = result["data"]["full_zip_url"].as_str() {
        download_zip(c, zip_url, dir)?;
        Ok(json!({"status": "downloaded", "dir": dir}))
    } else {
        Ok(result)
    }
}

pub fn run_agent_download(c: &MinerUClient, task_id: &str, out: &str) -> Result<Value> {
    let result = poll_agent(c, task_id)?;
    if let Some(md_url) = result["data"]["markdown_url"].as_str() {
        download_markdown(c, md_url, out)?;
        Ok(json!({"status": "downloaded", "file": out}))
    } else {
        Ok(result)
    }
}

pub fn download_zip(c: &MinerUClient, url: &str, dir: &str) -> Result<()> {
    download_zip_named(c, url, dir, "result.zip")
}

pub fn download_zip_named(c: &MinerUClient, url: &str, dir: &str, name: &str) -> Result<()> {
    let dir_path = Path::new(dir);
    fs::create_dir_all(dir_path)?;
    let zip_path = dir_path.join(name);
    refuse_existing(&zip_path)?;
    let bytes = c.download_bytes(url)?;
    write_new(&zip_path, &bytes)?;
    eprintln!("Downloaded to {}", zip_path.display());
    Ok(())
}

pub fn download_markdown(c: &MinerUClient, url: &str, out: &str) -> Result<()> {
    let out_path = Path::new(out);
    if let Some(parent) = out_path.parent() {
        fs::create_dir_all(parent)?;
    }
    refuse_existing(out_path)?;
    let bytes = c.download_bytes(url)?;
    write_new(out_path, &bytes)?;
    eprintln!("Downloaded to {}", out_path.display());
    Ok(())
}

fn refuse_existing(path: &Path) -> Result<()> {
    if path.exists() {
        anyhow::bail!("refusing to overwrite {}", path.display());
    }
    Ok(())
}

fn write_new(path: &Path, bytes: &[u8]) -> Result<()> {
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .with_context(|| format!("refusing to overwrite {}", path.display()))?;
    file.write_all(bytes)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refuses_existing_download() {
        let path =
            std::env::temp_dir().join(format!("mineru-download-test-{}", std::process::id()));
        fs::write(&path, b"existing").unwrap();
        assert!(refuse_existing(&path).is_err());
        fs::remove_file(path).unwrap();
    }
}
