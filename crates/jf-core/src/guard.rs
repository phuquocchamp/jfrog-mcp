//! Input checks applied before any request leaves the process.

use crate::CoreError;

#[derive(Debug, Clone)]
pub struct Guard {
    allowed: Vec<String>,
}

impl Guard {
    pub fn new(allowed: Vec<String>) -> Self {
        Self { allowed }
    }

    pub fn allowed(&self) -> &[String] {
        &self.allowed
    }

    pub fn check_repo(&self, repo: &str) -> Result<(), CoreError> {
        if self.allowed.iter().any(|r| r == repo) {
            Ok(())
        } else {
            Err(CoreError::RepoNotAllowed {
                repo: repo.to_owned(),
                allowed: self.allowed.clone(),
            })
        }
    }

    /// Repositories to use: the requested ones (each must be allowed), or the whole allowlist.
    pub fn select_repos(&self, requested: Option<&[String]>) -> Result<Vec<String>, CoreError> {
        match requested {
            None | Some([]) => Ok(self.allowed.clone()),
            Some(list) => {
                for r in list {
                    self.check_repo(r)?;
                }
                Ok(list.to_vec())
            }
        }
    }
}

/// Split a repository-relative path into clean segments.
///
/// Leading and trailing slashes are ignored; `.`/`..`, empty segments,
/// backslashes and control characters are rejected.
pub fn split_path(raw: &str) -> Result<Vec<String>, CoreError> {
    let trimmed = raw.trim().trim_matches('/');
    if trimmed.is_empty() {
        return Ok(Vec::new());
    }
    if trimmed.contains('\\') || trimmed.chars().any(char::is_control) {
        return Err(CoreError::BadInput(format!(
            "path '{raw}' contains a backslash or control character"
        )));
    }
    trimmed
        .split('/')
        .map(|seg| match seg {
            "" => Err(CoreError::BadInput(format!(
                "path '{raw}' contains an empty segment (//)"
            ))),
            "." | ".." => Err(CoreError::BadInput(format!(
                "path '{raw}' must not contain '.' or '..'"
            ))),
            s => Ok(s.to_owned()),
        })
        .collect()
}

/// Simple glob match supporting `*` and `?` (the same wildcards Artifactory accepts).
pub fn glob_match(pattern: &str, text: &str) -> bool {
    let (p, t): (Vec<char>, Vec<char>) = (pattern.chars().collect(), text.chars().collect());
    let (mut pi, mut ti, mut star, mut mark) = (0, 0, None, 0);
    while ti < t.len() {
        if pi < p.len() && (p[pi] == '?' || p[pi] == t[ti]) {
            pi += 1;
            ti += 1;
        } else if pi < p.len() && p[pi] == '*' {
            star = Some(pi);
            mark = ti;
            pi += 1;
        } else if let Some(s) = star {
            pi = s + 1;
            mark += 1;
            ti = mark;
        } else {
            return false;
        }
    }
    p[pi..].iter().all(|&c| c == '*')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allowlist() {
        let g = Guard::new(vec!["a".into(), "b".into()]);
        assert!(g.check_repo("a").is_ok());
        assert!(matches!(
            g.check_repo("c"),
            Err(CoreError::RepoNotAllowed { .. })
        ));
        assert_eq!(g.select_repos(None).unwrap(), ["a", "b"]);
        assert_eq!(g.select_repos(Some(&["b".into()])).unwrap(), ["b"]);
        assert!(g.select_repos(Some(&["a".into(), "x".into()])).is_err());
    }

    #[test]
    fn paths() {
        assert_eq!(
            split_path("/com/example/myapp/").unwrap(),
            ["com", "example", "myapp"]
        );
        assert!(split_path("").unwrap().is_empty());
        assert!(split_path("/").unwrap().is_empty());
        for bad in ["a/../b", "..", "a/./b", "a//b", "a\\b", "a/\u{0}b"] {
            assert!(split_path(bad).is_err(), "{bad} should be rejected");
        }
        // Special characters are allowed; the URL builder percent-encodes them.
        assert_eq!(split_path("a b/c?d#e").unwrap(), ["a b", "c?d#e"]);
    }

    #[test]
    fn globs() {
        assert!(glob_match("myapp-*-x64.zip", "myapp-0.9.3-x64.zip"));
        assert!(!glob_match("myapp-*-x64.zip", "myapp-0.9.3-x64.tar.gz"));
        assert!(glob_match("*", ""));
        assert!(glob_match("a?c", "abc"));
        assert!(!glob_match("a?c", "ac"));
        assert!(glob_match("*x64*", "myapp-0.9.3-x64.zip"));
        // A loose prefix also matches sandbox builds; callers should pass a precise pattern.
        assert!(glob_match("myapp-*-x64.zip", "myapp-sandbox-0.1.0-x64.zip"));
        assert!(!glob_match(
            "myapp-0*-x64.zip",
            "myapp-sandbox-0.1.0-x64.zip"
        ));
    }
}
