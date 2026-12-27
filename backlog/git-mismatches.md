[← Backlog](../BACKLOG.md)

# Where gud misreads git

Each is small, and each was tried with gud 0.1.10 and git 2.56 on Linux. All but the last are in
`src/git.rs`.

- **A branch that shares its name with a tag** can't be switched to or deleted.
  `local_branches` asks for `%(refname:short)`, which is `heads/v1` when there's a tag `v1` too,
  and `git switch` and `git branch -d` refuse that. A branch called `stash` does the same once
  there's a stash. Ask for `%(refname:lstrip=2)`.
- **`log.showSignature = true`** breaks `gud log` on signed commits. git prints `Good "git"
  signature for …` ahead of the format, so it ends up in the hash: the preview and reset fail,
  and `e` ends gud with an error. In `message` it would end up in the text to edit. Pass
  `--no-show-signature` in `commits`, `message` and `preview`.
- **A comment string other than one character** (`core.commentChar = //`, or
  `core.commentString`, since git 2.45) leaves gud's hints in the message. `comment_char` falls
  back to `#`, and `git stripspace` strips only what's set, so `e` committed "# Editing the
  message of 0fbba1e." Pass the hints through `git stripspace --comment-lines`, which adds
  git's own, and `comment_char` can go.
- **`tag.gpgSign = true`** makes `t` open the editor for a message, under gud's screen and with
  its output captured, and the tag comes out annotated. Pass `--no-sign` for a lightweight tag:
  with it, git makes one.
- **The background fetch overwrites `FETCH_HEAD`.** After `git fetch origin pull/1/head` in
  another terminal, `git switch -c pr FETCH_HEAD` can get main instead, as gud fetched in
  between. Pass `--no-write-fetch-head` (git 2.29), which works with `--all`.
- **A branch that two remotes have** shows once, for the remote with the newer commit. With
  `origin/fix` and a newer `fork/fix`, a search for `origin/fix` finds nothing. `branches` hides a
  remote branch when its name was seen before, on any remote: hide it only for a local branch.
- **`gud log` outside a repository says "No commits."**, and so it does whatever git's error
  was: `log::run` drops it. `gud branch` prints it. Keep "No commits." for a repository without
  any.

The first four can each have a test once those can have a repository of their own
([Tests for what changes the repository](git-tests.md)).
