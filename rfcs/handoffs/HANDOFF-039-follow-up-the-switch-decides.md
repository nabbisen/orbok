# HANDOFF-039 follow-up: "Remember recent searches" does what it shows

**RFC:** [RFC-039](../done/039-privacy-modes-and-local-data-visibility.md),
Amendment 1 (§20a: privacy is the fixed defaults and one switch). Implemented
in 0.19.0, amended 2026-09-25 (Task 115).
**Written:** 2026-12-30, by the architect, from the documentation audit of
that date (`.git-exclude/reviewed/347-documentation-audit-2026-12-30.md`).
**Lands in:** the release after 0.33.0. No version number is created by this work.

## Why

The switch and what orbok does can disagree, and when they do, orbok records
searches while showing the switch Off.

- Turning the switch Off saves the setting
  (`backend_actions::toggle_remember_recent_searches`,
  `crates/app/src/backend_actions.rs:68-92`). If the save fails, the state
  still changes (the switch shows Off), the history is cleared, and the
  "not saved" notice appears.
- Each search then decides whether to record by **reading the settings file
  again** (`crates/app/src/router.rs:1006`,
  `load_runtime_settings(...).unwrap_or_default()`), not by asking the switch.
  The file still says On, so the next search is recorded.
- The test `a_remember_setting_that_is_not_saved_says_so_and_offers_the_same_change`
  checks the notice only.

Confirmed by reading the code at `724625a`; not run. The window is narrow (a
settings file that cannot be written), but it is exactly the situation in
which a person has asked orbok not to keep something.

## The rule

**What the switch shows is what orbok does, for as long as orbok runs.** The
file is how the choice survives a restart, not how a running orbok decides.

## What to build

1. Recording reads the switch the person sees,
   `AppState::remember_recent_searches` (`crates/ui/src/state.rs:721`), which
   startup already fills from the settings (`bootstrap/startup.rs:233`) and
   the toggle already updates. Pass it into `history::record_search` (or the
   `PrivacySettings` built for it) in place of the file read at
   `router.rs:1006`. Any other place that decides whether to record follows
   the same value; find them with `grep -rn history_enabled crates/`.
2. Keep the failed-save behaviour as it is: the switch shows the person's
   choice, the notice says it was not saved and offers Try again. With (1)
   that choice now holds for the session.
3. No new text. The notice's existing words ("not saved") are still true:
   the choice holds now and is lost at restart unless Try again succeeds.
   Check `docs/src/users/` says nothing that contradicts that.

## Tests (each observed failing before its fix)

1. With a settings file that cannot be written, turn the switch Off, run a
   search through the real router path, and assert nothing was recorded.
2. The converse: switch On (saved), a search is recorded.
3. Mutation for the review request: put the file read back at
   `router.rs:1006`; test 1 fails.

## Definition of done

- [ ] Built; tests green in CI (`cross` runs `orbok --bin` on all three
      platforms).
- [ ] The mutation observed failing, restored byte-identical.
- [ ] CHANGELOG `[Unreleased]`, under Fixed: "With "Remember recent searches"
      off, a search could still be recorded if the setting could not be
      saved."
- [ ] Review request in `.git-exclude/review-request/`.
