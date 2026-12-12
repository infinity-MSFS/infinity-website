use infinity_ui::Side;
use infinity_ui::prelude::*;

use super::catalog::Edition;
use super::pricing::{EditionLine, Line, Upsell, format_cents};
use super::widgets::{PriceTag, SAVING};
use super::{use_enabled, use_store};
use crate::components::EYEBROW;
use crate::nav;

/// The nav's cart button with its count. Only while the store is enabled.
#[component]
pub fn CartButton(#[prop(optional)] inline: bool) -> impl IntoView {
    let enabled = use_enabled();
    let store = use_store();
    let quote = store.quote();
    let count = Signal::derive(move || quote.with(|q| q.item_count()));
    let open = move |_| store.drawer.set(true);

    move || {
        if !enabled.get() {
            return None;
        }
        Some(if inline {
            view! {
                <button
                    type="button"
                    on:click=open
                    class="flex w-full items-center gap-2 rounded-lg px-3 py-2.5 text-base font-medium text-slate-300 transition-colors hover:bg-white/[0.05] hover:text-white"
                >
                    <Icon icon=icons::SHOPPING_CART class="h-4 w-4" />
                    "Cart"
                    <span class="ml-auto font-mono text-xs text-accent-300">
                        {move || count.get()}
                    </span>
                </button>
            }
                .into_any()
        } else {
            view! {
                <Tooltip text="Cart" placement=Placement::Bottom>
                    <button
                        type="button"
                        on:click=open
                        aria-label=move || format!("Cart, {} items", count.get())
                        class="relative inline-flex h-9 w-9 items-center justify-center rounded-lg text-white/60 transition-colors hover:bg-white/[0.06] hover:text-white"
                    >
                        <Icon icon=icons::SHOPPING_CART class="h-[18px] w-[18px]" />
                        <Show when=move || { count.get() > 0 }>
                            <span class="absolute -top-0.5 -right-0.5 flex h-4 min-w-4 items-center justify-center rounded-full bg-accent-400 px-1 font-mono text-[10px] leading-none text-black">
                                {move || count.get()}
                            </span>
                        </Show>
                    </button>
                </Tooltip>
            }
                .into_any()
        })
    }
}

/// "Add to cart" for a catalog product that is a store edition, shown next
/// to the product's own Purchase button. Renders nothing while the store is
/// disabled.
#[component]
pub fn AddToCart(#[prop(into)] slug: String) -> impl IntoView {
    let enabled = use_enabled();
    let public = super::use_public();
    let store = use_store();
    let owned = store.owned();
    let edition = Memo::new(move |_| {
        store
            .catalog
            .with(|c| c.edition_for_slug(&slug).filter(|e| !e.is_free()).cloned())
    });

    move || {
        let edition: Edition = edition.get().filter(|_| enabled.get())?;
        let id = StoredValue::new(edition.id.clone());
        let entitlement = edition.entitlement.clone();
        let in_cart = Signal::derive(move || id.with_value(|id| store.contains(id)));
        let is_owned = Signal::derive(move || owned.with(|o| o.contains(&entitlement)));
        Some(view! {
            <div class="mt-3 flex items-center gap-3 rounded-sm border border-dashed border-violet-400/30 px-3 py-2.5">
                {move || (!public.get())
                    .then(|| {
                        view! {
                            <Badge tone=Tone::Dev icon=icons::FLASK_CONICAL squared=true>
                                "Preview"
                            </Badge>
                        }
                    })}
                <PriceTag cents=edition.price_cents size=Size::Sm />
                <span class="flex-1"></span>
                {move || {
                    if is_owned.get() {
                        view! {
                            <Button variant=Variant::Glass size=Size::Sm icon=icons::CIRCLE_CHECK disabled=true>
                                "Owned"
                            </Button>
                        }
                            .into_any()
                    } else if in_cart.get() {
                        view! {
                            <Button
                                variant=Variant::Glass
                                size=Size::Sm
                                icon=icons::CHECK
                                on_click=Callback::new(move |()| store.drawer.set(true))
                            >
                                "In cart — view"
                            </Button>
                        }
                            .into_any()
                    } else {
                        view! {
                            <Button
                                variant=Variant::Soft
                                size=Size::Sm
                                icon=icons::SHOPPING_CART
                                on_click=Callback::new(move |()| {
                                    id.with_value(|id| store.add(&[id.as_str()]))
                                })
                            >
                                "Add to cart"
                            </Button>
                        }
                            .into_any()
                    }
                }}
            </div>
        })
    }
}

/// The right-hand cart drawer. Mount once, while the store is enabled.
#[component]
pub fn CartDrawer() -> impl IntoView {
    let store = use_store();
    let quote = store.quote();
    let go = nav::use_go();

    let checkout = Callback::new(move |()| {
        // Close first: the drawer treats a press inside the modal as outside.
        store.drawer.set(false);
        store.checkout.set(true);
    });
    let browse = Callback::new(move |()| {
        store.drawer.set(false);
        go.run(nav::AIRCRAFT.to_string());
    });

    view! {
        <Drawer
            open=store.drawer
            on_close=Callback::new(move |()| store.drawer.set(false))
            side=Side::Right
            title="Cart"
            size="h-full w-full max-w-md"
        >
            {move || {
                if quote.with(|q| q.is_empty()) {
                    return view! {
                        <EmptyState
                            title="Your cart is empty"
                            description="Pick an edition or a bundle from the aircraft pages."
                            icon=icons::SHOPPING_CART
                        >
                            <Button variant=Variant::Soft on_click=browse>
                                "Browse aircraft"
                            </Button>
                        </EmptyState>
                    }
                        .into_any();
                }
                let q = quote.get();
                view! {
                    <div class="flex flex-col gap-5">
                        <ul class="divide-y divide-white/10 border-y border-white/10">
                            {q
                                .lines
                                .iter()
                                .cloned()
                                .map(|line| view! { <CartLine line=line /> })
                                .collect_view()}
                        </ul>

                        {q
                            .upsells
                            .iter()
                            .cloned()
                            .map(|upsell| view! { <UpsellCard upsell=upsell /> })
                            .collect_view()}

                        <dl class="space-y-2 text-sm">
                            <TotalRow label="Subtotal" value=format_cents(q.subtotal_cents) />
                            {(q.bundle_savings_cents > 0)
                                .then(|| {
                                    view! {
                                        <TotalRow
                                            label="Bundle savings"
                                            value=format!("−{}", format_cents(q.bundle_savings_cents))
                                            class=SAVING
                                        />
                                    }
                                })}
                            {(q.owner_savings_cents > 0)
                                .then(|| {
                                    view! {
                                        <TotalRow
                                            label="Owner discount"
                                            value=format!("−{}", format_cents(q.owner_savings_cents))
                                            class=SAVING
                                        />
                                    }
                                })}
                            <div class="flex items-baseline justify-between border-t border-white/10 pt-3">
                                <dt class=EYEBROW>"Total"</dt>
                                <dd class="text-2xl font-light tracking-tight text-white">
                                    {format_cents(q.total_cents)}
                                </dd>
                            </div>
                        </dl>

                        <Button
                            variant=Variant::Solid
                            size=Size::Lg
                            icon=icons::CREDIT_CARD
                            full_width=true
                            on_click=checkout
                        >
                            "Checkout"
                        </Button>
                        <p class="text-center text-xs text-white/40">
                            "Payments are processed by Stripe via Link."
                        </p>
                    </div>
                }
                    .into_any()
            }}
        </Drawer>
    }
}

#[component]
fn TotalRow(
    label: &'static str,
    value: String,
    #[prop(optional)] class: &'static str,
) -> impl IntoView {
    view! {
        <div class=cn!("flex items-baseline justify-between", class)>
            <dt class=cn!("font-light", if class.is_empty() { "text-white/55" } else { "" })>{label}</dt>
            <dd class=cn!(if class.is_empty() { "text-white/80" } else { "" })>{value}</dd>
        </div>
    }
}

#[component]
fn CartLine(line: Line) -> impl IntoView {
    let store = use_store();
    match line {
        Line::Edition(EditionLine {
            edition,
            price_cents,
            list_cents,
        }) => {
            let family = store
                .catalog
                .with_untracked(|c| c.family(&edition.family).map(|f| f.name.clone()))
                .unwrap_or_default();
            let id = edition.id.clone();
            view! {
                <li class="flex items-start gap-3 py-4">
                    <div class="min-w-0 flex-1">
                        <p class="font-medium text-white">{edition.name.clone()}</p>
                        <p class="font-mono text-[11px] text-white/40">{family}</p>
                    </div>
                    <PriceTag cents=price_cents list_cents=list_cents size=Size::Sm />
                    <IconButton
                        icon=icons::TRASH_2
                        label=format!("Remove {}", edition.name)
                        size=Size::Sm
                        on_click=Callback::new(move |()| store.remove(&[id.as_str()]))
                    />
                </li>
            }
            .into_any()
        }
        Line::Bundle { bundle, children } => {
            let list: u32 = children.iter().map(|c| c.list_cents).sum();
            let saving = list.saturating_sub(bundle.price_cents);
            let editions = bundle.editions.clone();
            view! {
                <li class="py-4">
                    <div class="flex items-start gap-3">
                        <div class="min-w-0 flex-1">
                            <div class="flex items-center gap-2">
                                <p class="font-medium text-white">{bundle.name.clone()}</p>
                                <Badge size=Size::Sm>"Bundle"</Badge>
                            </div>
                        </div>
                        <PriceTag cents=bundle.price_cents list_cents=list size=Size::Sm />
                        <IconButton
                            icon=icons::TRASH_2
                            label=format!("Remove {}", bundle.name)
                            size=Size::Sm
                            on_click=Callback::new(move |()| store.remove(&editions))
                        />
                    </div>
                    <ul class="mt-2 ml-1 space-y-1 border-l border-white/10 pl-3">
                        {children
                            .into_iter()
                            .map(|child| {
                                let id = child.edition.id.clone();
                                view! {
                                    <li class="group flex items-center gap-2 text-xs text-white/55">
                                        <span class="flex-1">{child.edition.name.clone()}</span>
                                        <span class="text-white/40">{format_cents(child.list_cents)}</span>
                                        <button
                                            type="button"
                                            aria-label=format!("Remove {}", child.edition.name)
                                            title="Remove (breaks the bundle)"
                                            on:click=move |_| store.remove(&[id.as_str()])
                                            class="rounded p-0.5 text-white/30 transition-colors hover:text-white"
                                        >
                                            <Icon icon=icons::X class="h-3 w-3" />
                                        </button>
                                    </li>
                                }
                            })
                            .collect_view()}
                    </ul>
                    <p class=cn!("mt-2 text-xs", SAVING)>
                        {format!("Bundle saving −{}", format_cents(saving))}
                    </p>
                </li>
            }
                .into_any()
        }
    }
}

#[component]
fn UpsellCard(upsell: Upsell) -> impl IntoView {
    let store = use_store();
    let names = upsell
        .missing
        .iter()
        .map(|e| e.name.as_str())
        .collect::<Vec<_>>()
        .join(" + ");
    let ids: Vec<String> = upsell.missing.iter().map(|e| e.id.clone()).collect();
    view! {
        <div class="rounded-sm border border-accent-400/40 bg-accent-400/[0.06] p-4">
            <p class="text-sm font-light text-white/80">
                {format!("Add {names} for ")}
                <span class="font-medium text-white">{format_cents(upsell.extra_cents)}</span>
                {format!(" more — complete the {} and ", upsell.bundle.name)}
                <span class=cn!("font-medium", SAVING)>
                    {format!("save {}", format_cents(upsell.saving_cents))}
                </span>
            </p>
            <Button
                variant=Variant::Soft
                size=Size::Sm
                icon=icons::PLUS
                class="mt-3"
                on_click=Callback::new(move |()| store.add(&ids))
            >
                "Add"
            </Button>
        </div>
    }
}
