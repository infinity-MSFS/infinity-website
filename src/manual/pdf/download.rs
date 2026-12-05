//! The reader's PDF buttons: fetches what a PDF needs, builds it, and saves
//! it to the reader's computer.

use futures::future::join_all;
use infinity_ui::prelude::*;
use js_sys::{Array, Uint8Array};
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;

use super::super::model::{self, OutlineChapter};
use super::super::shared::{FOCUS, ManualContext, use_manual};
use super::book::{Builder, Request};
use super::font::Face;

/// Where the site serves the fonts.
const FONT_PATH: &str = "/manual-assets/fonts";
/// How many pictures to fetch at once.
const AT_ONCE: usize = 6;

/// The PDF being made, or the last one that couldn't be. Lives as long as the
/// reader, so moving to another chapter doesn't stop it.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum PdfState {
    #[default]
    Idle,
    /// `chapter` is what it's of: `None` for the whole manual.
    Working {
        chapter: Option<&'static str>,
        percent: usize,
    },
    Failed {
        chapter: Option<&'static str>,
    },
}

/// Saves a chapter and its parts as a PDF, or the whole manual.
#[component]
pub fn PdfButton(
    /// `None` for the whole manual.
    chapter: Option<OutlineChapter>,
) -> impl IntoView {
    let ctx = use_manual();
    let state = ctx.pdf;
    let slug = chapter.as_ref().map(|entry| entry.chapter.slug);
    let covers_several = ctx.manual.aircraft.len() > 1;
    let aircraft = ctx
        .aircraft
        .get_untracked()
        .filter(|_| covers_several)
        .unwrap_or_default();
    let (label, hint) = match &chapter {
        None => {
            let label = format!("Download the {aircraft} manual as a PDF").replace("  ", " ");
            let hint = format!(
                "Every {} and picture in one file. It can take a minute to prepare.",
                ctx.chapter_label.to_lowercase()
            );
            (label, hint)
        }
        Some(entry) => {
            let what = if entry.parent.is_some() {
                "part".to_string()
            } else {
                ctx.chapter_label.to_lowercase()
            };
            let hint = match entry.parts.len() {
                0 => String::new(),
                1 => "Includes its part.".to_string(),
                parts => format!("Includes all {parts} of its parts."),
            };
            (format!("Download this {what} as a PDF"), hint)
        }
    };

    let percent = move || match state.get() {
        PdfState::Working { chapter, percent } if chapter == slug => Some(percent),
        _ => None,
    };
    let busy = move || matches!(state.get(), PdfState::Working { .. });
    let failed = move || state.get() == PdfState::Failed { chapter: slug };
    let name = file_name(ctx, chapter.as_ref());
    let on_click = move |_| {
        if !busy() {
            download(ctx, slug, name.clone());
        }
    };

    view! {
        <div class="mt-8 flex flex-wrap items-center gap-x-5 gap-y-2">
            <button
                type="button"
                class=cn!(
                    "inline-flex h-10 items-center gap-2.5 rounded-sm border border-white/15 px-4 text-sm font-light text-white transition-colors duration-150 enabled:hover:border-accent-400/60 enabled:hover:text-accent-300 disabled:cursor-default disabled:opacity-60",
                    FOCUS,
                )
                on:click=on_click
                disabled=busy
            >
                <Icon icon=icons::DOWNLOAD class="h-4 w-4 text-accent-400" />
                {move || match percent() {
                    Some(percent) => format!("Preparing the PDF… {percent}%"),
                    None => label.clone(),
                }}
            </button>
            <p class="text-sm font-light text-white/45 empty:hidden">
                {move || match state.get() {
                    PdfState::Working { chapter, percent } if chapter != slug => {
                        format!("Another PDF is being prepared: {percent}%")
                    }
                    _ => hint.clone(),
                }}
            </p>
            <p class="w-full text-sm text-red-300 empty:hidden" role="status">
                {move || {
                    failed()
                        .then_some(
                            "The PDF couldn't be made. Check your connection and try again.",
                        )
                }}
            </p>
        </div>
    }
}

/// e.g. "DC-10 Series Flight Manual - KC-10 - 1.4 Fire Protection.pdf".
fn file_name(ctx: ManualContext, chapter: Option<&OutlineChapter>) -> String {
    let manual = ctx.manual;
    let mut name = manual.title.to_string();
    if let Some(aircraft) = ctx
        .aircraft
        .get_untracked()
        .filter(|_| manual.aircraft.len() > 1)
    {
        name.push_str(" - ");
        name.push_str(aircraft);
    }
    if let Some(entry) = chapter {
        name.push_str(" - ");
        if !entry.number.is_empty() {
            name.push_str(&entry.number);
            name.push(' ');
        }
        name.push_str(entry.chapter.title);
    }
    // Characters Windows doesn't allow in a file name.
    let name: String = name
        .chars()
        .map(|c| if r#"\/:*?"<>|"#.contains(c) { '-' } else { c })
        .collect();
    format!("{name}.pdf")
}

fn download(ctx: ManualContext, chapter: Option<&'static str>, name: String) {
    let state = ctx.pdf;
    state.set(PdfState::Working {
        chapter,
        percent: 0,
    });
    let origin = window().location().origin().unwrap_or_default();
    let request = Request {
        manual: ctx.manual,
        aircraft: ctx.aircraft.get_untracked(),
        chapter: chapter.map(str::to_string),
        base: format!("{origin}{}", ctx.base_path.get_value()),
        origin,
        dated: "Downloaded",
        date: today(),
    };
    let assets = ctx.asset_base.get_value();
    leptos::task::spawn_local(async move {
        // The reader may be gone before this is done, and its state with it.
        let progress = |percent| {
            state.try_set(PdfState::Working { chapter, percent });
        };
        let result = match build(request, &assets, progress).await {
            Some(parts) => save(&parts, &name),
            None => Err(JsValue::NULL),
        };
        state.try_set(match result {
            Ok(()) => PdfState::Idle,
            Err(_) => PdfState::Failed { chapter },
        });
    });
}

/// `None` if the fonts couldn't be loaded.
async fn build(request: Request, assets: &str, progress: impl Fn(usize)) -> Option<Vec<Vec<u8>>> {
    let fonts = join_all(Face::ALL.map(|face| async move {
        let url = format!("{FONT_PATH}/{}", face.file());
        fetch(&url).await
    }))
    .await
    .into_iter()
    .collect::<Option<Vec<_>>>()?;
    let mut builder = Builder::new(request, fonts)?;

    // Pictures are most of the wait, so they count for most of the progress.
    let steps = builder.steps();
    let total: usize = (0..steps)
        .map(|step| 1 + builder.pictures(step).len())
        .sum();
    let mut done = 0;
    for step in 0..steps {
        let pictures = builder.pictures(step);
        for batch in pictures.chunks(AT_ONCE) {
            let wanted = batch.iter().copied().filter(|src| builder.needs(src));
            let loaded = join_all(wanted.map(|src| async move {
                let url = model::resolve_asset(src, assets);
                // One more try: a dropped connection shouldn't cost a picture.
                let data = match fetch(&url).await {
                    Some(data) => Some(data),
                    None => fetch(&url).await,
                };
                (src, data)
            }))
            .await;
            for (src, data) in loaded {
                if !builder.add_picture(src, data) {
                    leptos::logging::warn!("[manual pdf] couldn't load {src}");
                }
            }
            done += batch.len();
            progress(done * 100 / total);
        }
        builder.run(step);
        done += 1;
        progress(done * 100 / total);
        breathe().await;
    }
    Some(builder.finish())
}

async fn fetch(url: &str) -> Option<Vec<u8>> {
    let response = gloo_net::http::Request::get(url).send().await.ok()?;
    if !response.ok() {
        return None;
    }
    response.binary().await.ok()
}

/// Lets the page draw and answer clicks. A hidden tab needs neither, and its
/// timers run slowly.
async fn breathe() {
    if document().hidden() {
        return;
    }
    let pause = js_sys::Promise::new(&mut |resolve, _| {
        let _ = window().set_timeout_with_callback(&resolve);
    });
    let _ = JsFuture::from(pause).await;
}

fn save(parts: &[Vec<u8>], name: &str) -> Result<(), JsValue> {
    let pieces = Array::new();
    for part in parts {
        pieces.push(&Uint8Array::from(part.as_slice()));
    }
    let options = web_sys::BlobPropertyBag::new();
    options.set_type("application/pdf");
    let blob = web_sys::Blob::new_with_u8_array_sequence_and_options(&pieces, &options)?;
    let url = web_sys::Url::create_object_url_with_blob(&blob)?;
    let link: web_sys::HtmlAnchorElement = document().create_element("a")?.unchecked_into();
    link.set_href(&url);
    link.set_download(name);
    link.click();
    // The browser may still be reading it when the click returns.
    set_timeout(
        move || {
            let _ = web_sys::Url::revoke_object_url(&url);
        },
        std::time::Duration::from_secs(60),
    );
    Ok(())
}

/// e.g. "2 December 2026", by the reader's clock.
fn today() -> String {
    const MONTHS: [&str; 12] = [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ];
    let date = js_sys::Date::new_0();
    let month = MONTHS[date.get_month() as usize];
    format!("{} {month} {}", date.get_date(), date.get_full_year())
}
