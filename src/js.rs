//! JavaScript snippets evaluated in the page via the DevTools Protocol.
//!
//! Each snippet is an expression that evaluates to a JSON *string* (a primitive),
//! so `Runtime.evaluate` returns it by value even with `returnByValue = false`.

/// Collect page metadata + every visible link's viewport-pixel rectangle.
/// Coordinates are viewport-relative (same space as the viewport screenshot).
pub const COLLECT: &str = r#"
(function () {
  function rects() {
    var els = document.querySelectorAll('a[href]');
    var out = [];
    for (var i = 0; i < els.length; i++) {
      var a = els[i];
      var r = a.getBoundingClientRect();
      if (r.width <= 0 || r.height <= 0) continue;
      var href = a.href;
      if (!href || href.indexOf('javascript:') === 0) continue;
      out.push({ href: href, x: r.x, y: r.y, w: r.width, h: r.height });
    }
    return out;
  }
  var de = document.documentElement, b = document.body;
  return JSON.stringify({
    title: document.title || location.href,
    url: location.href,
    scrollY: window.scrollY,
    pageHeight: Math.max(b ? b.scrollHeight : 0, de ? de.scrollHeight : 0, window.innerHeight),
    viewportH: window.innerHeight,
    links: rects()
  });
})()
"#;

/// Scroll the window to an absolute Y offset (clamped at 0).
pub fn scroll_to(y: f64) -> String {
    format!("window.scrollTo(0, Math.max(0, {y}));")
}
