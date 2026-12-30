//! `roadie tasks`: the checklist of one issue, with the acceptance criteria
//! `feature_list.json` holds for it.
use std::collections::HashSet;
use std::io::{IsTerminal, Write};
use std::path::Path;
use std::time::{Duration, Instant};

use anyhow::Result;
use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use crossterm::{cursor, execute, terminal};

use crate::backend::GhBackend;

const REFRESH: Duration = Duration::from_secs(30);

#[derive(Debug, Default, PartialEq)]
pub struct Options {
    pub repo: Option<String>,
    pub number: Option<u64>,
    pub watch: bool,
}

impl Options {
    /// The error is the argument that does not fit.
    pub fn parse(args: impl Iterator<Item = String>) -> std::result::Result<Self, String> {
        let mut o = Self::default();
        for arg in args {
            if arg == "-w" || arg == "--watch" {
                o.watch = true;
            } else if arg.starts_with('-') {
                return Err(arg);
            } else if let Ok(n) = arg.parse() {
                if o.number.replace(n).is_some() {
                    return Err(arg);
                }
            } else if o.repo.replace(arg.clone()).is_some() {
                return Err(arg);
            }
        }
        Ok(o)
    }
}

pub struct Checklist {
    number: u64,
    title: String,
    /// `(checked, text)` per `- [ ]` line of the body.
    tasks: Vec<(bool, String)>,
}

impl Checklist {
    pub fn new(number: u64, title: &str, body: &str) -> Self {
        let title = title
            .strip_prefix("[roadmap]")
            .unwrap_or(title)
            .trim_start();
        let tasks = body.lines().filter_map(task_line).collect();
        Self {
            number,
            title: title.to_string(),
            tasks,
        }
    }
}

fn task_line(line: &str) -> Option<(bool, String)> {
    let rest = line.trim_start().strip_prefix("- [")?;
    let mut chars = rest.chars();
    let checked = match chars.next()? {
        ' ' => false,
        'x' | 'X' => true,
        _ => return None,
    };
    let text = chars.as_str().strip_prefix(']')?;
    Some((checked, clean(text)))
}

fn clean(text: &str) -> String {
    text.replace('`', "").trim().to_string()
}

#[derive(Debug, Default)]
pub struct Criteria {
    by_task: Vec<(String, String)>,
    general: Vec<String>,
    error: Option<String>,
}

impl Criteria {
    /// Criteria of issue `number` in `<dir>/feature_list.json`; empty when the
    /// file does not exist.
    pub fn load(dir: &Path, number: u64) -> Self {
        let mut out = Self::default();
        let Ok(text) = std::fs::read_to_string(dir.join("feature_list.json")) else {
            return out;
        };
        let json: serde_json::Value = match serde_json::from_str(&text) {
            Ok(json) => json,
            Err(err) => {
                out.error = Some(format!("feature_list.json: {err}"));
                return out;
            }
        };
        let features = json["features"].as_array().into_iter().flatten();
        for feature in features.filter(|f| f["issue"].as_u64() == Some(number)) {
            let all: Vec<String> = feature["acceptance"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|c| c.as_str().map(clean))
                .collect();
            let mut tied = HashSet::new();
            let map = feature["task_acceptance"].as_object().into_iter().flatten();
            for (task, positions) in map {
                for n in positions.as_array().into_iter().flatten() {
                    let Some(i) = n.as_u64().and_then(|n| n.checked_sub(1)) else {
                        continue;
                    };
                    if let Some(c) = all.get(i as usize) {
                        tied.insert(i as usize);
                        out.by_task.push((clean(task), c.clone()));
                    }
                }
            }
            let rest = all.into_iter().enumerate();
            out.general
                .extend(rest.filter(|(i, _)| !tied.contains(i)).map(|(_, c)| c));
        }
        out
    }

    fn lines(&self, task: Option<&str>, width: usize, out: &mut Vec<String>) {
        let own: Vec<&String> = self
            .by_task
            .iter()
            .filter(|(t, _)| Some(t.as_str()) == task)
            .map(|(_, c)| c)
            .collect();
        for c in &own {
            wrap(c, "   • ", "     ", "", width.saturating_sub(5), out);
        }
        if !self.general.is_empty() {
            out.push("   \x1b[2mGeneral criteria:\x1b[0m".into());
        }
        for c in &self.general {
            wrap(c, "   • ", "     ", "", width.saturating_sub(5), out);
        }
        if own.is_empty() && self.general.is_empty() {
            let why = self.error.as_deref();
            let why = why.unwrap_or("No criteria in feature_list.json");
            out.push(format!("   \x1b[2m{why}\x1b[0m"));
        }
    }
}

/// Word wrap: `first` precedes the first line and `rest` the others.
fn wrap(text: &str, first: &str, rest: &str, color: &str, room: usize, out: &mut Vec<String>) {
    let (mut prefix, mut line) = (first, String::new());
    for word in text.split_whitespace() {
        if !line.is_empty() && line.chars().count() + word.chars().count() + 1 > room {
            out.push(format!("{prefix}{color}{line}\x1b[0m"));
            (prefix, line) = (rest, String::new());
        }
        if !line.is_empty() {
            line.push(' ');
        }
        line.push_str(word);
    }
    out.push(format!("{prefix}{color}{line}\x1b[0m"));
}

/// `focus` is the highlighted task (1-based, 0: none). `open` holds the
/// criteria to show under it, or alone when the issue has no checklist.
pub fn render(list: &Checklist, width: usize, focus: usize, open: Option<&Criteria>) -> String {
    let room = width.saturating_sub(6);
    let mut out = Vec::new();
    let title = format!("#{} {}", list.number, list.title);
    wrap(&title, "", "", "\x1b[1;33m", room, &mut out);
    let done = list.tasks.iter().filter(|(checked, _)| *checked).count();
    out.push(format!("\x1b[2m{done}/{} done\x1b[0m", list.tasks.len()));
    for (i, (checked, text)) in list.tasks.iter().enumerate() {
        out.push(String::new());
        let style = match focus {
            0 if *checked => "\x1b[2m",
            0 => "",
            f if f == i + 1 => "\x1b[1;4m",
            _ => "\x1b[2m",
        };
        let mark = if *checked {
            "\x1b[32m✔\x1b[0m  "
        } else {
            "\x1b[33m☐\x1b[0m  "
        };
        wrap(text, mark, "   ", style, room, &mut out);
        if let Some(criteria) = open.filter(|_| focus == i + 1) {
            criteria.lines(Some(text), width.saturating_sub(3), &mut out);
        }
    }
    if let Some(criteria) = open.filter(|_| list.tasks.is_empty()) {
        out.push(String::new());
        criteria.lines(None, width.saturating_sub(3), &mut out);
    }
    out.join("\n")
}

fn width() -> usize {
    std::env::var("COLUMNS")
        .ok()
        .and_then(|c| c.parse().ok())
        .or_else(|| terminal::size().ok().map(|(w, _)| usize::from(w)))
        .unwrap_or(40)
}

pub fn run(backend: &GhBackend, options: &Options) -> Result<()> {
    let dir = backend.repo_dir(options.repo.as_deref(), &std::env::current_dir()?)?;
    if options.watch {
        return watch(backend, &dir, options.number);
    }
    match backend.task_issue(&dir, options.number)? {
        Some((n, title, body)) => {
            println!(
                "{}",
                render(&Checklist::new(n, &title, &body), width(), 0, None)
            )
        }
        None => println!("No issue in working"),
    }
    Ok(())
}

#[derive(Debug, Default, PartialEq)]
struct View {
    focus: usize,
    open: bool,
}

impl View {
    fn key(&mut self, key: KeyCode, total: usize) {
        match key {
            KeyCode::Char('j') | KeyCode::Down => self.focus = (self.focus + 1).min(total),
            KeyCode::Char('k') | KeyCode::Up if self.focus > 1 => self.focus -= 1,
            KeyCode::Char(c @ '0'..='9') => {
                let n = c as usize - '0' as usize;
                if n <= total {
                    self.focus = n;
                }
                self.open &= self.focus > 0;
            }
            KeyCode::Esc => *self = Self::default(),
            KeyCode::Enter if self.focus > 0 || total == 0 => self.open = !self.open,
            _ => {}
        }
    }
}

/// Restores the terminal however the watch loop ends.
struct Screen {
    keys: bool,
}

impl Screen {
    fn open() -> Result<Self> {
        let keys = std::io::stdin().is_terminal();
        if keys {
            terminal::enable_raw_mode()?;
        }
        execute!(std::io::stdout(), cursor::Hide)?;
        Ok(Self { keys })
    }

    fn draw(&self, text: &str) -> Result<()> {
        let mut out = std::io::stdout();
        // Raw mode does not turn `\n` into a carriage return.
        let text = text.replace('\n', "\r\n");
        write!(out, "\x1b[H\x1b[2J{text}\r\n")?;
        out.flush()?;
        Ok(())
    }
}

impl Drop for Screen {
    fn drop(&mut self) {
        if self.keys {
            let _ = terminal::disable_raw_mode();
        }
        let _ = execute!(std::io::stdout(), cursor::Show);
    }
}

fn watch(backend: &GhBackend, dir: &Path, number: Option<u64>) -> Result<()> {
    let screen = Screen::open()?;
    screen.draw("Loading...")?;
    let mut list: Option<Checklist> = None;
    let mut message = String::new();
    let mut view = View::default();
    let mut last = String::new();
    let mut next = Instant::now();
    loop {
        if Instant::now() >= next {
            match backend.task_issue(dir, number) {
                Ok(Some((n, title, body))) => {
                    // Another issue: the old focus no longer applies.
                    if list.as_ref().is_some_and(|l| l.number != n) {
                        view = View::default();
                    }
                    let fresh = Checklist::new(n, &title, &body);
                    view.focus = view.focus.min(fresh.tasks.len());
                    list = Some(fresh);
                }
                Ok(None) => {
                    list = None;
                    message = "No issue in working".into();
                }
                // A failed refresh keeps what is already on screen.
                Err(err) => message = format!("{err:#}"),
            }
            next = Instant::now() + REFRESH;
        }
        let text = match &list {
            Some(list) => {
                let criteria = view.open.then(|| Criteria::load(dir, list.number));
                render(list, width(), view.focus, criteria.as_ref())
            }
            None => message.clone(),
        };
        if text != last {
            screen.draw(&text)?;
            last = text;
        }
        let wait = next.saturating_duration_since(Instant::now());
        if !screen.keys {
            std::thread::sleep(wait);
        } else if event::poll(wait)? {
            // Other events, such as a resize, only redraw.
            if let Event::Key(key) = event::read()? {
                if key.kind == KeyEventKind::Release {
                    continue;
                }
                let ctrl_c =
                    key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL);
                if ctrl_c || key.code == KeyCode::Char('q') {
                    return Ok(());
                }
                let total = list.as_ref().map_or(0, |l| l.tasks.len());
                view.key(key.code, total);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_move_the_focus_and_open_criteria() {
        let mut v = View::default();
        v.key(KeyCode::Enter, 3);
        assert_eq!(v, View::default(), "nothing focused");
        for key in [KeyCode::Char('j'), KeyCode::Down, KeyCode::Enter] {
            v.key(key, 3);
        }
        assert_eq!(
            v,
            View {
                focus: 2,
                open: true
            }
        );
        v.key(KeyCode::Char('9'), 3);
        assert_eq!(v.focus, 2, "out of range");
        v.key(KeyCode::Char('k'), 3);
        v.key(KeyCode::Char('k'), 3);
        assert_eq!(v.focus, 1);
        v.key(KeyCode::Char('0'), 3);
        assert_eq!(v, View::default());
        v.key(KeyCode::Enter, 0);
        assert!(v.open, "an issue without tasks shows its criteria");
    }
}
