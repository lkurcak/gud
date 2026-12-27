[← Backlog](../BACKLOG.md)

# The background fetch breaks a `git pull`

`gud branch` starts a fetch, you pick `main`, gud exits, and the fetch goes on without it. A
`git pull` then, while it's still running, stops with:

```
error: cannot lock ref 'refs/remotes/origin/main': is at d0b85a1 but expected 5923805
```

Both fetches read the old `origin/main`, and the second to write finds it moved. The next pull works.
Tried with a new commit on the remote and 0.4 s of delay on each of its replies: all six pulls
that began within about 0.6 s of gud's start failed, and all six from 0.8 s on worked. A slow remote,
several of them (`--all` takes them one by one) or a big fetch makes that time longer.

## The fix

Stop the fetch when gud is done, before `git::switch` runs, so that nothing of gud's is left behind.

- `Fetcher` keeps the running child, and stops it when dropped. `branch::run` holds its `State` till
  after the switch, so it has to drop the `Fetcher` first.
- `Child::kill` isn't enough: with two remotes, `git fetch --all` runs a `git fetch` for each, and
  that one and its transport lived on. It's also SIGKILL, which gives git no chance to remove its
  lock files.
- On Unix, start the fetch in a process group of its own (`CommandExt::process_group(0)`) and send
  SIGTERM to the group. Tried at 0.2, 0.6 and 1 s into a fetch of two remotes: nothing was left
  running, and no `.lock` file. `rustix`, which crossterm brings, has `kill_process_group` behind its
  `process` feature, so `unsafe_code = "deny"` can stay.
- Windows has no such signal. Leave the fetch running there, rather than risk a lock file left
  behind.

A pull in another terminal can still meet the fetch of a gud that's open, as any two fetches can.
