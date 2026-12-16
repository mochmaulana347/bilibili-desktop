// BilibiliTV wrapper. Sound fix only:
// 1. WebView2 gets --autoplay-policy=no-user-gesture-required explicitly.
//    Setting additional_browser_args replaces wry's defaults, so wry's own
//    --disable-features list is restated here (otherwise those features
//    come back on and the autoplay flag is lost).
// 2. A one-shot unmute per <video> element, in case the player persisted a
//    muted state from the previous build's profile. Runs only during the
//    first 60 seconds and once per element, so a deliberate mute by the
//    user afterwards is respected.

const BROWSER_ARGS: &str = "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection \
    --autoplay-policy=no-user-gesture-required";

const UNMUTE_SCRIPT: &str = r#"
(function () {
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
            let url = "https://www.bilibili.tv/id/".parse().expect("valid URL");
            tauri::WebviewWindowBuilder::new(app, "main", tauri::WebviewUrl::External(url))
                .title("BilibiliTV")
                .inner_size(1280.0, 800.0)
                .maximized(true)
                .additional_browser_args(BROWSER_ARGS)
                .initialization_script(UNMUTE_SCRIPT)
                .build()?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running BilibiliTV");
}
