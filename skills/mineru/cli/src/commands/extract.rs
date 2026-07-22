use crate::client::MinerUClient;
use crate::poll_task;
use crate::ExtractArgs;
use anyhow::Result;
use serde_json::{json, Value};

pub fn run(
    c: &MinerUClient,
    url: String,
    args: ExtractArgs,
    wait: bool,
    download: Option<String>,
) -> Result<Value> {
    let mut body = json!({
        "url": url,
        "model_version": args.model,
    });
    if args.ocr {
        body["is_ocr"] = json!(true);
    }
    if args.no_table {
        body["enable_table"] = json!(false);
    }
    if args.no_formula {
        body["enable_formula"] = json!(false);
    }
    if let Some(lang) = &args.language {
        body["language"] = json!(lang);
    }
    if let Some(pages) = &args.pages {
        body["page_ranges"] = json!(pages);
    }
    if let Some(formats) = &args.formats {
        let fmts: Vec<&str> = formats.split(',').map(|s| s.trim()).collect();
        body["extra_formats"] = json!(fmts);
    }

    let result = c.extract_url(&body)?;
    let task_id = result["data"]["task_id"]
        .as_str()
        .ok_or_else(|| anyhow::anyhow!("No task_id in response"))?
        .to_string();

    if wait || download.is_some() {
        let final_result = poll_task(c, &task_id)?;
        if let Some(dir) = download {
            if let Some(zip_url) = final_result["data"]["full_zip_url"].as_str() {
                crate::commands::download::download_zip(c, zip_url, &dir)?;
            }
        }
        return Ok(final_result);
    }

    Ok(json!({"task_id": task_id}))
}
