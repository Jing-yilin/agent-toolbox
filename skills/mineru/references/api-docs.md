# MinerU API Endpoints Reference

Independently written, unofficial summary of MinerU's public API documentation: <https://mineru.net/apiManage/docs>. Verify current behavior, limits, schemas, and terms upstream before use.

## Precision Extract API (v4)

Auth: `Authorization: Bearer <token>`

### Single File Extract
```
POST https://mineru.net/api/v4/extract/task
```
Body: url, model_version (pipeline|vlm|MinerU-HTML), is_ocr, enable_table, enable_formula, language, page_ranges, extra_formats, data_id, callback, seed, no_cache, cache_tolerance

### Get Task Result
```
GET https://mineru.net/api/v4/extract/task/{task_id}
```
Response states: done, pending, running, failed, converting

### Batch URL Extract
```
POST https://mineru.net/api/v4/extract/task/batch
```
Body: files[{url, is_ocr, data_id, page_ranges}], model_version, enable_table, enable_formula, language, callback, seed, extra_formats, no_cache, cache_tolerance. Max 50 URLs.

### Batch File Upload
```
POST https://mineru.net/api/v4/file-urls/batch
```
Body: files[{name, is_ocr, data_id, page_ranges}], model_version, enable_table, enable_formula, language, callback, seed, extra_formats. Max 50 files. Returns file_urls for PUT upload.

### Get Batch Results
```
GET https://mineru.net/api/v4/extract-results/batch/{batch_id}
```

## Agent Lightweight API (v1)

No auth required. IP rate-limited.

### Parse by URL
```
POST https://mineru.net/api/v1/agent/parse/url
```
Body: url (required), file_name, language, enable_table, is_ocr, enable_formula, page_range

### Parse by File Upload
```
POST https://mineru.net/api/v1/agent/parse/file
```
Body: file_name (required), language, enable_table, is_ocr, enable_formula, page_range
Returns: task_id + file_url (signed upload URL). PUT file bytes to file_url.

### Query Result
```
GET https://mineru.net/api/v1/agent/parse/{task_id}
```
States: done (markdown_url), waiting-file, uploading, pending, running, failed (err_msg, err_code)

## Language Values

ch (default), en, japan, korean, chinese_cht, ch_server, ta, te, ka, el, th, latin, arabic, cyrillic, east_slavic, devanagari

## Error Codes

### Precision API
A0202 (invalid token), A0211 (expired), -500 (param error), -60002 (bad format), -60005 (>200MB), -60006 (>200p), -60007 (model unavailable), -60012 (task not found), -60018 (daily limit)

### Agent API
-30001 (>10MB), -30002 (unsupported type), -30003 (>20p), -30004 (param error)
