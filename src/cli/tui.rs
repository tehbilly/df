use std::{
    io,
    io::IsTerminal,
    path::Path,
};

use crossterm::{
    ExecutableCommand,
    terminal::{
        EnterAlternateScreen,
        LeaveAlternateScreen,
        disable_raw_mode,
        enable_raw_mode,
    },
};
use tracing::{
    debug,
    warn,
};

#[allow(unused)]
enum AltRawModeTarget {
    Stdout,
    Stderr,
}

/// RawMode guard for alt screen
pub(crate) struct AltRawMode {
    target: AltRawModeTarget,
}

impl AltRawMode {
    pub(crate) fn stdout() -> io::Result<Self> {
        enable_raw_mode()?;
        io::stdout().execute(EnterAlternateScreen)?;
        Ok(Self {
            target: AltRawModeTarget::Stdout,
        })
    }
}

impl Drop for AltRawMode {
    fn drop(&mut self) {
        match self.target {
            AltRawModeTarget::Stdout => {
                let _ = io::stdout().execute(LeaveAlternateScreen);
            },
            AltRawModeTarget::Stderr => {
                let _ = io::stderr().execute(LeaveAlternateScreen);
            },
        }
        let _ = disable_raw_mode();
    }
}

/// Ask the user to pick any number of items. `items` are `(label, initially_selected)` pairs.
///
/// Returns the labels of the selected items. Returns an empty list without prompting when not attached to a TTY or
/// when there is nothing to select, and an error if the user cancels.
pub(crate) fn multiselect<S: Into<String>>(title: S, items: &[(String, bool)]) -> crate::core::Result<Vec<String>> {
    if items.is_empty() {
        warn!("no items to select");
        return Ok(Vec::new());
    }

    let title = title.into();
    if !io::stdin().is_terminal() || !io::stdout().is_terminal() {
        debug!(title, "Not a TTY, skipping multiselect");
        return Ok(Vec::new());
    }

    let selected = dialoguer::MultiSelect::new()
        .with_prompt(&title)
        .items_checked(items.iter().map(|(label, checked)| (label.as_str(), *checked)))
        .interact_opt()?
        .ok_or_else(|| crate::error::Error::ErrorMessage("user canceled selection".into()))?;

    Ok(labels_at(items, &selected))
}

/// Map selected indices back to their labels, preserving index order.
fn labels_at(items: &[(String, bool)], indices: &[usize]) -> Vec<String> {
    indices
        .iter()
        .filter_map(|&i| items.get(i))
        .map(|(label, _)| label.clone())
        .collect()
}

/// Ask a yes/no question. Returns `false` without prompting when not attached to a TTY.
pub(crate) fn confirm<S: Into<String>>(prompt: S, default: bool) -> crate::core::Result<bool> {
    let prompt = prompt.into();
    if !io::stdin().is_terminal() || !io::stdout().is_terminal() {
        debug!(prompt, "Not a TTY, skipping confirmation");
        return Ok(false);
    }
    Ok(dialoguer::Confirm::new()
        .with_prompt(prompt)
        .default(default)
        .interact()?)
}

pub(crate) fn prompt<S: Into<String>>(prompt: S) -> crate::core::Result<String> {
    let prompt = prompt.into();
    let answer = dialoguer::Input::<String>::new()
        .allow_empty(true) // Will error on empty result otherwise
        .with_prompt(prompt)
        .interact_text()?;
    Ok(answer.trim().to_string())
}

pub(crate) fn path_rel_to<P: AsRef<Path>>(path: P, rel_to: P) -> String {
    let path = path.as_ref();
    let rel_to = rel_to.as_ref();
    if let Ok(rel_path) = path.strip_prefix(rel_to) {
        rel_path.display().to_string()
    } else {
        path.display().to_string()
    }
}

pub(crate) fn path_rel_to_home<P: AsRef<Path>>(path: P) -> String {
    let path = path.as_ref();
    if let Some(home_dir) = dir_spec::home()
        && let Ok(rel_path) = path.strip_prefix(home_dir)
    {
        format!("~/{}", rel_path.display())
    } else {
        path.to_string_lossy().to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn items() -> Vec<(String, bool)> {
        ["a", "b", "c"].iter().map(|s| (s.to_string(), false)).collect()
    }

    #[test]
    fn labels_at_maps_indices_to_labels() {
        assert_eq!(labels_at(&items(), &[0, 2]), vec!["a", "c"]);
        assert!(labels_at(&items(), &[]).is_empty());
    }

    #[test]
    fn labels_at_ignores_out_of_range_indices() {
        assert_eq!(labels_at(&items(), &[1, 9]), vec!["b"]);
    }

    #[test]
    fn multiselect_empty_items_returns_empty() {
        assert!(multiselect("title", &[]).unwrap().is_empty());
    }
}
