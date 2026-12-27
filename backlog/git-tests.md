[← Backlog](../BACKLOG.md)

# Tests for what changes the repository

gud's tests cover its keys, its text fields, how text is cut, and stopping a fetch. Nothing
tests the code that writes to the repository, where a bug costs the user their work:

- `git::reword` and `rewrite_commit` rewrite every commit from the reworded one up to HEAD,
  from raw commit objects parsed by hand: parents mapped to the new commits, `gpgsig` and
  `gpgsig-sha256` dropped with their continuation lines, `encoding` dropped where the message
  is replaced, and HEAD moved by `update-ref` only if it's still where it was.
- `git::delete_branch` switches to the default branch to delete the current one, and back if
  git refuses; `default_branch` takes `origin/HEAD`, else `main`, else `master`.
- `git::branches` and `git::commits` parse `for-each-ref` and `log` output: the current and
  other-worktree markers, a remote branch hidden behind a local one of the same name,
  `origin/HEAD` left out.

What stands in the way: every function in `src/git.rs` runs git in the process's current
directory. There's one per process, and cargo runs a crate's tests on parallel threads, so
tests can't each change into a repository of their own. Give the functions the repository
instead, say a `Repo` holding its directory whose methods run `git -C <dir>`, which `main`
makes for `.`.

That runner is also the place for what `src/git.rs` repeats. Five places bail with git's
stderr the same way, `failure` does it again and is used once, `tag` again, and `run_delete`
and `reset` are one function with other arguments. A method that returns stdout or bails with
stderr, and one that returns `(ok, message)`, cover them all.

`reword` works today. A scratch test that changed into a repository with a signed commit and a
merge above the reworded one had five commits rewritten, the merge keeping both parents, the
signature gone, `git fsck` clean and the worktree untouched. The tests are to keep it so.
