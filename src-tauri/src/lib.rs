// BilibiliTV wrapper.
// Sound fix (v1.0.1):
// 1. WebView2 gets --autoplay-policy=no-user-gesture-required explicitly.
//    Setting additional_browser_args replaces wry's defaults, so wry's own
//    --disable-features list is restated here (otherwise those features
//    come back on and the autoplay flag is lost).
// 2. A one-shot unmute per <video> element, in case the player persisted a
//    muted state from the previous build's profile. Runs only during the
//    first 60 seconds and once per element, so a deliberate mute by the
//    user afterwards is respected.
// Click fix (v1.0.2): bilibili.tv video cards open via window.open /
// target="_blank". Without an on_new_window handler Tauri/WebView2 drops
// those requests silently, so content clicks did nothing while menu
// (same-page navigation) worked. New-window requests now navigate the
// main window instead; an init script also reroutes window.open and
// _blank link clicks to same-window navigation as a belt-and-braces.

use tauri::Manager;

const BROWSER_ARGS: &str = "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection \
    --autoplay-policy=no-user-gesture-required";

const INIT_SCRIPT: &str = r#"
(function () {
  // Same-window navigation for popups / new-tab links.
  var origOpen = window.open;
  window.open = function (url) {
    if (url) { window.location.assign(url); return window; }
    return origOpen ? origOpen.apply(window, arguments) : null;
  };
  document.addEventListener('click', function (e) {
    var a = e.target && e.target.closest ? e.target.closest('a[target="_blank"]') : null;
    if (a && a.href) {
      e.preventDefault();
      window.location.assign(a.href);
    }
  }, true);

  // One-shot unmute per <video> during the first 60 seconds.
  var deadline = Date.now() + 60000;
  function fix() {
    document.querySelectorAll('video').forEach(function (v) {
      if (v.dataset.btvUnmuted) return;
      v.dataset.btvUnmuted = '1';
      if (v.muted) v.muted = false;
      if (v.volume === 0) v.volume = 1;
    });
    if (Date.now() < deadline) setTimeout(fix, 1000);
  }
  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', fix);
  } else {
    fix();
  }
})();
"#;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let handle = app.handle().clone();
            let url = "https://www.bilibili.tv/id/".parse().expect("valid URL");
            tauri::WebviewWindowBuilder::new(app, "main", tauri::WebviewUrl::External(url))
                .title("BilibiliTV")
                .inner_size(1280.0, 800.0)
                .maximized(true)
                .additional_browser_args(BROWSER_ARGS)
                .initialization_script(INIT_SCRIPT)
                .on_new_window(move |url, _features| {
                    if let Some(window) = handle.get_webview_window("main") {
                        let _ = window.navigate(url);
                    }
                    tauri::webview::NewWindowResponse::Deny
                })
                .build()?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running BilibiliTV");
}
