[← Backlog](../BACKLOG.md)

# Keys with Ctrl or Alt held

Both event loops look at a key's letter and not at what's held with it, apart from Ctrl-C (and
Ctrl-P and Ctrl-N in the search). Tried with gud 0.1.10:

- **Ctrl-D in `gud branch` deletes the selected branch**, as `d` does. In a shell it means exit,
  in less and vim half a page down. `d` spares a branch that isn't merged, but Alt-Shift-D is `D`,
  which doesn't.
- **Ctrl-R in `gud log` soft-resets to the selected commit**, as `r` does, without asking. Elsewhere
  it means refresh. Ctrl-Y at the hard reset's prompt is a yes.

The text fields (`LineEditor` in `src/ui.rs`: the search and the tag's name) have the opposite
fault: they drop a character typed with AltGr on Windows, as crossterm reports AltGr there as
Ctrl and Alt together (`KeyModifiers::from` in its `src/event/sys/windows/parse.rs`). On a Slovak or
German keyboard that's `@`, on a Slovak one `#` too. Read in the source, not run on Windows.

## The fix

- In both loops, a letter with Ctrl or Alt does nothing, unless it's bound with it. Shift stays, as
  `D`, `R`, `T` and `G` come with it.
- In `LineEditor::handle`, the last arm takes a character `if ctrl == alt` instead of
  `if !ctrl && !alt`. In a scratch copy, a test with `#` and both modifiers failed before and passed
  after.

The loops read the terminal themselves, so no test can press a key. Take the step from a key to what
it does out of each loop, as a function from code and modifiers to an action, and test that Ctrl-D
and Ctrl-R come to nothing.
