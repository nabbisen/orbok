## ✨ Contributing

We’re happy to receive feedback, bug reports, and questions via GitHub Issues.  
Pull requests are also welcome — though please note that we may not always be able to accept them.

This project is maintained as a labor of love. We welcome community participation, but:

- Issues that are respectful and constructive are appreciated.
- Pull requests are reviewed, but acceptance is not guaranteed.
- We do not engage in long debates or vision disagreements.
- If you have a different direction in mind, please fork freely, provided proper licensing is respected.

Thanks for understanding the scope and spirit of the project.

### Before opening a pull request

```sh
cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings
```

CI also checks, on every push:

- **New dependencies:** permissive licences or MPL-2.0 only, never GPL or
  LGPL, and from crates.io only (`cargo deny check licenses sources`,
  RFC-067).
- **The UI:** no literal sizes or colours in views
  (`scripts/check-design-tokens.sh`), and every visible word in both English
  and Japanese through the typed catalog (`scripts/check-i18n-literals.sh`).
- **The catalog:** a released migration is never edited; add a new one
  (RFC-062).

See [Local Development](../docs/src/maintainers/development.md) for the full test suite and how to run the app.
