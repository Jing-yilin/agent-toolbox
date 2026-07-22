use crate::client::MinerUClient;
use crate::poll_agent;
use crate::AgentArgs;
use anyhow::Result;
use serde_json::{json, Value};
use std::path::Path;

pub fn run_url(
    c: &MinerUClient,
    url: String,
    args: AgentArgs,
    wait: bool,
    download: Option<String>,
) -> Result<Value> {
    let mut body = json!({"url": url});
    apply_agent_args(&mut body, &args);

    let result = c.agent_parse_url(&body)?;
    let task_id = result["data"]["task_id"]
        .as_str()
        .ok_or_else(|| anyhow::anyhow!("No task_id in response"))?
        .to_string();

    if wait || download.is_some() {
        let final_result = poll_agent(c, &task_id)?;
        if let Some(out) = download {
            if let Some(md_url) = final_result["data"]["markdown_url"].as_str() {
                crate::commands::download::download_markdown(c, md_url, &out)?;
            }
        }
        return Ok(final_result);
    }

    Ok(json!({"task_id": task_id}))
}

pub fn run_file(
    c: &MinerUClient,
    file: String,
    args: AgentArgs,
    wait: bool,
    download: Option<String>,
) -> Result<Value> {
    let path = Path::new(&file);
    if !path.is_file() {
        anyhow::bail!("not a readable file: {file}");
    }
    let file_name = path
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .to_string();

    let mut body = json!({"file_name": file_name});
    apply_agent_args(&mut body, &args);

    let result = c.agent_parse_file(&body)?;
    let task_id = result["data"]["task_id"]
        .as_str()
        .ok_or_else(|| anyhow::anyhow!("No task_id in response"))?
        .to_string();

    if let Some(file_url) = result["data"]["file_url"].as_str() {
        eprintln!("Uploading {}...", path.display());
        c.upload_file(file_url, path)?;
        eprintln!("  Uploaded.");
    }

    if wait || download.is_some() {
        let final_result = poll_agent(c, &task_id)?;
        if let Some(out) = download {
            if let Some(md_url) = final_result["data"]["markdown_url"].as_str() {
                crate::commands::download::download_markdown(c, md_url, &out)?;
            }
        }
        return Ok(final_result);
    }

    Ok(json!({"task_id": task_id}))
}

fn apply_agent_args(body: &mut Value, args: &AgentArgs) {
    if let Some(lang) = &args.language {
        body["language"] = json!(lang);
    }
    if let Some(pages) = &args.pages {
        body["page_range"] = json!(pages);
    }
    if args.table {
        body["enable_table"] = json!(true);
    }
    if args.ocr {
        body["is_ocr"] = json!(true);
    }
    if args.formula {
        body["enable_formula"] = json!(true);
    }
}
