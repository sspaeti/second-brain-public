//! Removes links to private hosts (self-hosted services) from published notes.
//!
//! The hosts live in the gitignored `.private-hosts` at the repo root, one per
//! line, so this public code never names them. Subdomains are included.
//! `utils/check-private-hosts.sh` blocks the upload if one slips through.

use regex::{Captures, Regex};
use std::env;
use std::fs;
use std::path::Path;
use std::sync::OnceLock;

struct Stripper {
    link: Regex,
    bare: Regex,
}

impl Stripper {
    fn new(config: &str) -> Option<Self> {
        let hosts: Vec<String> = config
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty() && !l.starts_with('#'))
            .map(regex::escape)
            .collect();
        if hosts.is_empty() {
            return None;
        }
        let url = format!(
            r#"\b(?:[a-z][a-z0-9+.-]*://)?(?:[^\s/@()\[\]<>"']+@)?(?:[a-z0-9-]+\.)*(?:{})\b(?::\d+)?(?:[/:?#][^\s()\[\]<>"'`|]*)?"#,
            hosts.join("|")
        );
        Some(Stripper {
            link: Regex::new(&format!(
                r#"(?i)!?\[([^\]]*)\]\(\s*<?{url}>?(?:\s+"[^"]*")?\s*\)"#
            ))
            .unwrap(),
            bare: Regex::new(&format!(r"(?i)<{url}>|{url}")).unwrap(),
        })
    }

    /// `[text](private url)` becomes `[text](#private)`, which render-link.html
    /// shows as an unclickable link; a bare private URL is removed.
    fn strip(&self, text: &str) -> String {
        let unlinked = self.link.replace_all(text, |c: &Captures| {
            let label = self.bare.replace_all(&c[1], "");
            if label.trim().is_empty() || c[0].starts_with('!') {
                label.into_owned()
            } else {
                format!("[{label}](#private)")
            }
        });
        self.bare.replace_all(&unlinked, "").into_owned()
    }
}

pub fn strip(text: &str) -> String {
    static STRIPPER: OnceLock<Option<Stripper>> = OnceLock::new();
    let stripper = STRIPPER.get_or_init(|| {
        let content = env::var("public_secondbrain").ok()?;
        let file = Path::new(&content).parent()?.join(".private-hosts");
        match fs::read_to_string(&file) {
            Ok(config) => Stripper::new(&config),
            Err(e) => {
                eprintln!("private-hosts: {} not read ({}), nothing stripped", file.display(), e);
                None
            }
        }
    });
    match stripper {
        Some(s) => s.strip(text),
        None => text.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::Stripper;

    fn strip(text: &str) -> String {
        Stripper::new("# comment\n\nhome.example\n").unwrap().strip(text)
    }

    #[test]
    fn links_keep_their_text() {
        assert_eq!(strip("- [Gitea](https://git.home.example/me/repo): Tool"), "- [Gitea](#private): Tool");
        assert_eq!(strip("[a](<https://home.example/x> \"t\") b"), "[a](#private) b");
        assert_eq!(strip("![alt](https://home.example/x.png)"), "alt");
        assert_eq!(strip("[https://git.home.example/x](https://git.home.example/x)"), "");
    }

    #[test]
    fn bare_urls_are_removed() {
        assert_eq!(strip("see https://GIT.home.example:3000/a?b=c#d now"), "see  now");
        assert_eq!(strip("<https://git.home.example/x>"), "");
        assert_eq!(strip("git@git.home.example:me/repo.git"), "");
        assert_eq!(strip("<a href=\"https://git.home.example/x\">x</a>"), "<a href=\"\">x</a>");
    }

    #[test]
    fn other_links_are_untouched() {
        let text = "[GitHub](https://github.com/me/repo) [[Note]] myhome.example ![[a.webp]]";
        assert_eq!(strip(text), text);
    }

    #[test]
    fn empty_config_disables_stripping() {
        assert!(Stripper::new("# only a comment\n").is_none());
    }
}
