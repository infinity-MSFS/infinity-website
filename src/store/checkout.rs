//! The checkout: review the worker's quote for the cart, then hand over to a
//! Stripe Checkout Session (Stripe Managed Payments, sold through Link).
//!
//! The worker is the price authority. Review shows its dry-run quote
//! (`POST /v1/website/checkout` with `dryRun`), falling back to the local
//! preview only while that loads or when it fails. Test mode never reaches
//! the request: the items are the cart's edition ids and the token is the
//! real one; while test mode is on the checkout button is disabled.

use infinity_ui::prelude::*;
use leptos::task::spawn_local;
use wasm_bindgen::JsValue;

use super::pricing::{Line, Quote, format_cents};
use super::widgets::{PriceTag, SAVING, Stepper};
use super::{Store, use_store};
use crate::api::{self, CartQuote, CheckoutError, QuoteLine};
use crate::auth::{Auth, use_auth};
use crate::components::EYEBROW;
use crate::nav;
use crate::state::use_catalog;

const STEPS: &[&str] = &["Review", "Redirect"];
const REVIEW: usize = 0;
const REDIRECT: usize = 1;

const PROCESSOR_NOTE: &str = "Payments are processed by Stripe via Link.";

#[component]
pub fn CheckoutModal() -> impl IntoView {
    let store = use_store();
    view! {
        <Modal
            open=store.checkout
            on_close=Callback::new(move |()| store.checkout.set(false))
            title="Checkout"
            description="Secure checkout by Stripe"
            icon=icons::CREDIT_CARD
            width="max-w-2xl"
        >
            // A child component, so its state is created on each open and
            // disposed on close.
            <CheckoutFlow />
        </Modal>
    }
}

/// The worker's dry-run quote for the current cart.
#[derive(Clone, Debug, PartialEq)]
enum ServerQuote {
    /// Not asked for: the cart is empty or nobody is signed in.
    Idle,
    Loading,
    Ready(CartQuote),
    Failed(String),
}

#[component]
fn CheckoutFlow() -> impl IntoView {
    let store = use_store();
    let auth = use_auth();
    let suspended = use_catalog().suspended();
    let local = store.quote();
    let step = RwSignal::new(REVIEW);
    let server = RwSignal::new(ServerQuote::Idle);
    // Bumped per dry run, so a slow answer for an old cart is dropped.
    let generation = RwSignal::new(0u32);
    let pending = RwSignal::new(false);
    let error = RwSignal::new(None::<String>);
    let checkout_url = RwSignal::new(None::<String>);

    // Re-quote whenever the cart or the sign-in changes.
    Effect::new(move |_| {
        let items: Vec<String> = store.cart.with(|c| c.iter().cloned().collect());
        let signed_in = auth.is_authenticated.get();
        let current = generation.get_untracked().wrapping_add(1);
        generation.set(current);
        if items.is_empty() || !signed_in {
            server.set(ServerQuote::Idle);
            return;
        }
        server.set(ServerQuote::Loading);
        spawn_local(async move {
            let Some(token) = auth.token().await else {
                let _ = server.try_set(ServerQuote::Failed(
                    "Your session expired. Sign in again to check out.".into(),
                ));
                return;
            };
            let result = api::cart_checkout(&token, &items, None, None, true).await;
            if generation.try_get_untracked() != Some(current) {
                return;
            }
            let _ = server.try_set(match result {
                Ok(quote) => ServerQuote::Ready(quote),
                Err(err) => ServerQuote::Failed(explain(store, auth, err)),
            });
        });
    });

    let test_mode = store.test_mode;
    let can_pay = Signal::derive(move || {
        !test_mode.get()
            && !pending.get()
            && !suspended.get()
            && auth.is_authenticated.get()
            && server.with(|s| matches!(s, ServerQuote::Ready(q) if !q.lines.is_empty()))
    });

    let continue_to_stripe = Callback::new(move |()| {
        // Test mode is display-only; the button is disabled, this is the
        // belt to its braces.
        if !can_pay.get_untracked() || store.test_mode.get_untracked() {
            return;
        }
        error.set(None);
        // Open the tab now, inside the click: a popup opened after the await
        // below no longer counts as user-initiated and gets blocked. Same as
        // the single-product (Lemon Squeezy) checkout on the product page.
        let tab = window()
            .open_with_url_and_target("", "_blank")
            .ok()
            .flatten();
        if let Some(tab) = &tab {
            let _ = tab.set_opener(&JsValue::NULL);
        }
        let close_tab = move |tab: &Option<web_sys::Window>| {
            if let Some(tab) = tab {
                let _ = tab.close();
            }
        };
        pending.set(true);
        spawn_local(async move {
            let Some(token) = auth.token().await else {
                close_tab(&tab);
                let _ = pending.try_set(false);
                let _ = error.try_set(Some(
                    "Your session expired. Sign in again to continue.".into(),
                ));
                return;
            };
            let items = store.items();
            let user = auth.user.get_untracked();
            let result = api::cart_checkout(
                &token,
                &items,
                user.as_ref().and_then(|u| u.email.clone()),
                user.as_ref().and_then(|u| u.name.clone()),
                false,
            )
            .await;
            let _ = pending.try_set(false);
            match result {
                Ok(CartQuote { url: Some(url), .. }) => {
                    match &tab {
                        Some(tab) => {
                            let _ = tab.location().set_href(&url);
                        }
                        // The browser refused the tab: go there in this one.
                        None => {
                            let _ = window().location().set_href(&url);
                        }
                    }
                    let _ = checkout_url.try_set(Some(url));
                    let _ = step.try_set(REDIRECT);
                }
                Ok(_) => {
                    close_tab(&tab);
                    let _ = error.try_set(Some(
                        "The store didn't return a checkout link. Try again in a moment.".into(),
                    ));
                }
                Err(err) => {
                    close_tab(&tab);
                    let _ = error.try_set(Some(explain(store, auth, err)));
                }
            }
        });
    });

    view! {
        <div class="flex flex-col gap-5">
            <Stepper steps=STEPS current=step />
            {move || {
                if step.get() == REDIRECT {
                    return view! { <Redirect url=checkout_url step=step /> }.into_any();
                }
                view! {
                    <Review local=local server=server />
                    {move || {
                        error
                            .get()
                            .map(|message| {
                                view! { <Alert tone=Tone::Danger icon=icons::CIRCLE_ALERT title=message /> }
                            })
                    }}
                    {move || {
                        suspended
                            .get()
                            .then(|| {
                                view! {
                                    <Alert
                                        tone=Tone::Danger
                                        icon=icons::CIRCLE_ALERT
                                        title="This account has been suspended"
                                        description="It can't buy. Contact support if you think this is a mistake."
                                    />
                                }
                            })
                    }}
                    <div class="flex flex-col gap-3 border-t border-white/10 pt-4">
                        {move || {
                            if !auth.is_authenticated.get() {
                                return view! {
                                    <Button
                                        variant=Variant::Solid
                                        icon=icons::LOG_IN
                                        full_width=true
                                        on_click=Callback::new(move |()| auth.login())
                                    >
                                        "Sign in to check out"
                                    </Button>
                                }
                                    .into_any();
                            }
                            view! {
                                <Button
                                    variant=Variant::Solid
                                    size=Size::Lg
                                    trailing_icon=icons::EXTERNAL_LINK
                                    full_width=true
                                    loading=pending
                                    disabled=Signal::derive(move || !can_pay.get())
                                    on_click=continue_to_stripe
                                >
                                    "Continue to secure checkout"
                                </Button>
                            }
                                .into_any()
                        }}
                        <Show when=move || test_mode.get()>
                            <p class="text-center text-xs text-amber-200/90">
                                "Turn off test mode to check out."
                            </p>
                        </Show>
                        <p class="text-center text-xs text-white/40">
                            "Once an aircraft is downloaded or unlocked, the sale is final. Faulty aircraft may be refunded. "
                            <a
                                href=nav::LEGAL_REFUNDS
                                target="_blank"
                                class="text-white/60 underline underline-offset-2 hover:text-white/80"
                            >
                                "Refund policy"
                            </a>
                        </p>
                        <p class="flex items-center justify-center gap-1.5 text-xs text-white/40">
                            <Icon icon=icons::SHIELD_CHECK class="h-3.5 w-3.5" />
                            {PROCESSOR_NOTE}
                        </p>
                    </div>
                }
                    .into_any()
            }}
        </div>
    }
}

/// What to tell the buyer about a failed checkout call, with any follow-up
/// it needs.
fn explain(store: Store, auth: Auth, err: CheckoutError) -> String {
    match err.code.as_str() {
        "already_owned" => {
            // The token in hand is stale. Refresh it, then drop what the
            // account owns from the cart; that re-quotes.
            spawn_local(async move {
                auth.refresh_entitlements(true).await;
                store.prune_owned();
            });
            "You already own something in your cart. We've refreshed your library and taken it out of the cart.".into()
        }
        "rate_limited" => {
            "Too many checkout attempts. Try again tomorrow, or contact support.".into()
        }
        "auth_forbidden" | "suspended" | "banned" => {
            if err.message.is_empty() {
                "This account has been suspended. Contact support if you think this is a mistake."
                    .into()
            } else {
                err.message
            }
        }
        "product_unknown" => {
            "Something in your cart is no longer sold. Remove it and try again.".into()
        }
        "network" => "Couldn't reach the store. Check your connection and try again.".into(),
        _ => err.message,
    }
}

#[component]
fn Review(local: Memo<Quote>, server: RwSignal<ServerQuote>) -> impl IntoView {
    let store = use_store();
    move || {
        if local.with(Quote::is_empty) && server.with(|s| !matches!(s, ServerQuote::Ready(_))) {
            return view! { <p class="py-6 text-center text-white/50">"Your cart is empty."</p> }
                .into_any();
        }
        match server.get() {
            ServerQuote::Ready(quote) => {
                let changed = local.with(|l| {
                    l.total_cents != quote.total_cents || l.subtotal_cents != quote.subtotal_cents
                });
                let names = |ids: &[String]| -> Vec<String> {
                    store.catalog.with_untracked(|c| {
                        ids.iter()
                            .map(|id| c.edition(id).map_or_else(|| id.clone(), |e| e.name.clone()))
                            .collect()
                    })
                };
                let rows: Vec<Row> = quote
                    .lines
                    .iter()
                    .map(|line: &QuoteLine| Row {
                        name: line.name.clone(),
                        children: if line.kind == "bundle" {
                            names(&line.includes)
                        } else {
                            Vec::new()
                        },
                        price_cents: line.price_cents,
                        list_cents: line.list_cents,
                    })
                    .collect();
                view! {
                    {changed
                        .then(|| {
                            view! {
                                <Alert
                                    tone=Tone::Info
                                    icon=icons::INFO
                                    title="Prices confirmed by the store"
                                    description="These differ from the cart preview. They're what you'll pay."
                                />
                            }
                        })}
                    {quote
                        .lines
                        .is_empty()
                        .then(|| {
                            view! {
                                <p class="py-2 text-center text-sm text-white/50">
                                    "Nothing in your cart needs paying for."
                                </p>
                            }
                        })}
                    <Lines
                        rows=rows
                        subtotal=quote.subtotal_cents
                        savings=quote.savings_cents
                        total=quote.total_cents
                    />
                }
                    .into_any()
            }
            state => {
                let q = local.get();
                let rows: Vec<Row> = q
                    .lines
                    .iter()
                    .map(|line| Row {
                        name: line.name().to_owned(),
                        children: match line {
                            Line::Edition(_) => Vec::new(),
                            Line::Bundle { children, .. } => {
                                children.iter().map(|c| c.edition.name.clone()).collect()
                            }
                        },
                        price_cents: line.price_cents(),
                        list_cents: line.list_cents(),
                    })
                    .collect();
                view! {
                    {match state {
                        ServerQuote::Loading => {
                            view! {
                                <p class=cn!("flex items-center gap-2", EYEBROW)>
                                    <Spinner size=Size::Xs />
                                    "Confirming prices with the store…"
                                </p>
                            }
                                .into_any()
                        }
                        ServerQuote::Failed(message) => {
                            view! {
                                <Alert
                                    tone=Tone::Warning
                                    icon=icons::CIRCLE_ALERT
                                    title="Couldn't confirm prices"
                                    description=message
                                />
                            }
                                .into_any()
                        }
                        _ => ().into_any(),
                    }}
                    <div class="opacity-70">
                        <Lines
                            rows=rows
                            subtotal=q.subtotal_cents
                            savings=q.savings_cents()
                            total=q.total_cents
                        />
                    </div>
                }
                .into_any()
            }
        }
    }
}

struct Row {
    name: String,
    children: Vec<String>,
    price_cents: u32,
    list_cents: u32,
}

#[component]
fn Lines(rows: Vec<Row>, subtotal: u32, savings: u32, total: u32) -> impl IntoView {
    view! {
        <div>
            <ul class="divide-y divide-white/10 border-y border-white/10">
                {rows
                    .into_iter()
                    .map(|row| {
                        view! {
                            <li class="flex items-start justify-between gap-4 py-3">
                                <div>
                                    <p class="font-medium text-white">{row.name}</p>
                                    {(!row.children.is_empty())
                                        .then(|| {
                                            view! {
                                                <p class="text-xs text-white/45">
                                                    {row.children.join(" + ")}
                                                </p>
                                            }
                                        })}
                                </div>
                                <PriceTag cents=row.price_cents list_cents=row.list_cents size=Size::Sm />
                            </li>
                        }
                    })
                    .collect_view()}
            </ul>
            <dl class="mt-4 space-y-1.5 text-sm">
                <div class="flex justify-between text-white/55">
                    <dt>"Subtotal"</dt>
                    <dd>{format_cents(subtotal)}</dd>
                </div>
                {(savings > 0)
                    .then(|| {
                        view! {
                            <div class=cn!("flex justify-between", SAVING)>
                                <dt>"Savings"</dt>
                                <dd>{format!("−{}", format_cents(savings))}</dd>
                            </div>
                        }
                    })}
                <div class="flex items-baseline justify-between pt-1">
                    <dt class=EYEBROW>"Total"</dt>
                    <dd class="text-xl font-light text-white">{format_cents(total)}</dd>
                </div>
            </dl>
        </div>
    }
}

#[component]
fn Redirect(url: RwSignal<Option<String>>, step: RwSignal<usize>) -> impl IntoView {
    let store = use_store();
    view! {
        <div class="flex flex-col items-center gap-4 py-6 text-center">
            <div class="flex h-12 w-12 items-center justify-center rounded-full border border-accent-400/40 bg-accent-400/10 text-accent-300">
                <Icon icon=icons::EXTERNAL_LINK class="h-6 w-6" />
            </div>
            <h3 class="text-2xl font-light tracking-tight text-white">"Finish in the Stripe tab"</h3>
            <p class="max-w-md text-sm font-light text-white/60">
                "Your secure checkout opened in a new tab. Once payment goes through there, your purchase is added to this account and that tab shows what you got."
            </p>
            <p class="text-xs text-white/40">{PROCESSOR_NOTE}</p>
            <div class="flex flex-wrap justify-center gap-3">
                {move || {
                    url.get()
                        .map(|href| {
                            view! {
                                <Button
                                    variant=Variant::Solid
                                    icon=icons::EXTERNAL_LINK
                                    href=href
                                    target="_blank"
                                >
                                    "Open checkout again"
                                </Button>
                            }
                        })
                }}
                <Button variant=Variant::Ghost on_click=Callback::new(move |()| step.set(REVIEW))>
                    "Back to review"
                </Button>
                <Button
                    variant=Variant::Ghost
                    on_click=Callback::new(move |()| store.checkout.set(false))
                >
                    "Close"
                </Button>
            </div>
        </div>
    }
}
