//! Store home: the store's view of the aircraft listing, grouped by family
//! with a bundles strip.

use infinity_ui::prelude::*;

use super::catalog::{Bundle, Family};
use super::pricing::{self, format_cents, format_price};
use super::widgets::{PriceTag, SAVING};
use super::{TestModeBar, use_store};
use crate::api::AircraftProduct;
use crate::components::{EYEBROW, HoverRule, SectionLabel};
use crate::nav;

/// Hero, families grid and bundles strip, for the families whose products are
/// in `products`. Products no family covers are left to the caller.
#[component]
pub fn StoreHome(#[prop(into)] products: Signal<Vec<AircraftProduct>>) -> impl IntoView {
    let store = use_store();
    let public = super::use_public();
    let families = Memo::new(move |_| {
        store.catalog.with(|catalog| {
            products.with(|products| {
                catalog
                    .families
                    .iter()
                    .filter_map(|family| {
                        let lead = products
                            .iter()
                            .find(|p| p.slug == family.lead_slug)
                            .or_else(|| {
                                products.iter().find(|p| {
                                    catalog
                                        .edition_for_slug(&p.slug)
                                        .is_some_and(|e| e.family == family.id)
                                })
                            })?;
                        Some((family.clone(), lead.clone()))
                    })
                    .collect::<Vec<_>>()
            })
        })
    });
    let featured = Memo::new(move |_| {
        families.with(|f| f.iter().find(|(family, _)| family.family_page).cloned())
    });
    let bundles = Memo::new(move |_| {
        families.with(|f| {
            store.catalog.with(|c| {
                f.iter()
                    .filter(|(family, _)| !family.coming_soon)
                    .flat_map(|(family, _)| c.family_bundles(family).cloned().collect::<Vec<_>>())
                    .collect::<Vec<Bundle>>()
            })
        })
    });

    view! {
        <div class="flex flex-col gap-20">
            <TestModeBar />
            {move || featured.get().map(|(family, lead)| view! { <Hero family=family lead=lead /> })}

            <section>
                {move || (!public.get())
                    .then(|| {
                        view! {
                            <div class="mb-6 flex items-center gap-3">
                                <Badge tone=Tone::Dev icon=icons::FLASK_CONICAL squared=true>
                                    "Store preview"
                                </Badge>
                                <span class="text-xs text-white/40">
                                    "Developers only until launch. Checkout is real."
                                </span>
                            </div>
                        }
                    })}
                <SectionLabel num="01" label="Families" />
                <div class="grid gap-x-10 gap-y-14 md:grid-cols-2">
                    {move || {
                        families
                            .get()
                            .into_iter()
                            .map(|(family, lead)| view! { <FamilyCard family=family lead=lead /> })
                            .collect_view()
                    }}
                </div>
            </section>

            <Show when=move || bundles.with(|b| !b.is_empty())>
                <section>
                    <SectionLabel num="02" label="Bundles" />
                    <div class="flex flex-col gap-4">
                        {move || {
                            bundles
                                .get()
                                .into_iter()
                                .map(|bundle| view! { <BundleStrip bundle=bundle /> })
                                .collect_view()
                        }}
                    </div>
                </section>
            </Show>
        </div>
    }
}

fn family_href(family: &Family, lead: &AircraftProduct) -> String {
    let slug = if family.family_page {
        family.lead_slug.as_str()
    } else {
        lead.slug.as_str()
    };
    format!("{}/{}", nav::AIRCRAFT, slug)
}

fn badges(family: &Family) -> impl IntoView + use<> {
    family
        .badges
        .iter()
        .cloned()
        .map(|b| {
            view! {
                <Badge tone=Tone::Dev squared=true>
                    {b}
                </Badge>
            }
        })
        .collect_view()
}

#[component]
fn Hero(family: Family, lead: AircraftProduct) -> impl IntoView {
    let go = nav::use_go();
    let store = use_store();
    let href = family_href(&family, &lead);
    let from = store.catalog.with_untracked(|c| c.lowest_cents(&family));
    view! {
        <section class="grid items-center gap-10 rounded-sm border border-white/10 bg-white/[0.02] p-6 md:grid-cols-[1.2fr_1fr] md:p-8">
            <div class="relative aspect-[16/9] overflow-hidden rounded-sm border border-white/10 bg-white/5">
                <img src=lead.card_image.clone() alt=family.name.clone() class="h-full w-full object-cover" />
            </div>
            <div>
                <div class="mb-5 flex flex-wrap gap-2">{badges(&family)}</div>
                <p class=cn!("mb-3", EYEBROW)>"Featured family"</p>
                <h2 class="text-4xl font-extralight tracking-tight md:text-5xl">{family.name.clone()}</h2>
                <p class="mt-4 border-l border-accent-400/40 pl-5 text-sm leading-relaxed font-light text-white/65">
                    {family.description.clone()}
                </p>
                <p class="mt-6 font-mono text-[11px] tracking-[0.2em] text-white/50 uppercase">
                    {(!family.coming_soon).then_some("From ")}
                    <span class="text-accent-300">
                        {if family.coming_soon { "Coming soon".into() } else { format_price(from) }}
                    </span>
                </p>
                <Button
                    variant=Variant::Solid
                    trailing_icon=icons::ARROW_RIGHT
                    class="mt-6"
                    on_click=Callback::new(move |()| go.run(href.clone()))
                >
                    {if family.coming_soon { "See the editions" } else { "Choose your edition" }}
                </Button>
            </div>
        </section>
    }
}

#[component]
fn FamilyCard(family: Family, lead: AircraftProduct) -> impl IntoView {
    let go = nav::use_go();
    let store = use_store();
    let href = family_href(&family, &lead);
    let (saving, from, chips) = store.catalog.with_untracked(|c| {
        (
            c.family_bundles(&family)
                .map(|b| c.bundle_saving_cents(b))
                .max()
                .filter(|s| *s > 0 && !family.coming_soon),
            c.lowest_cents(&family),
            c.family_editions(&family)
                .map(|e| {
                    if family.coming_soon {
                        e.chip.clone()
                    } else {
                        format!("{} · {}", e.chip, format_price(e.price_cents))
                    }
                })
                .collect::<Vec<_>>(),
        )
    });
    let developer = Some(lead.developer.clone())
        .filter(|d| !d.is_empty())
        .unwrap_or_else(|| family.developer.clone());

    view! {
        <button type="button" on:click=move |_| go.run(href.clone()) class="group flex flex-col text-left">
            <div class="relative aspect-[16/9] overflow-hidden rounded-sm border border-white/10 bg-white/5">
                <img
                    src=lead.card_image.clone()
                    alt=family.name.clone()
                    class="h-full w-full object-cover transition-transform duration-700 group-hover:scale-[1.03]"
                />
                {saving
                    .map(|s| {
                        view! {
                            <span class="absolute top-3 left-0 rounded-r-sm bg-accent-400 px-3 py-1 font-mono text-[11px] text-black">
                                {format!("Bundle & save {}", format_cents(s))}
                            </span>
                        }
                    })}
            </div>
            <div class="relative mt-5 flex flex-1 flex-col border-t border-white/10 pt-4">
                <HoverRule />
                <div class="mb-3 flex items-center justify-between font-mono text-[11px]">
                    <span class="text-accent-400/80">
                        {format!("{} editions", family.editions.len())}
                    </span>
                    <span class="text-white/70">
                        {if family.coming_soon {
                            "Coming soon".to_string()
                        } else {
                            format!("From {}", format_price(from))
                        }}
                    </span>
                </div>
                <h2 class="text-2xl font-medium tracking-tight">{family.name.clone()}</h2>
                <p class="mt-1 mb-4 text-sm font-light text-white/45">{developer}</p>
                <div class="mb-5 flex flex-wrap gap-1.5">
                    {chips
                        .into_iter()
                        .map(|chip| {
                            view! {
                                <span class="rounded-sm border border-white/10 bg-white/[0.03] px-2 py-0.5 font-mono text-[11px] text-white/65">
                                    {chip}
                                </span>
                            }
                        })
                        .collect_view()}
                </div>
                <span class="mt-auto flex items-center gap-2 text-sm font-medium text-white">
                    {if family.coming_soon {
                        "See the editions"
                    } else if family.family_page {
                        "Choose your edition"
                    } else {
                        "View details"
                    }}
                    <Icon icon=icons::ARROW_RIGHT class="h-4 w-4 transition-transform group-hover:translate-x-1" />
                </span>
            </div>
        </button>
    }
}

#[component]
fn BundleStrip(bundle: Bundle) -> impl IntoView {
    let store = use_store();
    let owned = store.owned();
    let (list, saving, chips) = store.catalog.with_untracked(|c| {
        (
            c.bundle_list_cents(&bundle),
            c.bundle_saving_cents(&bundle),
            c.bundle_editions(&bundle)
                .map(|e| format!("{} · {}", e.name, format_price(e.price_cents)))
                .collect::<Vec<_>>(),
        )
    });
    let held = StoredValue::new(bundle.clone());
    let offered = Signal::derive(move || {
        store
            .catalog
            .with(|c| owned.with(|o| held.with_value(|b| pricing::bundle_offered(c, b, o))))
    });
    let complete =
        Signal::derive(move || held.with_value(|b| b.editions.iter().all(|id| store.contains(id))));

    view! {
        <div class="flex flex-col gap-5 rounded-sm border border-accent-400/50 bg-accent-400/[0.04] p-5 md:flex-row md:items-center md:gap-8">
            <div class="min-w-0 flex-1">
                <div class="mb-2 flex items-center gap-2">
                    <Badge squared=true icon=icons::SPARKLES>
                        "Best value"
                    </Badge>
                </div>
                <h3 class="text-xl font-medium tracking-tight">{bundle.name.clone()}</h3>
                <div class="mt-3 flex flex-wrap gap-1.5">
                    {chips
                        .into_iter()
                        .map(|chip| {
                            view! {
                                <span class="rounded-sm border border-white/10 bg-white/[0.03] px-2 py-0.5 font-mono text-[11px] text-white/65">
                                    {chip}
                                </span>
                            }
                        })
                        .collect_view()}
                </div>
            </div>
            <div class="flex flex-col items-start gap-1 md:items-end">
                <PriceTag cents=bundle.price_cents list_cents=list size=Size::Lg />
                <span class=cn!("text-xs", SAVING)>{format!("Save {}", format_cents(saving))}</span>
            </div>
            {move || {
                if !offered.get() {
                    return view! {
                        <span class="text-xs text-white/45 md:w-48">
                            "You own part of this bundle, so it isn't offered."
                        </span>
                    }
                        .into_any();
                }
                if complete.get() {
                    return view! {
                        <Button
                            variant=Variant::Glass
                            icon=icons::CHECK
                            on_click=Callback::new(move |()| store.drawer.set(true))
                        >
                            "In cart — view"
                        </Button>
                    }
                        .into_any();
                }
                view! {
                    <Button
                        variant=Variant::Solid
                        icon=icons::SHOPPING_CART
                        on_click=Callback::new(move |()| held.with_value(|b| store.add(&b.editions)))
                    >
                        "Add bundle to cart"
                    </Button>
                }
                    .into_any()
            }}
        </div>
    }
}
