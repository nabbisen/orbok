# FAQ

**Does orbok upload my files?**
No. All processing is local. Even with an embedding model installed,
inference runs on your computer only. See the
[privacy policy](https://github.com/nabbisen/orbok/blob/main/PRIVACY.md)
for the one exception (downloading the model itself) and what it does and
does not send.

**Can I search encrypted files?**
Not in v0.x. orbok cannot read the text of an encrypted file, so it is
skipped and never appears in results.

**Why is search by meaning unavailable?**
No embedding model is set up. orbok offers "Set up search by meaning" each
time it starts until one is: choose **Download from HuggingFace**, or
enter the folder of a model you already have (see Local AI Models). The **Models** view shows whether a model is **Available** or
**Missing**. Keyword search always works without a model.

**How do I free up disk space?**
Open the **Storage** view and press a button under **Safe cleanup**:
**Clear extracted text** frees the most; **Remove old data from updated
files** frees what earlier versions of changed files left. Your folders and
search data stay. **Reset saved app data...** goes further: it removes your
registered folders and all search data, so you would add your folders
again. Your files are never changed or deleted.

**My folder is showing as Needs update. What does that mean?**
A file in the folder changed after orbok prepared it. orbok checks every
registered folder each time it starts, and you can refresh a folder on
demand from the Folders view (**Prepare again**, or `Ctrl/Cmd+R` with a
folder selected) without waiting for a restart.

**How do I search Japanese text?**
Just type normally. orbok detects CJK characters and uses the trigram index
automatically. Full-width ASCII letters and digits are normalized to
half-width; half-width katakana is not normalized.

**Can I use orbok on a server without a display?**
`orbok --check` validates the backend without a display, for CI and
servers. orbok itself is a desktop application. Its library crates are
published (`orbok-workers` for indexing, `orbok-search` for search), but
they are built for orbok and promise no stable API.
