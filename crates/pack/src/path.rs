//! Paths inside packages: the parts of Python's `posixpath` and `urllib` that
//! decide what a reference points to.

/// `posixpath.normpath`.
pub fn normalize(path: &str) -> String {
    let start = match path.len() - path.trim_start_matches('/').len() {
        0 => "",
        2 => "//",
        _ => "/",
    };
    let mut parts: Vec<&str> = Vec::new();
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." if start.is_empty() && parts.last().is_none_or(|p| *p == "..") => parts.push(part),
            ".." => {
                parts.pop();
            }
            _ => parts.push(part),
        }
    }
    let joined = format!("{start}{}", parts.join("/"));
    if joined.is_empty() { ".".to_string() } else { joined }
}

/// `posixpath.join`.
pub fn join(folder: &str, name: &str) -> String {
    if name.starts_with('/') || folder.is_empty() {
        name.to_string()
    } else if folder.ends_with('/') {
        format!("{folder}{name}")
    } else {
        format!("{folder}/{name}")
    }
}

/// `posixpath.split`.
pub fn split(path: &str) -> (&str, &str) {
    let at = path.rfind('/').map_or(0, |i| i + 1);
    let (head, tail) = path.split_at(at);
    let trimmed = head.trim_end_matches('/');
    (if trimmed.is_empty() { head } else { trimmed }, tail)
}

/// `posixpath.dirname`.
pub fn folder(path: &str) -> &str {
    split(path).0
}

/// Whether a name leads to a place below the root of a package.
pub fn is_safe(name: &str) -> bool {
    let mut parts = name.split('/').filter(|part| !part.is_empty() && *part != ".").peekable();
    !name.is_empty()
        && !name.contains(['\0', '\\'])
        && !name.starts_with('/')
        && parts.peek().is_some()
        && parts.all(|part| part != "..")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths() {
        assert_eq!(normalize("a/./b/../../../c"), "../c");
        assert_eq!(normalize("/a/../.."), "/");
        assert_eq!(join("a", "/b"), "/b");
        assert_eq!(split("a/b/c"), ("a/b", "c"));
        assert_eq!(split("c"), ("", "c"));
        assert!(is_safe("a/./b") && !is_safe("a/../b") && !is_safe("/a") && !is_safe("./"));
    }
}
