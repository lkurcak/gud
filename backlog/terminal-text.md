[← Backlog](../BACKLOG.md)

# What a commit's text does to the terminal

`gud log` prints subjects, messages and authors as git gives them, and measures them in
`char`s. Both go through `truncate` in `src/ui.rs`, so both are fixed there.

- **Escape sequences reach the terminal.** Anyone whose commit you've pulled can put them in its
  message. Tried with a commit of my own: a `\033]0;…\007` in the subject set the window's title
  as the list was drawn, `\033[2J` wiped the rows above it, and `\033]52;c;…\007` in the body,
  which writes to the clipboard in terminals that allow it, was sent as soon as the commit was
  selected. `git log` shows them as text, through less. `update_preview` replaces only tabs
  and `\r`.
- **Wide characters break the columns.** A Japanese subject or an emoji takes two columns a
  character. A long Japanese one ran over the divider and pushed the end of the preview's line
  out of the window. Branch names are cut the same way.
- **A search longer than the window** isn't cut at all in `gud branch`. In 30 columns, each key
  past the edge wrapped the line and left a copy of it behind, as `draw` counts it as one row.
  `gud log`'s tag prompt does cut its line.

## The fix

Have `truncate` drop control characters and count columns, with the `unicode-width` crate (new
here, and it has no dependencies of its own): its `width()` is `None` for a control character
and 2 for a wide one. Return the width with the text, as the callers that pad
(`print_span`, `draw_commit`, the tag prompt) now count `char`s again. The search line then goes
through it too.

Tests: an escape sequence, a wide character that would straddle the edge, and a tab.
