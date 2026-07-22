use crate::client::MinerUClient;
use crate::poll_batch;
use crate::ExtractArgs;
use anyhow::Result;
use serde_json::{json, Value};
use std::path::Path;

pub fn run_urls(
    c: &MinerUClient,
    urls: Vec<String>,
    args: ExtractArgs,
    wait: bool,
    download: Option<String>,
) -> Result<Value> {
    validate_batch_len(urls.len())?;
    if urls.iter().any(|url| url.trim().is_empty()) {
        anyhow::bail!("document URLs must not be empty");
    }
    let files: Vec<Value> = urls
        .iter()
        .map(|url| {
            let mut file = json!({"url": url});
            if args.ocr {
                file["is_ocr"] = json!(true);
            }
            if let Some(pages) = &args.pages {
                file["page_ranges"] = json!(pages);
            }
            file
        })
        .collect();

    let mut body = json!({
        "files": files,
        "model_version": args.model,
    });
    apply_batch_args(&mut body, &args);

    let result = c.extract_batch_urls(&body)?;
    let batch_id = result["data"]["batch_id"]
        .as_str()
        .ok_or_else(|| anyhow::anyhow!("No batch_id in response"))?
        .to_string();

    if wait || download.is_some() {
        let final_result = poll_batch(c, &batch_id)?;
        if let Some(dir) = download {
            download_batch(c, &final_result, &dir)?;
        }
        return Ok(final_result);
    }

    Ok(json!({"batch_id": batch_id}))
}

pub fn run_upload(
    c: &MinerUClient,
    files: Vec<String>,
    args: ExtractArgs,
    wait: bool,
    download: Option<String>,
) -> Result<Value> {
    validate_batch_len(files.len())?;
    for file in &files {
        if !Path::new(file).is_file() {
            anyhow::bail!("not a readable file: {file}");
        }
    }
    let file_entries: Vec<Value> = files
        .iter()
        .map(|path| {
            let name = Path::new(path)
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .to_string();
            let mut file = json!({"name": name});
            if args.ocr {
                file["is_ocr"] = json!(true);
            }
            if let Some(pages) = &args.pages {
                file["page_ranges"] = json!(pages);
            }
            file
        })
        .collect();

    let mut body = json!({
        "files": file_entries,
        "model_version": args.model,
    });
    apply_batch_args(&mut body, &args);

    let result = c.upload_batch(&body)?;
    let batch_id = result["data"]["batch_id"]
        .as_str()
        .ok_or_else(|| anyhow::anyhow!("No batch_id in response"))?
        .to_string();

    let upload_urls = result["data"]["file_urls"]
        .as_array()
        .ok_or_else(|| anyhow::anyhow!("No file_urls in response"))?;
    if upload_urls.len() != files.len() {
        anyhow::bail!(
            "MinerU returned {} upload URLs for {} files",
            upload_urls.len(),
            files.len()
        );
    }
    for (path, url) in files.iter().zip(upload_urls) {
        let upload_url = url
            .as_str()
            .ok_or_else(|| anyhow::anyhow!("Invalid upload URL in response"))?;
        let path = Path::new(path);
        eprintln!("Uploading {}...", path.display());
        c.upload_file(upload_url, path)?;
        eprintln!("  Uploaded {}", path.display());
    }

    if wait || download.is_some() {
        let final_result = poll_batch(c, &batch_id)?;
        if let Some(dir) = download {
            download_batch(c, &final_result, &dir)?;
        }
        return Ok(final_result);
    }

    Ok(json!({"batch_id": batch_id}))
}

fn validate_batch_len(len: usize) -> Result<()> {
    if !(1..=50).contains(&len) {
        anyhow::bail!("batch must contain 1 to 50 documents");
    }
    Ok(())
}

fn apply_batch_args(body: &mut Value, args: &ExtractArgs) {
    if args.no_table {
        body["enable_table"] = json!(false);
    }
    if args.no_formula {
        body["enable_formula"] = json!(false);
    }
    if let Some(lang) = &args.language {
        body["language"] = json!(lang);
    }
    if let Some(formats) = &args.formats {
        body["extra_formats"] = json!(formats.split(',').map(str::trim).collect::<Vec<_>>());
    }
}

fn download_batch(c: &MinerUClient, result: &Value, dir: &str) -> Result<()> {
    if let Some(results) = result["data"]["extract_result"].as_array() {
        for (index, item) in results.iter().enumerate() {
            if let Some(zip_url) = item["full_zip_url"].as_str() {
                let name = format!("result-{:03}.zip", index + 1);
                crate::commands::download::download_zip_named(c, zip_url, dir, &name)?;
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn applies_batch_formats() {
        let args = ExtractArgs {
            model: "vlm".into(),
            ocr: false,
            no_table: false,
            no_formula: false,
            language: None,
            pages: Some("1-3".into()),
            formats: Some("docx, html".into()),
        };
        let mut body = json!({});
        apply_batch_args(&mut body, &args);
        assert_eq!(body["extra_formats"], json!(["docx", "html"]));
        assert!(validate_batch_len(0).is_err());
        assert!(validate_batch_len(50).is_ok());
        assert!(validate_batch_len(51).is_err());
    }
}
