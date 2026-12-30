# Searching

## Choosing where to search

Type a question and press Search. If no folder is chosen yet and you have
already added one or more, orbok offers them by name right there -- pick one
and your search runs. **Choose another folder** opens your system's own
folder picker instead, for a folder you have not added yet. With no folders
added, Search goes straight to that picker. Cancelling keeps what you typed.

If the system's folder picker does not open within a few seconds (no portal
backend installed, on Linux), orbok tells you and lets you try again or
choose a different folder, instead of leaving the button looking like
nothing happened.

The chosen folder is shown by name. Pressing its name lets you choose another
folder, and its **×** clears it (your search text stays). Beside it, two options, **This folder and subfolders** and
**This folder only**, say where this search looks; the one with a check mark
is chosen, and pressing the other changes it. A folder that is set to **This
folder only** on the **Folders** view shows only its own option: nothing below
it is prepared, so the search looks only in the folder. Choosing a
folder inside a folder you added searches that added folder, limited to the
folder you chose.

## Search modes

The **Mode** choice appears when **Advanced view** is on (**Settings**). By
default orbok uses **Auto**. **By meaning** stays unavailable until search
by meaning is set up.

| Mode | Best for |
|---|---|
| **Auto** | General queries — uses keyword search, and search by meaning when it is set up |
| **Keyword** | Identifiers, error codes, code symbols |
| **By meaning** | Natural-language questions |

## Keyword tips

- Use the full identifier: `ERR-4042`, `client_secret`, `refresh_token`
- Every word you type must appear. Quotation marks do not search for an
  exact phrase, and words like `OR` or `NOT` are searched as words.
- Use Keyword mode for source code and log searches
- To narrow results by kind of file or by date: not available yet. You can
  choose the folder to search in (above).

## Japanese search

orbok uses both a unicode61 tokenizer and a trigram index. Queries
containing Japanese characters automatically use both. Full-width
characters (Ａ, Ｂ, Ｃ) are normalized to half-width before matching.

## Result badges

Needs update and File not found always show. **Keyword** and **By meaning**
show when **Advanced view** is on.

| Badge | Meaning |
|---|---|
| Keyword | Matched by the FTS5 keyword index |
| By meaning | Matched by search by meaning, using a local model |
| Needs update | Source file changed since this chunk was indexed |
| File not found | orbok cannot find the source file (moved, deleted, or its drive is disconnected) |

## Excerpts

The excerpt under each result is read from the file itself for text,
Markdown, CSV and code, and from the text orbok extracted for PDF, DOCX and
HTML. If the file is gone, or its extracted text was cleared, the result
shows "(preview unavailable)" in its place. Only files in a folder you added, and not paused, are ever
read.
