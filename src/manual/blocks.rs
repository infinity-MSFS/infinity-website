use infinity_ui::prelude::*;

use super::model::{Inline, parse_inline};
use super::shared::{APPLIES, FOCUS, IMAGE, OCTAGON_ALERT, use_manual};
use super::types::{BlockBody, CalloutTone, ManualBlock};
use crate::components::EYEBROW;

/// Renders inline markup: **bold**, *italic*, `code` and [label](target).
pub fn inline(text: &str) -> AnyView {
    parse_inline(text)
        .into_iter()
        .map(|part| match part {
            Inline::Text(text) => text.to_string().into_any(),
            Inline::Strong(text) => {
                view! { <strong class="font-semibold text-white">{text.to_string()}</strong> }
                    .into_any()
            }
            Inline::Code(text) => {
                view! {
                    <code class="rounded-sm bg-white/[0.06] px-[0.35em] py-[0.1em] font-mono text-[0.88em] text-accent-200">
                        {text.to_string()}
                    </code>
                }
                    .into_any()
            }
            Inline::Link { label, target } => content_link(label, target),
            Inline::Em(text) => view! { <em class="italic">{text.to_string()}</em> }.into_any(),
        })
        .collect_view()
        .into_any()
}

const LINK: &str = "text-accent-200 underline decoration-accent-400/45 underline-offset-[3px] hover:decoration-current";

fn content_link(label: &str, target: &str) -> AnyView {
    let ctx = use_manual();
    let resolved = ctx.resolve_link(target);
    if resolved.external {
        let web = resolved.href.starts_with("//")
            || resolved
                .href
                .get(..5)
                .is_some_and(|s| s.eq_ignore_ascii_case("http:"))
            || resolved
                .href
                .get(..6)
                .is_some_and(|s| s.eq_ignore_ascii_case("https:"));
        return view! {
            <a
                class=cn!(LINK, FOCUS)
                href=resolved.href
                target=web.then_some("_blank")
                rel=web.then_some("noopener noreferrer")
            >
                {inline(label)}
            </a>
        }
        .into_any();
    }
    let href = resolved.href;
    let other = resolved.aircraft;
    view! {
        <a
            class=cn!(LINK, FOCUS)
            href=href.clone()
            on:click=ctx.on_link(href)
            title=other.map(|a| format!("Opens on the {a}"))
        >
            {inline(label)}
            // Inline-block, so the link's underline doesn't run through it.
            {other
                .map(|a| {
                    view! {
                        <span class="ml-1.5 inline-block font-mono text-[0.625rem] tracking-[0.18em] text-sky-300/80 uppercase">
                            {a}
                        </span>
                    }
                })}
        </a>
    }
    .into_any()
}

/// A blank line starts a paragraph; a single newline is a line break.
fn paragraphs(text: &str, class: &'static str) -> impl IntoView + use<> {
    let mut groups: Vec<Vec<&str>> = vec![Vec::new()];
    for line in text.trim().split('\n') {
        if line.trim().is_empty() {
            if groups.last().is_some_and(|g| !g.is_empty()) {
                groups.push(Vec::new());
            }
        } else if let Some(group) = groups.last_mut() {
            group.push(line);
        }
    }
    groups
        .into_iter()
        .filter(|lines| !lines.is_empty())
        .enumerate()
        .map(|(i, lines)| {
            view! {
                <p class=cn!(
                    "text-[0.9375rem] leading-[1.8]",
                    class,
                    (i > 0).then_some("mt-3.5"),
                )>
                    {lines
                        .into_iter()
                        .enumerate()
                        .map(|(j, line)| {
                            view! {
                                {(j > 0).then(|| view! { <br /> })}
                                {inline(line)}
                            }
                        })
                        .collect_view()}
                </p>
            }
        })
        .collect_view()
}

const BLOCK_TITLE: &str = EYEBROW;

fn block_view(block: &'static ManualBlock) -> AnyView {
    match block.body {
        BlockBody::Text(content) => paragraphs(content, "font-light text-white/70").into_any(),

        BlockBody::Callout {
            tone,
            title,
            content,
        } => {
            // A hairline in the tone's colour with a mono label. Warnings get
            // a heavier rule so they read first.
            let (label, icon, rule, head, body) = match tone {
                CalloutTone::Note => (
                    "Note",
                    icons::INFO,
                    "border-l border-accent-400/50",
                    "text-accent-300/90",
                    "leading-[1.7] font-light text-white/70",
                ),
                CalloutTone::Caution => (
                    "Caution",
                    icons::TRIANGLE_ALERT,
                    "border-l border-amber-400/60",
                    "text-amber-300",
                    "leading-[1.7] font-light text-amber-100/85",
                ),
                CalloutTone::Warning => (
                    "Warning",
                    OCTAGON_ALERT,
                    "border-l-2 border-red-400/70",
                    "text-red-300",
                    "leading-[1.7] font-light text-red-100/90",
                ),
            };
            view! {
                <div role="note" class=cn!("py-1 pl-5", rule)>
                    <p class=cn!(
                        "mb-2 flex flex-wrap items-center gap-x-3 gap-y-1 font-mono text-[11px] tracking-[0.25em] uppercase",
                        head,
                    )>
                        <Icon icon=icon class="h-3.5 w-3.5 shrink-0" />
                        <span>{label}</span>
                        {title
                            .map(|t| {
                                view! {
                                    <span class="text-white/25">"/"</span>
                                    <span>{t}</span>
                                }
                            })}
                    </p>
                    {paragraphs(content, body)}
                </div>
            }
                .into_any()
        }

        BlockBody::List { ordered, items } => {
            let rows = items
                .iter()
                .map(|item| view! { <li class="pl-1">{inline(item)}</li> })
                .collect_view();
            let class = "space-y-1.5 pl-[1.375rem] text-[0.9375rem] leading-[1.75] font-light text-white/70 marker:text-accent-400/80";
            if ordered {
                view! {
                    <ol class=cn!(class, "list-decimal marker:font-mono marker:text-[0.8em] marker:tabular-nums")>
                        {rows}
                    </ol>
                }
                    .into_any()
            } else {
                view! { <ul class=cn!(class, "list-disc")>{rows}</ul> }.into_any()
            }
        }

        BlockBody::Checklist { title, items } => view! {
            <div class="border-y border-white/10 py-4">
                {title.map(|t| view! { <div class=cn!("mb-3", BLOCK_TITLE)>{t}</div> })}
                <ol class="list-none">
                    {items
                        .iter()
                        .map(|entry| {
                            // Memory items are boxed and bold, as in the
                            // printed checklists.
                            let memory = entry.memory;
                            view! {
                                <li class=cn!(
                                    "flex items-baseline gap-2 py-[0.3125rem] text-[0.9375rem] leading-normal",
                                    memory.then_some("-mx-2 my-0.5 border border-red-400/45 bg-red-400/[0.05] px-2"),
                                )>
                                    {memory.then(|| view! { <span class="sr-only">"Memory item: "</span> })}
                                    <span class=if memory {
                                        "font-semibold text-white"
                                    } else {
                                        "font-light text-white/70"
                                    }>{inline(entry.item)}</span>
                                    <span
                                        class="min-w-6 flex-1 border-b border-dotted border-white/25"
                                        aria-hidden="true"
                                    ></span>
                                    <span class=cn!(
                                        "text-right font-mono text-[0.8125rem] tracking-[0.08em] text-accent-200",
                                        memory.then_some("font-semibold"),
                                    )>{inline(entry.action)}</span>
                                    {entry
                                        .crew
                                        .map(|crew| {
                                            view! {
                                                <span class="min-w-10 shrink-0 text-right font-mono text-[11px] text-white/40">
                                                    {format!("({crew})")}
                                                </span>
                                            }
                                        })}
                                </li>
                            }
                        })
                        .collect_view()}
                </ol>
            </div>
        }
        .into_any(),

        BlockBody::Table {
            title,
            columns,
            rows,
            dense,
        } => {
            let pad = if dense { "py-2 pr-4" } else { "py-3 pr-6" };
            let last = rows.len().saturating_sub(1);
            view! {
                <div class="border-y border-white/10">
                    {title
                        .map(|t| {
                            view! {
                                <div class=cn!(
                                    BLOCK_TITLE,
                                    "border-b border-white/10 py-3",
                                )>{t}</div>
                            }
                        })}
                    <div class="max-h-[32rem] overflow-auto">
                        <table
                            class=cn!(
                                "w-full border-separate border-spacing-0 text-left",
                                if dense { "text-xs leading-[1.45]" } else { "text-sm leading-[1.6]" },
                            )
                            aria-label=title
                        >
                            <thead>
                                <tr>
                                    {columns
                                        .iter()
                                        .map(|column| {
                                            view! {
                                                <th
                                                    scope="col"
                                                    class=cn!(
                                                        "sticky top-0 z-[1] whitespace-nowrap border-b border-white/10 bg-[rgb(5,9,11)] font-mono text-[10px] font-normal tracking-[0.2em] text-white/45 uppercase",
                                                        pad,
                                                    )
                                                >
                                                    {inline(column)}
                                                </th>
                                            }
                                        })
                                        .collect_view()}
                                </tr>
                            </thead>
                            <tbody>
                                {rows
                                    .iter()
                                    .enumerate()
                                    .map(|(r, row)| {
                                        let cell = cn!(
                                            "align-top font-light text-white/70",
                                            pad,
                                            (r < last).then_some("border-b border-white/[0.06]"),
                                        );
                                        view! {
                                            <tr class="transition-colors hover:bg-white/[0.02]">
                                                {row
                                                    .iter()
                                                    .map(|value| {
                                                        view! { <td class=cell.clone()>{inline(value)}</td> }
                                                    })
                                                    .collect_view()}
                                            </tr>
                                        }
                                    })
                                    .collect_view()}
                            </tbody>
                        </table>
                    </div>
                </div>
            }
                .into_any()
        }

        BlockBody::Figure {
            src,
            alt,
            title,
            caption,
            width,
            height,
            placeholder,
        } => {
            let image = if placeholder {
                figure_placeholder(src, alt, width.unwrap_or(1600), height.unwrap_or(900))
            } else {
                // Opens full size in its own tab: a drawing's small labels
                // can be hard to read at the width of the page.
                let src = use_manual().resolve_asset(src);
                let full = src.clone();
                view! {
                    <a
                        class=cn!("block cursor-zoom-in", FOCUS)
                        href=full
                        target="_blank"
                        rel="noopener"
                        title="Open full size"
                    >
                        <img
                            class="block h-auto w-full rounded-sm border border-white/10 bg-black/30"
                            src=src
                            alt=alt
                            width=width
                            height=height
                            loading="lazy"
                            decoding="async"
                        />
                    </a>
                }
                .into_any()
            };
            view! {
                <figure>
                    {title.map(|t| view! { <div class=cn!("mb-3", BLOCK_TITLE)>{t}</div> })}
                    {image}
                    {caption
                        .map(|c| {
                            view! {
                                <figcaption class="mt-3 border-l border-white/15 pl-4 text-sm leading-[1.6] font-light text-white/55">
                                    {inline(c)}
                                </figcaption>
                            }
                        })}
                </figure>
            }
                .into_any()
        }
    }
}

/// Stands in for an image that hasn't been made: the figure's proportions,
/// what it should show, and where the file goes.
fn figure_placeholder(src: &'static str, alt: &'static str, width: u32, height: u32) -> AnyView {
    view! {
        <div
            role="img"
            aria-label=format!("Image to come: {alt}")
            class="mx-auto flex w-full flex-col items-center justify-center gap-2 rounded-sm border border-dashed border-white/15 bg-[repeating-linear-gradient(135deg,rgba(255,255,255,0.025)_0_12px,transparent_12px_24px)] p-6 text-center"
            // The box keeps the figure's proportions but grows to fit its
            // text on a narrow screen; a tall figure narrows to stay within
            // 70% of the viewport's height.
            style=format!(
                "aspect-ratio: {width} / {height}; max-width: calc(70vh * {width} / {height})"
            )
        >
            <Icon icon=IMAGE class="h-6 w-6 text-accent-400/60" />
            <span class=EYEBROW>"Image to come"</span>
            <span class="max-w-xl text-sm leading-[1.6] font-light text-white/55">{alt}</span>
            <span class="font-mono text-[10px] break-all text-white/30">
                {format!("{src} · {width} × {height}")}
            </span>
        </div>
    }
    .into_any()
}

pub fn block_list(blocks: &[&'static ManualBlock]) -> impl IntoView + use<> {
    let ctx = use_manual();
    (!blocks.is_empty()).then(|| {
        let views = blocks
            .iter()
            .map(|block| {
                let label = ctx.applies_to(block.applies_to);
                view! {
                    <div>
                        {label
                            .map(|l| {
                                view! { <p class=cn!("mb-2", APPLIES)>{l}</p> }
                            })}
                        {block_view(block)}
                    </div>
                }
            })
            .collect_view();
        view! { <div class="mt-6 flex flex-col gap-6">{views}</div> }
    })
}
