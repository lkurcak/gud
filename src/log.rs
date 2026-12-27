use crate::fetch::Fetcher;
use crate::git::{self, Commit};
use crate::ui::{Input, LineEditor, is_chord, next_input, to_u16, truncate};
use anyhow::Result;
use crossterm::{
    cursor,
    event::{Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers},
    execute, queue,
    style::{Attribute, Color, Print, ResetColor, SetAttribute, SetForegroundColor},
    terminal::{self, ClearType, EnterAlternateScreen, LeaveAlternateScreen},
};
use std::fmt::Write as _;
use std::fs;
use std::io::{Write, stdout};

/// How many more commits to load each time the selection reaches the end of the list.
const PAGE: usize = 500;
/// Below this terminal width the preview pane is hidden.
const MIN_SPLIT_WIDTH: usize = 80;

/// Runs the UI on the alternate screen and restores the terminal even on early return or panic.
struct TerminalGuard;

impl TerminalGuard {
    fn new() -> Result<Self> {
        terminal::enable_raw_mode()?;
        execute!(stdout(), EnterAlternateScreen, cursor::Hide)?;
        Ok(Self)
    }
}

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        let _ = execute!(stdout(), cursor::Show, LeaveAlternateScreen);
        let _ = terminal::disable_raw_mode();
    }
}

/// Temporarily hands the terminal back, e.g. to an editor or pager.
fn suspended<T>(f: impl FnOnce() -> T) -> Result<T> {
    execute!(stdout(), cursor::Show, LeaveAlternateScreen)?;
    terminal::disable_raw_mode()?;
    let result = f();
    terminal::enable_raw_mode()?;
    execute!(
        stdout(),
        EnterAlternateScreen,
        cursor::Hide,
        terminal::Clear(ClearType::All)
    )?;
    Ok(result)
}

struct Preview {
    hash: String,
    width: usize,
    lines: Vec<String>,
}

struct State {
    commits: Vec<Commit>,
    limit: usize,
    selected: usize,
    offset: usize,
    message: Option<(bool, String)>,
    /// Commit awaiting confirmation of a hard reset. Not its row, which a reload can move.
    confirm_hard_reset: Option<Commit>,
    preview: Option<Preview>,
    /// Commit being tagged, the tag name typed so far, and whether the tag is annotated.
    tag_input: Option<(Commit, LineEditor, bool)>,
    fetcher: Option<Fetcher>,
}

impl State {
    const fn new(commits: Vec<Commit>, fetcher: Option<Fetcher>) -> Self {
        Self {
            commits,
            limit: PAGE,
            selected: 0,
            offset: 0,
            message: None,
            confirm_hard_reset: None,
            preview: None,
            tag_input: None,
            fetcher,
        }
    }

    fn reload(&mut self) -> Result<()> {
        self.set_commits(git::commits(self.limit)?);
        Ok(())
    }

    /// Replaces the list, keeping the same commit selected if it is still there.
    fn set_commits(&mut self, commits: Vec<Commit>) {
        if let Some(current) = self.current()
            && let Some(i) = commits.iter().position(|c| c.hash == current.hash)
        {
            self.selected = i;
        }
        self.selected = self.selected.min(commits.len().saturating_sub(1));
        self.commits = commits;
    }

    fn select(&mut self, mut index: usize) -> Result<()> {
        // Load more history once the selection hits the end of what is loaded.
        if index + 1 >= self.commits.len() && self.commits.len() == self.limit {
            self.limit += PAGE;
            // Commits made elsewhere move the rows, the selected one's too.
            let ahead = index.saturating_sub(self.selected);
            self.reload()?;
            index = self.selected + ahead;
        }
        self.selected = index.min(self.commits.len().saturating_sub(1));
        Ok(())
    }

    fn current(&self) -> Option<&Commit> {
        self.commits.get(self.selected)
    }
}

pub fn run(fetch: bool) -> Result<i32> {
    let commits = match git::commits(PAGE) {
        Ok(c) if !c.is_empty() => c,
        _ => {
            eprintln!("No commits.");
            return Ok(1);
        }
    };
    let mut state = State::new(commits, Fetcher::start(fetch));

    let _guard = TerminalGuard::new()?;
    event_loop(&mut state)?;
    Ok(0)
}

/// What a key does in the list of commits.
#[derive(Debug, PartialEq, Eq)]
enum Action {
    Quit,
    Up,
    Down,
    PageUp,
    PageDown,
    First,
    Last,
    Show,
    EditMessage,
    Tag { annotated: bool },
    SoftReset,
    HardReset,
}

const fn action(code: KeyCode, modifiers: KeyModifiers) -> Option<Action> {
    Some(match code {
        KeyCode::Char(_) if is_chord(modifiers) => return None,
        KeyCode::Char('q') | KeyCode::Esc => Action::Quit,
        KeyCode::Up | KeyCode::Char('k') => Action::Up,
        KeyCode::Down | KeyCode::Char('j') => Action::Down,
        KeyCode::PageUp => Action::PageUp,
        KeyCode::PageDown => Action::PageDown,
        KeyCode::Home | KeyCode::Char('g') => Action::First,
        KeyCode::End | KeyCode::Char('G') => Action::Last,
        KeyCode::Enter => Action::Show,
        KeyCode::Char('e') => Action::EditMessage,
        KeyCode::Char('t') => Action::Tag { annotated: false },
        KeyCode::Char('T') => Action::Tag { annotated: true },
        KeyCode::Char('r') => Action::SoftReset,
        KeyCode::Char('R') => Action::HardReset,
        _ => return None,
    })
}

/// Whether a key at the hard reset's prompt is a yes.
const fn confirms(code: KeyCode, modifiers: KeyModifiers) -> bool {
    matches!(code, KeyCode::Char('y' | 'Y')) && !is_chord(modifiers)
}

fn event_loop(state: &mut State) -> Result<()> {
    loop {
        draw(state)?;
        let (code, modifiers) = match next_input(state.fetcher.as_ref())? {
            Input::Event(Event::Key(KeyEvent {
                code,
                modifiers,
                kind: KeyEventKind::Press,
                ..
            })) => (code, modifiers),
            Input::Event(Event::Resize(..)) => {
                execute!(stdout(), terminal::Clear(ClearType::All))?;
                continue;
            }
            // Refresh ref decorations such as `origin/main`.
            Input::Fetched => {
                state.reload()?;
                continue;
            }
            Input::Event(_) => continue,
        };
        if code == KeyCode::Char('c') && modifiers.contains(KeyModifiers::CONTROL) {
            return Ok(());
        }

        if let Some(commit) = state.confirm_hard_reset.take() {
            if confirms(code, modifiers) {
                reset(state, &commit, true)?;
            } else {
                state.message = Some((false, "Hard reset cancelled.".to_string()));
            }
            continue;
        }

        if let Some((commit, mut name, annotated)) = state.tag_input.take() {
            match code {
                KeyCode::Esc => {
                    state.message = Some((false, "Tag cancelled.".to_string()));
                }
                KeyCode::Enter => tag(state, &commit, name.text().trim(), annotated)?,
                _ => {
                    name.handle(code, modifiers);
                    state.tag_input = Some((commit, name, annotated));
                }
            }
            continue;
        }

        let Some(action) = action(code, modifiers) else {
            continue;
        };
        let page = page_size();
        match action {
            Action::Quit => return Ok(()),
            Action::Up => state.select(state.selected.saturating_sub(1))?,
            Action::Down => state.select(state.selected + 1)?,
            Action::PageUp => state.select(state.selected.saturating_sub(page))?,
            Action::PageDown => state.select(state.selected + page)?,
            Action::First => state.select(0)?,
            Action::Last => state.select(state.commits.len() - 1)?,
            Action::Show => {
                if let Some(c) = state.current() {
                    let hash = c.hash.clone();
                    suspended(|| git::show(&hash))??;
                }
            }
            Action::EditMessage => edit_message(state)?,
            Action::SoftReset => {
                if let Some(c) = state.current().cloned() {
                    reset(state, &c, false)?;
                }
            }
            Action::Tag { annotated } => {
                if let Some(c) = state.current().cloned() {
                    state.message = None;
                    state.tag_input = Some((c, LineEditor::default(), annotated));
                }
            }
            Action::HardReset => {
                if let Some(c) = state.current().cloned() {
                    state.message = Some((
                        false,
                        format!(
                            "Hard reset to {}? Uncommitted changes will be lost. [y/N]",
                            c.short
                        ),
                    ));
                    state.confirm_hard_reset = Some(c);
                }
            }
        }
    }
}

fn page_size() -> usize {
    terminal::size().map_or(10, |(_, h)| (h as usize).saturating_sub(3).max(1))
}

fn reset(state: &mut State, commit: &Commit, hard: bool) -> Result<()> {
    let short = &commit.short;
    let (ok, output) = git::reset(&commit.hash, hard)?;
    let kind = if hard { "Hard" } else { "Soft" };
    state.message = Some(if ok {
        let details = output.lines().next().unwrap_or("");
        let summary = format!("{kind} reset to {short}.");
        (
            true,
            if details.is_empty() {
                summary
            } else {
                format!("{summary} {details}")
            },
        )
    } else {
        (false, output)
    });
    state.reload()?;
    if ok {
        state.selected = 0;
        state.offset = 0;
    }
    Ok(())
}

fn tag(state: &mut State, commit: &Commit, name: &str, annotated: bool) -> Result<()> {
    if name.is_empty() {
        state.message = Some((false, "Empty tag name; aborted.".to_string()));
        return Ok(());
    }
    let (hash, short) = (&commit.hash, &commit.short);
    let (ok, output) = if annotated {
        let comment = git::comment_char();
        let path = git::git_path("GUD_TAG_EDITMSG")?;
        fs::write(
            &path,
            format!(
                "\n{comment} Write a message for tag {name} on {short}.\n\
                 {comment} Lines starting with '{comment}' will be ignored, \
                 and an empty message aborts.\n"
            ),
        )?;
        let edited = suspended(|| git::edit_file(&path))?;
        let text = fs::read_to_string(&path);
        let _ = fs::remove_file(&path);
        if !edited? {
            state.message = Some((false, "Editor failed; no tag created.".to_string()));
            return Ok(());
        }
        let message = git::stripspace(&text?)?;
        if message.trim().is_empty() {
            state.message = Some((false, "Empty message; aborted.".to_string()));
            return Ok(());
        }
        // Write the cleaned message back so git does not re-interpret comments.
        fs::write(&path, message)?;
        let result = git::tag(name, hash, Some(&path));
        let _ = fs::remove_file(&path);
        result?
    } else {
        git::tag(name, hash, None)?
    };
    state.message = Some(if ok {
        let kind = if annotated { "annotated tag" } else { "tag" };
        (true, format!("Created {kind} {name} on {short}."))
    } else {
        (false, output)
    });
    state.reload()
}

fn edit_message(state: &mut State) -> Result<()> {
    let Some(c) = state.current() else {
        return Ok(());
    };
    let (hash, short) = (c.hash.clone(), c.short.clone());
    let original = git::message(&hash)?;
    let comment = git::comment_char();
    let path = git::git_path("GUD_EDITMSG")?;
    fs::write(
        &path,
        format!(
            "{}\n\n{comment} Editing the message of {short}.\n\
             {comment} Lines starting with '{comment}' will be ignored, \
             and an empty message aborts.\n",
            original.trim_end()
        ),
    )?;

    let edited = suspended(|| git::edit_file(&path))?;
    let text = fs::read_to_string(&path);
    let _ = fs::remove_file(&path);
    if !edited? {
        state.message = Some((false, "Editor failed; message unchanged.".to_string()));
        return Ok(());
    }

    let new = git::stripspace(&text?)?;
    state.message = Some(if new.trim().is_empty() {
        (false, "Empty message; aborted.".to_string())
    } else if new == git::stripspace(&original)? {
        (true, "Message unchanged.".to_string())
    } else {
        match git::reword(&hash, &new) {
            Ok((new_hash, count)) => {
                let mut msg = format!("Reworded {short} → {}.", &new_hash[..short.len()]);
                if count > 1 {
                    let _ = write!(msg, " Rewrote {count} commits.");
                }
                // The selected commit is the reworded one now.
                if let Some(c) = state.commits.get_mut(state.selected) {
                    c.hash = new_hash;
                }
                (true, msg)
            }
            Err(e) => (false, format!("Reword failed: {e}")),
        }
    });
    state.reload()
}

fn draw(state: &mut State) -> Result<()> {
    let (width, height) = match terminal::size()? {
        (0, _) | (_, 0) => (80, 24),
        (w, h) => (w as usize, h as usize),
    };
    let footer_lines = if state.message.is_some() || state.tag_input.is_some() {
        2
    } else {
        1
    };
    let body_height = height.saturating_sub(footer_lines).max(1);
    let list_height = state.commits.len().min(body_height);

    if state.selected < state.offset {
        state.offset = state.selected;
    } else if state.selected >= state.offset + list_height {
        state.offset = state.selected + 1 - list_height;
    }

    let (list_width, preview_width) = if width >= MIN_SPLIT_WIDTH {
        let list = width / 2;
        (list, width - list - 2)
    } else {
        (width, 0)
    };
    if preview_width > 0 {
        update_preview(state, preview_width);
    }

    let mut out = stdout();
    for row in 0..body_height {
        queue!(out, cursor::MoveTo(0, to_u16(row)))?;
        let index = state.offset + row;
        if let Some(c) = state.commits.get(index) {
            draw_commit(&mut out, c, index == state.selected, list_width)?;
        } else {
            queue!(out, Print(" ".repeat(list_width)))?;
        }
        if preview_width > 0 {
            queue!(
                out,
                SetForegroundColor(Color::DarkGrey),
                Print("│ "),
                ResetColor
            )?;
            let line = state
                .preview
                .as_ref()
                .and_then(|p| p.lines.get(row))
                .map_or("", String::as_str);
            let color = if row == 0 { Some(Color::Yellow) } else { None };
            print_span(&mut out, color, line, preview_width)?;
        }
        queue!(out, terminal::Clear(ClearType::UntilNewLine))?;
    }

    let mut row = body_height;
    if let Some((_, name, annotated)) = &state.tag_input {
        let kind = if *annotated { "Annotated tag" } else { "Tag" };
        let (before, at, after) = name.split_at_cursor();
        queue!(out, cursor::MoveTo(0, to_u16(row)))?;
        // Print up to `width` chars: the prompt, then the cursor in reverse video, then the rest.
        let head = truncate(&format!("{kind} name: {before}"), width);
        let mut used = head.chars().count();
        queue!(out, SetForegroundColor(Color::Yellow), Print(head))?;
        if used < width {
            queue!(
                out,
                SetAttribute(Attribute::Reverse),
                Print(at.unwrap_or(' ')),
                SetAttribute(Attribute::Reset),
                SetForegroundColor(Color::Yellow),
            )?;
            used += 1;
        }
        let tail = truncate(
            &format!("{after}  (enter to continue, esc to cancel)"),
            width - used,
        );
        queue!(out, Print(tail), ResetColor)?;
        queue!(out, terminal::Clear(ClearType::UntilNewLine))?;
        row += 1;
    } else if let Some((ok, msg)) = &state.message {
        let color = if state.confirm_hard_reset.is_some() {
            Color::Yellow
        } else if *ok {
            Color::Green
        } else {
            Color::Red
        };
        let msg = msg.lines().next().unwrap_or("");
        queue!(out, cursor::MoveTo(0, to_u16(row)))?;
        print_span(&mut out, Some(color), msg, width)?;
        queue!(out, terminal::Clear(ClearType::UntilNewLine))?;
        row += 1;
    }
    queue!(out, cursor::MoveTo(0, to_u16(row)))?;
    print_span(
        &mut out,
        Some(Color::DarkGrey),
        "↑/k ↓/j move · enter show · e edit message · t/T tag/annotated tag · r soft reset · R hard reset · q quit",
        width,
    )?;
    queue!(out, terminal::Clear(ClearType::UntilNewLine))?;
    out.flush()?;
    Ok(())
}

fn update_preview(state: &mut State, width: usize) {
    let Some(c) = state.current() else {
        state.preview = None;
        return;
    };
    if state
        .preview
        .as_ref()
        .is_some_and(|p| p.hash == c.hash && p.width == width)
    {
        return;
    }
    let text = git::preview(&c.hash, width).unwrap_or_else(|e| e.to_string());
    state.preview = Some(Preview {
        hash: c.hash.clone(),
        width,
        lines: text
            .lines()
            .map(|l| l.replace('\t', "    ").replace('\r', ""))
            .collect(),
    });
}

fn draw_commit(out: &mut impl Write, c: &Commit, selected: bool, width: usize) -> Result<()> {
    let refs = if c.refs.is_empty() {
        String::new()
    } else {
        format!("({}) ", c.refs)
    };
    if selected {
        let line = format!("> {} {refs}{}", c.short, c.subject);
        queue!(
            out,
            SetForegroundColor(Color::Cyan),
            SetAttribute(Attribute::Reverse),
        )?;
        print_span(out, None, &line, width)?;
        queue!(out, SetAttribute(Attribute::Reset), ResetColor)?;
        return Ok(());
    }
    let spans = [
        (None, "  "),
        (Some(Color::Yellow), c.short.as_str()),
        (None, " "),
        (Some(Color::Green), refs.as_str()),
        (None, c.subject.as_str()),
    ];
    let mut left = width;
    for (color, text) in spans {
        let text = truncate(text, left);
        left -= text.chars().count();
        if let Some(color) = color {
            queue!(out, SetForegroundColor(color), Print(text), ResetColor)?;
        } else {
            queue!(out, Print(text))?;
        }
    }
    queue!(out, Print(" ".repeat(left)))?;
    Ok(())
}

/// Prints `text` clipped and padded to exactly `width` columns.
fn print_span(out: &mut impl Write, color: Option<Color>, text: &str, width: usize) -> Result<()> {
    let text = truncate(text, width);
    let pad = width - text.chars().count();
    if let Some(color) = color {
        queue!(out, SetForegroundColor(color), Print(text), ResetColor)?;
    } else {
        queue!(out, Print(text))?;
    }
    queue!(out, Print(" ".repeat(pad)))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn commits(hashes: &[&str]) -> Vec<Commit> {
        let commit = |hash: &&str| Commit {
            hash: (*hash).to_string(),
            short: (*hash).to_string(),
            refs: String::new(),
            subject: String::new(),
        };
        hashes.iter().map(commit).collect()
    }

    #[test]
    fn a_reload_keeps_the_commit_selected_not_its_row() {
        let mut state = State::new(commits(&["c", "b", "a"]), None);
        state.selected = 1;
        state.set_commits(commits(&["e", "d", "c", "b", "a"]));
        assert_eq!(state.current().unwrap().hash, "b");
        // Gone, as after a reset elsewhere: the row stays, within the list.
        state.set_commits(commits(&["a"]));
        assert_eq!(state.current().unwrap().hash, "a");
    }

    #[test]
    fn a_letter_with_ctrl_or_alt_is_not_the_letter() {
        let (ctrl, alt) = (KeyModifiers::CONTROL, KeyModifiers::ALT);
        for c in "qkjgGetTrR".chars() {
            let key = KeyCode::Char(c);
            assert!(action(key, KeyModifiers::NONE).is_some(), "{c}");
            for modifiers in [ctrl, alt, ctrl | alt, alt | KeyModifiers::SHIFT] {
                assert_eq!(action(key, modifiers), None, "{modifiers:?} {c}");
            }
        }
        let key = KeyCode::Char('R');
        assert_eq!(action(key, KeyModifiers::SHIFT), Some(Action::HardReset));
        assert!(confirms(KeyCode::Char('y'), KeyModifiers::NONE));
        assert!(confirms(KeyCode::Char('Y'), KeyModifiers::SHIFT));
        assert!(!confirms(KeyCode::Char('y'), ctrl));
    }
}
