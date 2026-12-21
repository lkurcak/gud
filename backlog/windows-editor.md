[← Backlog](../BACKLOG.md)

# The editor on Windows

`e` (edit a commit message) and `T` (annotated tag) in `gud log` open the git editor with
`git::edit_file` (`src/git.rs`). On Windows that runs `cmd /C <editor> "<file>"`, built with
`raw_arg`. git runs the same value through its own `sh`, as `sh -c '<editor> "$@"'`, and the
two part ways:

- An editor path in quotes, which is what the Git for Windows installer writes for the editor
  picked there: `"<path>\Code.exe" --wait`, and the same for Notepad++, Sublime Text and
  VSCodium (`installer/install.iss` in git-for-windows/build-extra). The command line after
  `/C` then holds four `"`, and cmd (`cmd /?`) strips the first and the last of them, which
  leaves `C:\Users\…\Microsoft VS Code\bin\code" --wait ".git/GUD_EDITMSG`: cmd tries to run
  `C:\Users\…\Microsoft`.
- No editor configured: git's default is `vim`, on git's own `PATH` (its `usr/bin`), not on
  cmd's when gud runs from PowerShell or cmd.
- A value in sh syntax, like `'C:/Program Files/…' -w`, which git takes and cmd doesn't.

Checked against cmd's documented quote rule and the installer's source, not run: there's no
Windows here. gud is on winget since 18 Dec, so Windows users have it now.

## The fix

Let git's shell run the editor, on every platform alike. A shell alias is run the way git runs
the editor, `sh -c '<alias> "$@"'`:

```sh
git -c "alias.gud-editor=!<editor>" gud-editor <absolute path of the file>
```

On Linux, with an editor at a path with a space in it, given in double quotes and followed by
`--wait`, the editor got `--wait` and the file. A shell alias runs from the top of the
worktree, so the path has to be absolute: from a subdirectory, `git rev-parse --git-path
GUD_EDITMSG` gives `../.git/GUD_EDITMSG`. Both `#[cfg]` branches of `edit_file` go.

While there: `tag` and `edit_message` in `src/log.rs` repeat the same fifteen lines. Each
writes a template under `.git`, hands the terminal to the editor, reads the file back, deletes
it, strips comments and gives up on an empty message. One helper, taking the file name and the
template and returning the cleaned message or why there's none, serves both.

A test can hold it on Windows too, since rust-ci tests there: `GIT_EDITOR` set to a script at
a path with a space, in double quotes with an option after it, which writes to the file it's
given.
