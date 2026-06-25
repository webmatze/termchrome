//! Omnibox logic: turn whatever the user types into a navigable URL,
//! mirroring Chrome's "is this a URL or a search?" heuristic.

/// Known URL schemes we pass through untouched.
const SCHEMES: &[&str] = &[
    "http://", "https://", "file://", "about:", "chrome://", "data:", "view-source:",
];

/// The default search engine endpoint (query appended, percent-encoded).
const SEARCH_PREFIX: &str = "https://www.google.com/search?q=";

/// Resolve raw omnibox input into a URL to navigate to.
///
/// Returns `None` for empty input (the caller should ignore it).
pub fn resolve(input: &str) -> Option<String> {
    let q = input.trim();
    if q.is_empty() {
        return None;
    }
    if has_scheme(q) {
        return Some(q.to_string());
    }
    if looks_like_url(q) {
        // Chrome uses http:// for bare localhost, https:// for everything else.
        let scheme = if is_localhost(q) { "http://" } else { "https://" };
        return Some(format!("{scheme}{q}"));
    }
    Some(search_url(q))
}

fn has_scheme(q: &str) -> bool {
    let lower = q.to_ascii_lowercase();
    SCHEMES.iter().any(|s| lower.starts_with(s))
}

fn is_localhost(q: &str) -> bool {
    q == "localhost" || q.starts_with("localhost:") || q.starts_with("localhost/")
}

/// A token looks like a URL if it has no spaces and either contains a dot
/// (a domain/IP) or points at localhost.
fn looks_like_url(q: &str) -> bool {
    if q.chars().any(char::is_whitespace) {
        return false;
    }
    if is_localhost(q) {
        return true;
    }
    // Must contain a dot that is surrounded by URL-ish characters (a.b),
    // not a trailing/leading dot which is more likely a sentence fragment.
    if let Some(dot) = q.find('.') {
        let before = &q[..dot];
        let after = &q[dot + 1..];
        // Strip any path/query so "a.com/foo bar"-style never reaches here (already no spaces).
        let after_label = after.split(['/', '?', '#', ':']).next().unwrap_or("");
        return !before.is_empty() && !after_label.is_empty();
    }
    false
}

fn search_url(query: &str) -> String {
    let encoded: String = url::form_urlencoded::byte_serialize(query.as_bytes()).collect();
    format!("{SEARCH_PREFIX}{encoded}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_input_is_none() {
        assert_eq!(resolve(""), None);
        assert_eq!(resolve("   "), None);
    }

    #[test]
    fn bare_domain_gets_https() {
        assert_eq!(resolve("example.com").as_deref(), Some("https://example.com"));
        assert_eq!(
            resolve("example.com/path?q=1").as_deref(),
            Some("https://example.com/path?q=1")
        );
    }

    #[test]
    fn trims_whitespace() {
        assert_eq!(resolve("  example.com  ").as_deref(), Some("https://example.com"));
    }

    #[test]
    fn existing_scheme_passes_through() {
        assert_eq!(resolve("https://a.com/x").as_deref(), Some("https://a.com/x"));
        assert_eq!(resolve("http://a.com").as_deref(), Some("http://a.com"));
        assert_eq!(resolve("about:blank").as_deref(), Some("about:blank"));
        assert_eq!(resolve("file:///tmp/x.html").as_deref(), Some("file:///tmp/x.html"));
    }

    #[test]
    fn scheme_match_is_case_insensitive() {
        assert_eq!(resolve("HTTPS://A.com").as_deref(), Some("HTTPS://A.com"));
    }

    #[test]
    fn ip_address_is_a_url() {
        assert_eq!(resolve("192.168.0.1").as_deref(), Some("https://192.168.0.1"));
        assert_eq!(resolve("127.0.0.1:8080").as_deref(), Some("https://127.0.0.1:8080"));
    }

    #[test]
    fn localhost_gets_http() {
        assert_eq!(resolve("localhost").as_deref(), Some("http://localhost"));
        assert_eq!(resolve("localhost:3000").as_deref(), Some("http://localhost:3000"));
    }

    #[test]
    fn multiword_is_a_search() {
        assert_eq!(
            resolve("hello world").as_deref(),
            Some("https://www.google.com/search?q=hello+world")
        );
    }

    #[test]
    fn single_word_without_dot_is_a_search() {
        assert_eq!(
            resolve("weather").as_deref(),
            Some("https://www.google.com/search?q=weather")
        );
    }

    #[test]
    fn dotted_phrase_with_space_is_a_search() {
        // Has a space, so it's a query even though it contains a dot.
        assert_eq!(
            resolve("what is rust.lang").as_deref(),
            Some("https://www.google.com/search?q=what+is+rust.lang")
        );
    }

    #[test]
    fn search_query_is_percent_encoded() {
        assert_eq!(
            resolve("c++ & rust").as_deref(),
            Some("https://www.google.com/search?q=c%2B%2B+%26+rust")
        );
    }
}
