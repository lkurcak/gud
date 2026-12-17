# Privacy policy

Last updated December 17, 2026. This policy describes gud as it is in every release so far,
however it was installed.

gud collects nothing. It has no telemetry, analytics or crash reporting, and never will: no
version of gud reports how you use it, to its author or to anyone else. It has no accounts.
Everything it does happens on your computer, through your own `git`, except for the background
fetch from your repository's remotes described below.

## What gud reads

gud runs your `git` executable in the repository you start it in, and through it reads:

- the names of branches, tags and remote branches, and which branch is checked out where;
- commits: their hashes, messages, authors' and committers' names and email addresses, dates,
  which files they changed, and the full diff of one you open;
- git settings: `gud.autoFetch`, `gud.fetchInterval`, `core.commentChar`, `core.sshCommand`
  and your editor.

It shows these in your terminal and holds them only in memory, while it runs.

## What gud writes

gud keeps no files, logs, caches or settings of its own. It changes your repository only when
you ask it to, through git: switching to, creating or deleting a branch, creating a tag,
resetting, or rewording a commit message. While you write a commit or tag message in your
editor, gud keeps it in a file in the repository's `.git` directory (`GUD_EDITMSG` or
`GUD_TAG_EDITMSG`), and deletes the file when the editor closes.

## What goes over the network

gud itself makes no network connections, and none of its commands push.

While `gud branch` or `gud log` is open in a repository that has remotes, gud runs
`git fetch --all --quiet` in the background: once when it starts, then every 30 seconds. This
contacts each remote configured in the repository (`git remote -v` lists them), as running
`git fetch` yourself would. git sends what it sends on any fetch: your credentials for that
remote, if it needs them, and which commits you already have, so that only new ones are
downloaded. It downloads new commits, branches and tags, and uploads none of your commits or
files. What the remote's host keeps about the request is governed by its own privacy policy.

### Credentials

gud never asks for, reads or stores credentials. git gets them as it always does: from the
credential helper you've configured (such as Git Credential Manager), or from your ssh agent and
keys. A background fetch never prompts for anything. gud turns git's and ssh's prompts off for
it (`GIT_TERMINAL_PROMPT=0`, `GCM_INTERACTIVE=never`, and ssh's `BatchMode` unless you've set
your own ssh command), so a remote that would need you to type a password or passphrase fails
quietly and is tried again later.

### Turning the background fetch off

- `--no-fetch`, as in `gud log --no-fetch`, for one run;
- `git config gud.autoFetch false` for one repository, or
  `git config --global gud.autoFetch false` for all of them;
- `git config gud.fetchInterval <seconds>` to fetch less often, or `0` to fetch only once, at
  start.

## Your git setup

gud runs git with your configuration, so whatever you've set up for git runs for gud's git
commands too, as it would for your own: credential helpers, hooks (a `post-checkout` hook when
gud switches branches, for example), or a custom ssh command.

## Third parties

gud uses no third-party services and shares data with no one.

## Changes and questions

This policy lives in gud's repository, at
<https://github.com/lkurcak/gud/blob/main/PRIVACY.md>, and its history there shows every change.
If a release handles data in a new way, this file changes in that same release.

Questions go to <https://github.com/lkurcak/gud/issues>.
