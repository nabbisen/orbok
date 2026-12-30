# Local AI Models

## Why models?

Keyword search works without any models. Search by meaning requires a
local embedding model.

## Privacy guarantee

Model files are stored on your computer. They are used only for local
inference. Documents are **never** sent to the model provider's servers.

## Setting up a model

Until a model is set up, orbok opens **Set up search by meaning** each time
it starts. You can choose **Skip — use keyword search only**; the screen
comes back the next time orbok starts.

- **Download from HuggingFace:** orbok shows what it will download (the
  provider, the exact size and the license) under **Review model
  download**. **Agree and download** starts it, and orbok verifies the
  files before it uses them.
- **Files you already have:** choose **Choose a folder** and pick the folder
  that contains `onnx/model.onnx` and `tokenizer.json`, or type or paste its
  path into **Folder path…** and press Enter. orbok checks the folder as soon
  as you choose it, and says which file is missing if one is. When it has
  found both files, choose **Use this model**.

When orbok has the model, it says **The model is ready to use** and offers
**Use this model**; choose **Back** to pick another folder instead. Search by
meaning turns on when you choose **Use this model**.

The **Models** view only shows the state: **Search by meaning** is
**Available** or **Missing**. It has no buttons.

## Changing the embedding model

orbok offers one model, `multilingual-e5-small`, and prepares any file it
has not yet prepared for search by meaning in the background, including when
you set the model up after adding folders.

If you choose a **different** model from your own files, orbok does not yet
tell it apart from the one it offers: what it prepared with the old model is
mixed with the new one, and results get worse. After changing to a different
model, choose **Prepare search by meaning again** (turn on **Advanced view**
in **Settings**, then open **Storage**). This is a known defect, being fixed
(Open Work in
[`ROADMAP.md`](https://github.com/nabbisen/orbok/blob/main/ROADMAP.md)).

## Which model

The model orbok downloads is
[`intfloat/multilingual-e5-small`](https://huggingface.co/intfloat/multilingual-e5-small)
(MIT licence, 384 dimensions), at a pinned revision whose every file's size
and SHA-256 orbok checks before using it. It was chosen for Japanese and
English search on an ordinary computer's CPU (RFC-021). A folder you choose
must contain the same two files, `onnx/model.onnx` and `tokenizer.json`; a
model that does not produce 384 dimensions does not work with orbok.
