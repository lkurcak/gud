# Backlog

## Now

## Later

- Publish to winget. The release workflow submits it; waiting on the first manifest,
  [microsoft/winget-pkgs#450319](https://github.com/microsoft/winget-pkgs/pull/450319), to merge (was #14).
  Then release 0.1.10, which the workflow submits to winget as an update.
- [Smart branch tracking](backlog/gone-branches.md): mark the local branches whose upstream was
  deleted after a squash-merge, which `git branch -d` doesn't see as merged (was #17).
- `gud log` shows a new commit without being asked, through git hooks or a periodic check, not
  a refresh key. For now it reloads only after a background fetch (was #28).

## Done

- Plain `gud` prints the help and exits 0, which winget's validation and forge's release check
  want.
- The privacy policy is the `PrivacyUrl` in
  [microsoft/winget-pkgs#450319](https://github.com/microsoft/winget-pkgs/pull/450319), and the
  moderator is told.
- A privacy policy, [PRIVACY.md](PRIVACY.md), and the background fetch in the README, which
  winget's moderators asked for (#37).
