# Supported File Types

## Supported

"Where a result points" is how precisely orbok can say where in the file a
match is, and where its excerpt comes from.

| Type | Extensions | Where a result points |
|---|---|---|
| Plain text | `.txt`, `.log` | Exact lines; excerpt read from the file |
| Markdown | `.md`, `.markdown` | Exact lines, under their heading; excerpt read from the file |
| CSV | `.csv` | Exact lines (read as plain text, not as rows and columns) |
| Source code | `.rs`, `.py`, `.js`, `.ts`, `.go`, `.java`, `.c`, `.cpp`, `.sql`, and more | Exact lines |
| Config | `.toml`, `.yaml`, `.yml`, `.json`, `.xml` | Exact lines |
| PDF | `.pdf` | The page; excerpt from the extracted text |
| DOCX | `.docx` | The paragraph; excerpt from the extracted text |
| HTML | `.html`, `.htm` | The block of text; excerpt from the extracted text |

A PDF that contains only scanned images has no text for orbok to read:
orbok has no OCR.

## Not supported

XLSX, PPTX, email archives, browser bookmarks, and text in images (OCR).
None is scheduled; OCR is parked (RFC-025).

## Unsupported (skipped silently)

Binary files, encrypted files, and files exceeding the configured
maximum size are cataloged as `unsupported` and skipped during indexing.
