# Settings Reference

## Appearance

| Setting | Values | Default |
|---|---|---|
| `theme` | `system`, `light`, `dark`, `high_contrast_light`, `high_contrast_dark` | `system` |

**Follow system** (the default) follows your system's appearance, and keeps
following it while orbok runs:

| Your system | orbok uses |
|---|---|
| Light | Light |
| Dark | Dark |
| Light, with more contrast | High contrast (light) |
| Dark, with more contrast | High contrast (dark) |

Until your system answers, orbok uses Light. Any other theme you choose
stays as it is, whatever your system says. `ORBOK_THEME` overrides both
for one run.

## Language

| Setting | Values | Default |
|---|---|---|
| `locale` | `en`, `ja`, `auto` | `auto` |

`auto` is not itself a language — it defers to your operating system's own
language setting, detected from `LANG`/`LANGUAGE` at startup. Choosing
English or Japanese in Settings overrides that detection until you choose
`auto` again.

*Internal:* orbok also keeps a copy of the resolved locale in its catalog
database, under the key `ui.locale`. This is written automatically whenever
`locale` changes (or is first detected) and read back as a fallback signal
at the next startup; it is not a separate setting and should not be
hand-edited.

## Text and motion

| Setting | Values | Default |
|---|---|---|
| `text_scale` | `default`, `large`, `larger`, `largest` | `default` |
| `reduced_motion` | `true`, `false` | `false` |

`reduced_motion` suppresses non-essential animations and transitions.
It defaults from your operating system's own reduced-motion signal, where
available; choosing it directly in Settings overrides that signal for this
profile.

## Indexing

| Setting | Values | Default |
|---|---|---|
| `background_indexing` | `true`, `false` | `true` |
| `pause_embedding_on_battery` | `true`, `false` | `true` |

Neither setting has a Settings-page control yet; both are read directly
from `settings.json`. `background_indexing` is the standing switch for
whether files are scanned, extracted, and made keyword-searchable at all.
`pause_embedding_on_battery` only affects the embedding step (turning text
into vectors for search by meaning) — keyword indexing keeps running on
battery either way; this setting decides whether vector generation waits
for external power. `settings.json` may also carry this field under its
former name, `pause_on_battery` — read once for compatibility, then written
back under the current name on the next save.

## Setup

| Setting | Values | Default |
|---|---|---|
| `embedding_model_dir` | a folder path, or unset | unset |

Set by the startup wizard once a working embedding model folder is
located; unset means search by meaning has never been configured, and
orbok falls back to keyword search alone. Not meant to be hand-edited —
use the wizard, or Settings' own folder picker, to change it.

## Privacy

| Setting | Values | Default |
|---|---|---|
| `remember_recent_searches` | `true`, `false` | `true` |

The one privacy control, and the whole truth about whether a search is
recorded: `false` stops new recent-search entries from being created, and
is also set automatically by a legacy `"privacy_mode": "strict"` value a
pre-Task-115 `settings.json` may still carry (read once; the next save
stops writing that field, since `remember_recent_searches: false` already
says the same thing on its own).

## Environment variables

| Variable | Purpose |
|---|---|
| `ORBOK_DATA_DIR` | Override the whole local profile — catalog, cache, models, and settings — standard mode only; rejected if combined with `--portable` |
| `ORBOK_THEME` | Override the resolved theme for one run (see [Appearance](#appearance)) |
| `RUST_LOG` | Tracing log level (e.g. `orbok=debug`) |

See [Quick Start: Data directory](../users/quick_start.md#data-directory)
for the full standard/portable precedence rule.

## When the platform configuration directory is unavailable

Standard mode without an `ORBOK_DATA_DIR` override needs the platform
configuration directory (`~/.config/orbok/` on Linux, `%APPDATA%\orbok\` on
Windows, and so on) to place `settings.json`. In environments without a
resolvable user environment — containers, service accounts, kiosks — that
directory may not exist, and orbok reports this as a startup error rather
than silently falling back to a substitute location. The error message
names both remedies:

- Run with `--portable`, which never touches the platform configuration
  directory at all (see [Quick Start: Portable
  mode](../users/quick_start.md#portable-mode)).
- Set `ORBOK_DATA_DIR` to a writable directory, which relocates settings
  alongside the rest of the profile in standard mode.

Both modes start normally in this situation — only unoverridden standard
mode requires the platform configuration directory to exist.
