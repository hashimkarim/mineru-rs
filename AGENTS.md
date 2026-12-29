# Working on mineru-rs

- Read [docs/PORT.md](docs/PORT.md) first. It is the contract; update its
  status table as part of each change that moves it.
- The Python reference is the specification. Where Rust and Python differ,
  Python is right, unless the difference is recorded in docs/PORT.md under
  "Deliberate differences" with a reason.
- Never mark a component done from reading code. Name the command that
  compared it with Python and its result.
- Never weaken, skip or loosen a comparison to get it green.
- Check a dependency's licence before reading or porting its source. Do not
  port GPL, LGPL or AGPL code; write that part from a published
  specification and observed behaviour, or stop and report it.
- Record every ported or bundled package in THIRD_PARTY.md when you add it.
- Commit small and push to main often. No AI attribution in commits.
- **Nothing goes on the system disk.** Run `source env.sh` in every shell.
  Large data stays out of the repo, in `$MINERU_RS_DATA`. Keep at least 15 GB
  free on `/mnt/mir-project`, which other projects share. If that is not
  enough, stop and ask the user.
- The machine is shared. Run heavy work under `nice`, use at most 12 build or
  test jobs, and check `free -g`, `df -h /mnt/mir-project` and `nvidia-smi`
  before big runs. Do not delete or stop anything this project did not create.
