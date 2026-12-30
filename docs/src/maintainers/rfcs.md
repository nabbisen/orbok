# RFCs

orbok's requirements and designs are RFCs in the repository's
[`rfcs/`](https://github.com/nabbisen/orbok/tree/main/rfcs) directory. The
index, with every RFC's current state, is
[`rfcs/README.md`](https://github.com/nabbisen/orbok/blob/main/rfcs/README.md).
This page explains how to read it; it does not repeat it, so it cannot go
stale.

## Where an RFC's state lives

The folder an RFC is in is its state (RFC-000, 5-folder variant):

| Folder | State |
|---|---|
| `proposed/` | Under review, or parked with the condition that would reopen it |
| `accepted/` | The owner signed off; the implementer may start, or it is being built |
| `done/` | Implemented, with a closure record in `closures/` naming the evidence for each acceptance criterion (RFC-063) |
| `archive/` | Withdrawn or superseded |

An RFC in `done/` can still carry an **open** amendment or a defect found
after it closed; its row in the index says so and names the handoff that
fixes it.

## Related directories

- [`rfcs/handoffs/`](https://github.com/nabbisen/orbok/tree/main/rfcs/handoffs):
  implementation-ready handoffs for the dev team, indexed with each one's
  state.
- [`rfcs/closures/`](https://github.com/nabbisen/orbok/tree/main/rfcs/closures):
  the evidence each `done/` RFC entered with.
- [`rfcs/appendices/`](https://github.com/nabbisen/orbok/tree/main/rfcs/appendices):
  normative data and reports that belong to an RFC, such as RFC-050's model
  trust root (Appendix B).

`bash scripts/check-rfc-lifecycle.sh` checks that statuses, folders, index
links, numbers and closure records agree. It reads the git index, so stage
files before running it. CI runs it on every push.
