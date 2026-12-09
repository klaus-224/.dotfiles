//! mnemonic: [G]it [W]orktree [S]witch
//! Pick a worktree of the current repository with fzf and print its path.
//! A program cannot change its parent shell's directory, so the `gws` zsh
//! function in `zsh/.zshrc.d/gws.zsh` runs this and changes into the path.

use std::path::Path;
use std::process::Command;

use clap::Parser;
use dotfiles_scripts::cleanup::{Worktree, parse_worktrees};
use dotfiles_scripts::{capture, die, filter, has_command, read};

/// Pick a git worktree with fzf and print its path.
#[derive(Parser)]
struct Cli {
    /// Start fzf with this query. A single match is picked without asking.
    query: Option<String>,
}

fn main() {
    let Cli { query } = Cli::parse();
    if !has_command("fzf") {
        die("gws: fzf is required");
    }

    let worktrees = parse_worktrees(&read(Command::new("git").args([
        "worktree",
        "list",
        "--porcelain",
    ])));
    let here = capture(Command::new("git").args(["rev-parse", "--show-toplevel"]))
        .map(|out| out.trim().to_owned());
    let home = std::env::var("HOME").ok();
    let lines = lines(&worktrees, here.as_deref(), home.as_deref());

    let preview = "git -C {1} log --color=always --oneline --graph -20 HEAD; \
                   echo; echo \"── \"{1}; git -C {1} status --short";
    let mut fzf = Command::new("fzf");
    fzf.args([
        "--height=60%",
        "--reverse",
        "--delimiter=\t",
        "--with-nth=2",
        "--select-1",
        "--exit-0",
        "--header=ENTER to switch, ESC to cancel. * is the current worktree",
        &format!("--preview={preview}"),
        "--preview-window=right:55%",
    ]);
    if let Some(query) = &query {
        fzf.arg(format!("--query={query}"));
    }

    // fzf exits non-zero on ESC or no match; exit quietly with its failure.
    let picked = filter(&mut fzf, &lines).unwrap_or_else(|| std::process::exit(1));
    let path = picked.split('\t').next().unwrap_or_default().trim();
    if path.is_empty() {
        std::process::exit(1);
    }
    println!("{path}");
}

/// One fzf line per worktree: the raw path, a tab, then what is shown.
fn lines(worktrees: &[Worktree], here: Option<&str>, home: Option<&str>) -> String {
    let width = worktrees
        .iter()
        .map(|wt| branch(wt).chars().count())
        .max()
        .unwrap_or(0);
    worktrees
        .iter()
        .map(|wt| {
            let current = here.is_some_and(|h| Path::new(h) == wt.path);
            let mark = if current { '*' } else { ' ' };
            let lock = if wt.locked { "  [locked]" } else { "" };
            format!(
                "{}\t{mark} {:width$}  {}{lock}\n",
                wt.path.display(),
                branch(wt),
                tilde(&wt.path, home),
            )
        })
        .collect()
}

fn branch(wt: &Worktree) -> &str {
    wt.branch.as_deref().unwrap_or("(detached)")
}

/// Show paths under `$HOME` as `~/...`.
fn tilde(path: &Path, home: Option<&str>) -> String {
    match home.and_then(|h| path.strip_prefix(h).ok()) {
        Some(rest) => format!("~/{}", rest.display()),
        None => path.display().to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cli_is_valid() {
        use clap::CommandFactory;
        Cli::command().debug_assert();
    }

    #[test]
    fn lines_mark_current_and_shorten_home() {
        let worktrees = [
            Worktree {
                path: "/Users/me/code/repo".into(),
                branch: Some("main".into()),
                locked: false,
            },
            Worktree {
                path: "/Users/me/code/repo-worktrees/feat-x".into(),
                branch: None,
                locked: true,
            },
        ];
        assert_eq!(
            lines(&worktrees, Some("/Users/me/code/repo"), Some("/Users/me")),
            "/Users/me/code/repo\t* main        ~/code/repo\n\
             /Users/me/code/repo-worktrees/feat-x\t  (detached)  ~/code/repo-worktrees/feat-x  [locked]\n"
        );
    }

    #[test]
    fn tilde_leaves_other_paths() {
        assert_eq!(tilde(Path::new("/opt/x"), Some("/Users/me")), "/opt/x");
        assert_eq!(tilde(Path::new("/opt/x"), None), "/opt/x");
    }
}
