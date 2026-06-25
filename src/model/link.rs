//! Link rectangles extracted from the page and click hit-testing against them.

use serde::Deserialize;

/// A clickable link in viewport-pixel coordinates (origin = top-left of the
/// current viewport / screenshot). Populated by the JS in [`crate::js`].
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct LinkRect {
    pub href: String,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

impl LinkRect {
    pub fn contains(&self, px: f64, py: f64) -> bool {
        px >= self.x && px < self.x + self.w && py >= self.y && py < self.y + self.h
    }

    fn area(&self) -> f64 {
        self.w * self.h
    }
}

/// Find the link under a pixel point. When links overlap (e.g. a small link
/// nested in a larger clickable card), the smallest-area match wins, which is
/// the most specific target — the same intent as the browser's hit-testing.
pub fn hit_test(links: &[LinkRect], px: f64, py: f64) -> Option<&LinkRect> {
    links
        .iter()
        .filter(|l| l.contains(px, py))
        .min_by(|a, b| a.area().partial_cmp(&b.area()).unwrap_or(std::cmp::Ordering::Equal))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn link(href: &str, x: f64, y: f64, w: f64, h: f64) -> LinkRect {
        LinkRect { href: href.into(), x, y, w, h }
    }

    #[test]
    fn contains_is_half_open() {
        let l = link("a", 10.0, 10.0, 20.0, 20.0);
        assert!(l.contains(10.0, 10.0)); // top-left inclusive
        assert!(l.contains(29.9, 29.9));
        assert!(!l.contains(30.0, 30.0)); // bottom-right exclusive
        assert!(!l.contains(9.9, 20.0));
    }

    #[test]
    fn hit_test_finds_the_link() {
        let links = vec![link("a", 0.0, 0.0, 50.0, 20.0), link("b", 0.0, 30.0, 50.0, 20.0)];
        assert_eq!(hit_test(&links, 10.0, 35.0).map(|l| l.href.as_str()), Some("b"));
        assert_eq!(hit_test(&links, 10.0, 100.0), None);
    }

    #[test]
    fn smallest_overlapping_link_wins() {
        let big = link("card", 0.0, 0.0, 100.0, 100.0);
        let small = link("inner", 10.0, 10.0, 20.0, 20.0);
        let links = vec![big, small];
        // Inside both -> the more specific (smaller) one.
        assert_eq!(hit_test(&links, 15.0, 15.0).map(|l| l.href.as_str()), Some("inner"));
        // Only inside the big one.
        assert_eq!(hit_test(&links, 80.0, 80.0).map(|l| l.href.as_str()), Some("card"));
    }

    #[test]
    fn empty_links_never_hit() {
        assert_eq!(hit_test(&[], 1.0, 1.0), None);
    }
}
