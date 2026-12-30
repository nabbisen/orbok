# Storage and Cleanup

## What orbok stores

orbok does **not** copy your source files. It stores:

| Category | Contents | How to clear it |
|---|---|---|
| Catalog | Your folders, file records, recent searches | **Reset saved app data...** |
| Keyword index | The two keyword indexes (words, and Japanese and partial words) | **Prepare keyword search again** |
| Vector index | What search by meaning uses | **Prepare search by meaning again** |
| Extracted text | The text orbok read from PDF, DOCX and other files, kept so it need not read them again | **Clear extracted text** |
| Models | The model for search by meaning | Not cleared from here |
| Temporary previews | Nothing today (see below) | **Clear temporary previews** |
| Old search results | Nothing today (see below) | **Clear old search results** |
| Logs | Nothing: orbok writes no log file | — |

The Advanced view also shows the size of the cache file on disk.

The **Storage** view shows up to three lines by default: **Search data**,
**Models** and **Temporary previews**. The third line is, in practice, the
**extracted text** of your documents, not previews; it will be renamed. Turn
on **Advanced view** in **Settings** to see each category above, and the two
**Prepare ... again** buttons. Those two ask first, remove what orbok
prepared and prepare it again from your files.

**Temporary previews** and **Old search results**: no version of orbok
stores anything there yet, so their buttons have nothing to clear. Both are
being removed ([`ROADMAP.md`](https://github.com/nabbisen/orbok/blob/main/ROADMAP.md),
Open Work).

## Safe cleanup

The **Storage** view shows what orbok stores. Under **Safe cleanup**:

- **Clear extracted text** — all extracted text (read again automatically
  the next time a file needs it)
- **Remove old data from updated files** — what orbok kept from earlier
  versions of files that have since changed
- **Clear temporary previews** and **Clear old search results** — nothing
  to clear today (see above)

Extracted text is also limited on its own: an entry older than 90 days is
never used, and when there are more than 20,000 entries, the least recently
used are removed when preparing goes idle.

Safe cleanup **never** deletes your source files or source registrations.

## When a folder or a file is gone

- **Remove from orbok** (on **Folders**) removes the folder and what orbok
  prepared for search from it. One part stays for now: the folder's
  **extracted text**, until you choose **Clear extracted text** or the
  20,000-entry limit removes it (after 90 days it is no longer used). This
  is a known defect, being fixed.
- **A file you delete** stops appearing in results the next time orbok
  checks its folder, but what orbok prepared from it stays until **Reset
  saved app data...** or removing the folder. This is also being fixed:
  orbok will remove it when it finds the file gone.

Both are listed under Open Work in
[`ROADMAP.md`](https://github.com/nabbisen/orbok/blob/main/ROADMAP.md).

## Reset saved app data

**Reset saved app data...** removes all source registrations, indexes, and cached
data (including the extracted-text cache). Your actual files on disk are
never touched. This action requires confirmation.
