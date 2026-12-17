# Backlog

## Now

1. Add `PrivacyUrl: https://github.com/lkurcak/gud/blob/main/PRIVACY.md` to the locale
   manifest in [microsoft/winget-pkgs#450319](https://github.com/microsoft/winget-pkgs/pull/450319),
   and tell the moderator it's there.

## Later

- Publish to winget. The release workflow submits it; waiting on the first manifest,
  [microsoft/winget-pkgs#450319](https://github.com/microsoft/winget-pkgs/pull/450319), to merge (was #14).
- [Smart branch tracking](backlog/gone-branches.md): mark the local branches whose upstream was
  deleted after a squash-merge, which `git branch -d` doesn't see as merged (was #17).
- `gud log` shows a new commit without being asked, through git hooks or a periodic check, not
  a refresh key. For now it reloads only after a background fetch (was #28).

## Done

- A privacy policy, [PRIVACY.md](PRIVACY.md), and the background fetch in the README, which
  winget's moderators asked for.
