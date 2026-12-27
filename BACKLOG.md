# Backlog

## Now

## Later

- [Keys with Ctrl or Alt held](backlog/modifier-keys.md) act as the plain letter: Ctrl-D in
  `gud branch` deletes the selected branch, and Ctrl-R in `gud log` soft-resets, unasked. On Windows,
  characters typed with AltGr are dropped from the search and the tag's name.
- On Windows the background fetch can still ask for a login, every 30 seconds, though the README and
  PRIVACY.md say never: `fetch_quietly` leaves askpass alone there, and Git Bash sets `SSH_ASKPASS`,
  VS Code's terminal `GIT_ASKPASS`. An empty `GIT_ASKPASS` stops git asking either (tried on Linux).
- [The background fetch breaks a `git pull`](backlog/fetch-and-pull.md) made right after `gud branch`
  exits, as the fetch goes on without it: "cannot lock ref". Stop it when gud is done.
- Rewording a commit that isn't in UTF-8 garbles its author's name, as `rewrite_commit` drops the
  `encoding` header but keeps the name's bytes; with `i18n.commitEncoding` set, the message too. Take
  both from git with `--encoding=UTF-8` (`git log --format=raw` has the name), and test it.
- `gud log` can hard-reset to, or tag, another commit than its prompt names: the prompt keeps a row
  number, and a background fetch reloads the rows under it. (Tried: a commit made elsewhere between
  `R` and `y`.) Keep the hash, and the selected commit by its hash, as `gud branch` does by name.
- [What a commit's text does to the terminal](backlog/terminal-text.md): escape sequences in a
  message reach it as they are, and wide characters break the columns.
- Rewording the oldest commit of a shallow clone (`e`) breaks its history: the new commit names a
  parent that isn't there, and `git log` stops with an error. Refuse a commit for which
  `git log --format=%P` lists fewer parents than the commit itself.
- Ctrl-C in the pager, or while an editor like `code --wait` is open, kills gud: the shell and less
  then share the keyboard, and `GUD_EDITMSG` stays in `.git`. A SIGINT handler that does nothing
  fixes it (tried with signal-hook, which crossterm brings already); check it on Windows too.
- [Where gud misreads git](backlog/git-mismatches.md): a branch named like a tag, one that two
  remotes have, three of git's settings, `FETCH_HEAD`, and an error that's dropped.
- [The editor on Windows](backlog/windows-editor.md): `e` and `T` in `gud log` can't start the
  editors the Git for Windows installer sets up, nor vim: run the editor through git's shell.
- A background fetch never refreshes the view while one remote fails: `git fetch --all` then
  exits 1 though it fetched the rest, and `Fetcher` signals success only. Signal every attempt.
- [Tests for what changes the repository](backlog/git-tests.md): `reword`, `delete_branch` and
  the parsers have none; `src/git.rs` runs git in the process's directory, one for all tests.
- Light: `enter` in `gud log` flashes a short commit by when `LESS` has `F` in it (`FRX`, say): less
  quits at once. gud sets `LESS` only where it's unset; add ` -+F` to one that's set (tried).
- Light: turn off Dependabot's weekly cargo PRs (`open-pull-requests-limit: 0`), as most other
  repos have; `forge deps` replaces them. A forge check could report a dependabot.yml that hasn't.
- Light: `gud --help` lags: `log` leaves out tagging (0.1.4), and `branch`, there and in the
  README, remote branches and search (0.1.5).
- [Smart branch tracking](backlog/gone-branches.md): mark the local branches whose upstream was
  deleted after a squash-merge, which `git branch -d` doesn't see as merged (was #17).
- `gud log` shows a new commit without being asked, through git hooks or a periodic check, not
  a refresh key. For now it reloads only after a background fetch (was #28).

## Done

- A third review of gud, which left five findings under Later.
- A second review of gud, which left five findings at the top of Later.
- gud is on winget, since [microsoft/winget-pkgs#450319](https://github.com/microsoft/winget-pkgs/pull/450319)
  merged, and the README says so. 0.1.10 is the first release the workflow submits there as an
  update (was #14).
- A review of gud, which left five findings under Later.
- Plain `gud` prints the help and exits 0, which winget's validation and forge's release check
  want.
- The privacy policy is the `PrivacyUrl` in
  [microsoft/winget-pkgs#450319](https://github.com/microsoft/winget-pkgs/pull/450319), and the
  moderator is told.
- A privacy policy, [PRIVACY.md](PRIVACY.md), and the background fetch in the README, which
  winget's moderators asked for (#37).
