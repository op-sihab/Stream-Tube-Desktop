//! Icon assets: the gpui-kit Lucide subset plus a few icons it lacks.
use gpui_kit::{AssetSource, SharedString};
use std::borrow::Cow;

const SVG_HEAD: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">"#;

const EXTRA: &[(&str, &str)] = &[
    // OpTube: solid versions of the main navigation icons, shown for the active page
    ("icons/house-fill.svg", r#"<path fill="currentColor" stroke="none" d="M12.7 2.3a1 1 0 0 0-1.4 0l-9 9A1 1 0 0 0 3 13h1v7a2 2 0 0 0 2 2h3.5v-6.5a1 1 0 0 1 1-1h3a1 1 0 0 1 1 1V22H18a2 2 0 0 0 2-2v-7h1a1 1 0 0 0 .7-1.7z"/>"#),
    ("icons/zap-fill.svg", r#"<path fill="currentColor" d="M13 2 3 14h8l-1 8 10-12h-8z"/>"#),
    ("icons/tv-fill.svg", r#"<rect fill="currentColor" stroke="none" x="2" y="7" width="20" height="15" rx="2.5"/><path d="m17 2-5 5-5-5"/>"#),
    ("icons/list-video-fill.svg", r#"<path fill="currentColor" stroke="none" d="M3 5h11v2H3zM3 11h8v2H3zM3 17h8v2H3z"/><path fill="currentColor" stroke="none" d="M15 11.2a1 1 0 0 1 1.5-.86l4.6 2.64a1 1 0 0 1 0 1.74l-4.6 2.64a1 1 0 0 1-1.5-.87z"/>"#),
    ("icons/circle-user-fill.svg", r#"<path fill="currentColor" stroke="none" fill-rule="evenodd" d="M12 2a10 10 0 1 0 0 20 10 10 0 0 0 0-20Zm0 4a3.2 3.2 0 1 1 0 6.4A3.2 3.2 0 0 1 12 6Zm0 14.2a8 8 0 0 1-6-2.7c.1-2 4-3.1 6-3.1s5.9 1.1 6 3.1a8 8 0 0 1-6 2.7Z"/>"#),
    ("icons/download-fill.svg", r#"<path fill="currentColor" stroke="none" d="M11 3h2v8.6l2.3-2.3 1.4 1.4L12 15.4l-4.7-4.7 1.4-1.4L11 11.6zM4 17h2v2h12v-2h2v2a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2z"/>"#),
    ("icons/clock-fill.svg", r#"<path fill="currentColor" stroke="none" fill-rule="evenodd" d="M12 2a10 10 0 1 0 0 20 10 10 0 0 0 0-20Zm1 5v4.6l3.2 1.9-1 1.7L11 12.6V7z"/>"#),
    ("icons/bookmark-fill.svg", r#"<path fill="currentColor" stroke="none" d="M6 3h12a1 1 0 0 1 1 1v17.3a.5.5 0 0 1-.8.4L12 17l-6.2 4.7a.5.5 0 0 1-.8-.4V4a1 1 0 0 1 1-1z"/>"#),
    ("icons/skip-forward-fill.svg", r#"<polygon fill="currentColor" points="5 4 15 12 5 20"/><line x1="19" x2="19" y1="5" y2="19"/>"#),
    ("icons/skip-back-fill.svg", r#"<polygon fill="currentColor" points="19 20 9 12 19 4"/><line x1="5" x2="5" y1="19" y2="5"/>"#),
    ("icons/fast-forward-fill.svg", r#"<polygon fill="currentColor" points="13 19 22 12 13 5"/><polygon fill="currentColor" points="2 19 11 12 2 5"/>"#),
    ("icons/heart-fill.svg", r#"<path fill="currentColor" d="M19 14c1.49-1.46 3-3.21 3-5.5A5.5 5.5 0 0 0 16.5 3c-1.76 0-3 .5-4.5 2-1.5-1.5-2.74-2-4.5-2A5.5 5.5 0 0 0 2 8.5c0 2.3 1.5 4.05 3 5.5l7 7Z"/>"#),
    ("icons/history-fill.svg", r#"<path fill="currentColor" stroke="none" fill-rule="evenodd" d="M12 3a9 9 0 0 0-6.4 2.6L4 4v5h5L7.1 7.1A7 7 0 1 1 5 12H3a9 9 0 1 0 9-9Zm-1 4v5.4l3.7 2.2 1-1.7-2.7-1.6V7z"/>"#),
    // solid versions of Lucide icons, as youtube.com draws them: the player's
    // play / pause feedback and a video you liked or disliked
    ("icons/play-fill.svg", r#"<path fill="currentColor" d="M5 5a2 2 0 0 1 3.008-1.728l11.997 6.998a2 2 0 0 1 .003 3.458l-12 7A2 2 0 0 1 5 19z"/>"#),
    ("icons/pause-fill.svg", r#"<rect fill="currentColor" x="14" y="3" width="5" height="18" rx="1"/><rect fill="currentColor" x="5" y="3" width="5" height="18" rx="1"/>"#),
    ("icons/thumbs-up-fill.svg", r#"<path fill="currentColor" d="M15 5.88 14 10h5.83a2 2 0 0 1 1.92 2.56l-2.33 8A2 2 0 0 1 17.5 22H4a2 2 0 0 1-2-2v-8a2 2 0 0 1 2-2h2.76a2 2 0 0 0 1.79-1.11L12 2a3.13 3.13 0 0 1 3 3.88Z"/>"#),
    ("icons/thumbs-down-fill.svg", r#"<path fill="currentColor" d="M9 18.12 10 14H4.17a2 2 0 0 1-1.92-2.56l2.33-8A2 2 0 0 1 6.5 2H20a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2h-2.76a2 2 0 0 0-1.79 1.11L12 22a3.13 3.13 0 0 1-3-3.88Z"/>"#),
    ("icons/user-plus.svg", r#"<path d="M16 21v-2a4 4 0 0 0-4-4H6a4 4 0 0 0-4 4v2"/><circle cx="9" cy="7" r="4"/><line x1="19" x2="19" y1="8" y2="14"/><line x1="22" x2="16" y1="11" y2="11"/>"#),
    ("icons/history.svg", r#"<path d="M3 12a9 9 0 1 0 9-9 9.75 9.75 0 0 0-6.74 2.74L3 8"/><path d="M3 3v5h5"/><path d="M12 7v5l4 2"/>"#),
    ("icons/incognito.svg", r#"<path d="M14 18a2 2 0 0 0-4 0"/><path d="m19 11-2.11-6.657a2 2 0 0 0-2.752-1.148l-1.276.61A2 2 0 0 1 12 4H8.5a2 2 0 0 0-1.925 1.456L5 11"/><path d="M2 11h20"/><circle cx="17" cy="18" r="3"/><circle cx="7" cy="18" r="3"/>"#),
    ("icons/trash-2.svg", r#"<path d="M3 6h18"/><path d="M19 6v14c0 1-1 2-2 2H7c-1 0-2-1-2-2V6"/><path d="M8 6V4c0-1 1-2 2-2h4c1 0 2 1 2 2v2"/><line x1="10" x2="10" y1="11" y2="17"/><line x1="14" x2="14" y1="11" y2="17"/>"#),
];

pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> anyhow::Result<Option<Cow<'static, [u8]>>> {
        if path == "brand/logo.svg" {
            return Ok(Some(Cow::Borrowed(include_bytes!("../assets/logo.svg"))));
        }
        if let Some(hex) = path.strip_prefix("brand/logo-").and_then(|p| p.strip_suffix(".svg")) {
            if let Ok(accent) = u32::from_str_radix(hex, 16) {
                return Ok(Some(Cow::Owned(crate::ui::app_icon::logo_svg(accent).into_bytes())));
            }
        }
        if let Some((_, body)) = EXTRA.iter().find(|(p, _)| *p == path) {
            return Ok(Some(Cow::Owned(format!("{SVG_HEAD}{body}</svg>").into_bytes())));
        }
        gpui_kit::assets::AllAssets.load(path)
    }

    fn list(&self, path: &str) -> anyhow::Result<Vec<SharedString>> {
        gpui_kit::assets::AllAssets.list(path)
    }
}
