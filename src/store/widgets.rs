//! Small pieces the store needs that infinity-ui doesn't have.

use infinity_ui::prelude::*;

use super::pricing::{format_cents, format_price};

/// Savings read green. infinity-ui has no success tone, so it's spelled here.
pub const SAVING: &str = "text-emerald-300";

/// A price, with the list price struck through beside it when it's lower.
#[component]
pub fn PriceTag(
    #[prop(into)] cents: Signal<u32>,
    #[prop(into, optional)] list_cents: Option<Signal<u32>>,
    #[prop(optional)] size: Size,
    #[prop(into, optional)] class: String,
) -> impl IntoView {
    let (main, struck) = match size {
        Size::Lg => ("text-3xl font-light tracking-tight", "text-base"),
        Size::Sm => ("text-sm", "text-xs"),
        _ => ("text-lg font-light", "text-sm"),
    };
    view! {
        <span class=cn!("inline-flex items-baseline gap-2 whitespace-nowrap", class)>
            {move || {
                list_cents
                    .map(|list| list.get())
                    .filter(|list| *list > cents.get())
                    .map(|list| {
                        view! {
                            <span class=cn!("font-light text-white/40 line-through", struck)>
                                {format_cents(list)}
                            </span>
                        }
                    })
            }}
            <span class=cn!("text-white", main)>{move || format_price(cents.get())}</span>
        </span>
    }
}

/// A horizontal step indicator. `current` indexes `steps`; earlier steps show
/// as done.
#[component]
pub fn Stepper(
    steps: &'static [&'static str],
    #[prop(into)] current: Signal<usize>,
    #[prop(into, optional)] class: String,
) -> impl IntoView {
    view! {
        <ol class=cn!("flex items-center gap-2", class) aria-label="Checkout progress">
            {steps
                .iter()
                .enumerate()
                .map(|(i, label)| {
                    let state = move || current.get().cmp(&i);
                    view! {
                        <li
                            class="flex min-w-0 flex-1 items-center gap-2"
                            aria-current=move || (state().is_eq()).then_some("step")
                        >
                            <span class=move || {
                                cn!(
                                    "flex h-6 w-6 shrink-0 items-center justify-center rounded-full border font-mono text-[11px]",
                                    match state() {
                                        std::cmp::Ordering::Greater => "border-accent-400/60 bg-accent-400/20 text-accent-200",
                                        std::cmp::Ordering::Equal => "border-accent-300 text-accent-300",
                                        std::cmp::Ordering::Less => "border-white/15 text-white/35",
                                    },
                                )
                            }>
                                {move || {
                                    if state().is_gt() {
                                        view! { <Icon icon=icons::CHECK class="h-3 w-3" /> }.into_any()
                                    } else {
                                        view! { <span>{i + 1}</span> }.into_any()
                                    }
                                }}
                            </span>
                            <span class=move || {
                                cn!(
                                    "hidden truncate font-mono text-[10px] tracking-[0.2em] uppercase sm:inline",
                                    if state().is_lt() { "text-white/35" } else { "text-white/80" },
                                )
                            }>{*label}</span>
                            {(i + 1 < steps.len())
                                .then(|| view! { <span class="h-px flex-1 bg-white/10"></span> })}
                        </li>
                    }
                })
                .collect_view()}
        </ol>
    }
}

/// Developer-only notice that the store isn't public yet. Renders nothing once
/// [`super::use_public`] is on.
#[component]
pub fn PreviewNotice(#[prop(into, optional)] class: String) -> impl IntoView {
    let public = super::use_public();
    move || {
        (!public.get()).then(|| {
        let class = class.clone();
        view! {
            <Alert
                tone=Tone::Dev
                icon=icons::FLASK_CONICAL
                title="Store preview: developers only"
                description="Not public yet. Checkout is real: it opens Stripe and charges the card you use."
                class=class
            />
        }
    })
    }
}
