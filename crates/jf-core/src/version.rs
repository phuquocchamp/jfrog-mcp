//! Version-aware ordering of folder and file names.

use std::cmp::Ordering;

use semver::Version;

/// Parse a folder name as semver, accepting an optional leading `v`.
pub fn parse(name: &str) -> Option<Version> {
    Version::parse(name.strip_prefix('v').unwrap_or(name)).ok()
}

pub fn is_prerelease(v: &Version) -> bool {
    !v.pre.is_empty()
}

/// Compare two names: semver order when both parse, versions before non-versions, else text order.
pub fn cmp_names(a: &str, b: &str) -> Ordering {
    match (parse(a), parse(b)) {
        (Some(x), Some(y)) => x.cmp(&y).then_with(|| a.cmp(b)),
        (Some(_), None) => Ordering::Greater,
        (None, Some(_)) => Ordering::Less,
        (None, None) => a.cmp(b),
    }
}

/// Compare two slash-separated paths segment by segment with [`cmp_names`].
pub fn cmp_paths(a: &str, b: &str) -> Ordering {
    let mut x = a.split('/');
    let mut y = b.split('/');
    loop {
        match (x.next(), y.next()) {
            (Some(p), Some(q)) => match cmp_names(p, q) {
                Ordering::Equal => continue,
                o => return o,
            },
            (None, None) => return Ordering::Equal,
            (None, Some(_)) => return Ordering::Less,
            (Some(_), None) => return Ordering::Greater,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rc_numbers_are_numeric() {
        // A plain string sort gets this wrong ("rc.9" > "rc.23").
        assert_eq!(cmp_names("0.10.0-rc.23", "0.10.0-rc.9"), Ordering::Greater);
    }

    #[test]
    fn release_beats_prerelease() {
        assert_eq!(cmp_names("0.10.0", "0.10.0-rc.23"), Ordering::Greater);
        assert_eq!(cmp_names("0.10.0-rc.1", "0.9.4"), Ordering::Greater);
        assert!(is_prerelease(&parse("0.9.4-registry-rc.1").unwrap()));
        assert!(!is_prerelease(&parse("v1.2.3").unwrap()));
    }

    #[test]
    fn sorting_mixed_names() {
        let mut v = vec![
            "0.9.3",
            "latest.json",
            "0.10.0-rc.9",
            "0.9.10",
            "0.10.0-rc.23",
            "0.9.4",
        ];
        v.sort_by(|a, b| cmp_names(b, a));
        assert_eq!(
            v,
            [
                "0.10.0-rc.23",
                "0.10.0-rc.9",
                "0.9.10",
                "0.9.4",
                "0.9.3",
                "latest.json"
            ]
        );
    }

    #[test]
    fn paths_compare_by_version_segment() {
        assert_eq!(
            cmp_paths("com/x/0.10.0/a.zip", "com/x/0.9.9/a.zip"),
            Ordering::Greater
        );
    }
}
