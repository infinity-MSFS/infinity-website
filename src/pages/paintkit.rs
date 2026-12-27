//! `/aircraft/dc-10/paintkit`: where painters get the DC-10 paint kit. Linked
//! from the docs page and the DC-10 family's Support section.
//!
//! The kit is uploaded in the manager (Developer → Paint kit) and comes from
//! the worker, so a new one needs no site deploy. The worker decides who gets
//! it: everyone once the DC-10 is on the storefront (`comingSoon` or not), developers and beta
//! testers before that. Everyone else sees "coming soon".

use infinity_ui::prelude::*;
use leptos::task::spawn_local;

use crate::api::{self, PaintKit};
use crate::auth::use_auth;
use crate::components::{EYEBROW, HoverRule, SectionLabel};
use crate::nav;

/// The worker's id for the DC-10.
const PRODUCT: &str = "aerodynamics-dc10";

/// The paint kit page for a product, by catalog slug.
pub fn link_for(slug: &str) -> Option<&'static str> {
    matches!(slug, "dc-10" | "kc-10" | "md-10").then_some(nav::DC10_PAINTKIT)
}

#[component]
pub fn Dc10PaintKit() -> impl IntoView {
    let auth = use_auth();
    // `None` until the worker answers.
    let kit = RwSignal::new(None::<Result<Option<PaintKit>, String>>);
    Effect::new(move |_| {
        if auth.loading.get() {
            return;
        }
        let signed_in = auth.is_authenticated.get();
        spawn_local(async move {
            let token = if signed_in { auth.token().await } else { None };
            // The page may be gone by now.
            let _ = kit.try_set(Some(api::paint_kit(PRODUCT, token.as_deref()).await));
        });
    });

    view! {
        <AnimatedPage class="relative z-10 min-h-screen text-white">
            <div class="mx-auto max-w-6xl px-6 py-10 md:px-10 md:py-14">
                <header class="mb-16 max-w-3xl">
                    <p class=cn!("mb-10 flex flex-wrap gap-x-3", EYEBROW)>
                        <a href=nav::AIRCRAFT class="uppercase transition-colors hover:text-accent-300">
                            "Infinity / Aircraft"
                        </a>
                        <span class="text-white/25">"/"</span>
                        <span class="text-white/80">"DC-10 Paint Kit"</span>
                    </p>
                    <h1 class="text-5xl leading-[1.02] font-extralight tracking-tight md:text-7xl">
                        "DC-10"
                        <br />
                        <span class="font-semibold text-accent-300">"Paint Kit."</span>
                    </h1>
                    <p class="mt-8 max-w-xl border-l border-accent-400/40 pl-5 text-base leading-relaxed font-light text-white/65 md:text-lg">
                        "Paint your own liveries for the DC-10 in Microsoft Flight Simulator 2024."
                    </p>
                </header>

                <section>
                    <SectionLabel num="01" label="Download" />
                    {move || match kit.get() {
                        None => {
                            view! { <p class=cn!("border-y border-white/10 py-8", EYEBROW)>"Checking…"</p> }
                                .into_any()
                        }
                        Some(Ok(Some(kit))) => view! { <DownloadRow kit=kit /> }.into_any(),
                        Some(Ok(None)) => view! { <ComingSoon /> }.into_any(),
                        Some(Err(message)) => {
                            view! {
                                <div class="border-y border-white/10 py-8">
                                    <p class="text-sm font-light text-white/65">
                                        "Couldn't check for the paint kit. Reload the page to try again."
                                    </p>
                                    <p class="mt-2 text-xs font-light text-red-300">{message}</p>
                                </div>
                            }
                                .into_any()
                        }
                    }}
                </section>

                <section class="mt-20">
                    <SectionLabel num="02" label="Painting help" />
                    <div class="border-b border-white/10">
                        <a
                            href=nav::DISCORD_URL
                            target="_blank"
                            rel="noopener noreferrer"
                            class="group relative grid gap-2 border-t border-white/10 py-5 transition-colors hover:bg-white/[0.03] md:grid-cols-[14rem_1fr_auto] md:items-center md:gap-8"
                        >
                            <HoverRule />
                            <h2 class="text-base font-medium">"Discord Server"</h2>
                            <p class="text-sm font-light text-white/55">
                                "Ask questions and show us what you've painted."
                            </p>
                            <span class="inline-flex items-center gap-2 text-sm font-medium">
                                "Join Discord"
                                <Icon icon=icons::ARROW_UP_RIGHT class="h-3.5 w-3.5" />
                            </span>
                        </a>
                    </div>
                </section>
            </div>
        </AnimatedPage>
    }
}

#[component]
fn DownloadRow(kit: PaintKit) -> impl IntoView {
    let preview = kit.preview;
    view! {
        <a
            href=kit.url
            target="_blank"
            rel="noopener noreferrer"
            class="group relative flex flex-wrap items-center justify-between gap-x-8 gap-y-4 border-y border-white/10 py-8 transition-colors hover:bg-white/[0.03]"
        >
            <HoverRule />
            <span>
                <span class=cn!(
                    "mb-2 block font-mono text-[11px] tracking-[0.2em] uppercase",
                    if preview { "text-amber-300/90" } else { "text-accent-400/80" },
                )>{if preview { "Preview" } else { "Available now" }}</span>
                <span class="block text-2xl font-medium tracking-tight">"DC-10 Paint Kit"</span>
                <span class="mt-2 block text-sm font-light text-white/55">
                    {format!("Version {} · {}", kit.version, size_label(kit.size))}
                </span>
            </span>
            <span class="inline-flex items-center gap-2 text-sm font-medium">
                <Icon icon=icons::DOWNLOAD class="h-4 w-4" />
                "Download"
            </span>
        </a>
    }
}

#[component]
fn ComingSoon() -> impl IntoView {
    view! {
        <div class="border-y border-white/10 py-8">
            <p class="mb-2 font-mono text-[11px] tracking-[0.2em] text-white/40 uppercase">
                "Coming soon"
            </p>
            <p class="max-w-xl text-sm leading-relaxed font-light text-white/65">
                "The paint kit isn't available yet. It will be here to download when it is, and we'll announce it on Discord."
            </p>
        </div>
    }
}

/// Bytes as "850 MB" or "2.4 GB".
fn size_label(bytes: u64) -> String {
    let mb = bytes as f64 / (1024.0 * 1024.0);
    if mb >= 1024.0 {
        format!("{:.1} GB", mb / 1024.0)
    } else {
        format!("{:.0} MB", mb.max(1.0))
    }
}

#[cfg(test)]
mod tests {
    use super::size_label;

    #[test]
    fn sizes() {
        assert_eq!(size_label(10), "1 MB");
        assert_eq!(size_label(850 << 20), "850 MB");
        assert_eq!(size_label(2458 << 20), "2.4 GB");
    }
}
