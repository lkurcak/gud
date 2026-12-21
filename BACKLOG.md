# Backlog

## Now

## Later

- [The editor on Windows](backlog/windows-editor.md): `e` and `T` in `gud log` can't start the
  editors the Git for Windows installer sets up, nor vim: run the editor through git's shell.
- A background fetch never refreshes the view while one remote fails: `git fetch --all` then
  exits 1 though it fetched the rest, and `Fetcher` signals success only. Signal every attempt.
- [Tests for what changes the repository](backlog/git-tests.md): `reword`, `delete_branch` and
  the parsers have none; `src/git.rs` runs git in the process's directory, one for all tests.
- Light: turn off Dependabot's weekly cargo PRs (`open-pull-requests-limit: 0`), as every other
  repo has; `forge deps` replaces them. A forge check could report a dependabot.yml that hasn't.
- Light: `gud --help` lags: `log` leaves out tagging (0.1.4), and `branch`, there and in the
  README, remote branches and search (0.1.5).
- Publish to winget. The release workflow submits it; waiting on the first manifest,
  [microsoft/winget-pkgs#450319](https://github.com/microsoft/winget-pkgs/pull/450319), to merge (was #14).
  Then release 0.1.10, which the workflow submits to winget as an update.
- [Smart branch tracking](backlog/gone-branches.md): mark the local branches whose upstream was
  deleted after a squash-merge, which `git branch -d` doesn't see as merged (was #17).
- `gud log` shows a new commit without being asked, through git hooks or a periodic check, not
  a refresh key. For now it reloads only after a background fetch (was #28).

## Done

- A review of gud, which left five findings under Later.
- Plain `gud` prints the help and exits 0, which winget's validation and forge's release check
  want.
- The privacy policy is the `PrivacyUrl` in
  [microsoft/winget-pkgs#450319](https://github.com/microsoft/winget-pkgs/pull/450319), and the
  moderator is told.
- A privacy policy, [PRIVACY.md](PRIVACY.md), and the background fetch in the README, which
  winget's moderators asked for (#37).
