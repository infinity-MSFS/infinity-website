//! The family page: the product detail reorganised around editions and
//! bundles. Shown while the store is enabled; `AircraftDetail` decides when.

use infinity_ui::prelude::*;
use infinity_ui::{Align, Column, MediaGallery, MediaItem, MediaKind};

use super::catalog::{Bundle, Details, Edition, Family, FeatureGroup};
use super::pricing::{self, Quote, format_cents, format_price};
use super::widgets::{PreviewNotice, PriceTag, SAVING};
use super::{TestModeBar, use_store};
use crate::api::AircraftProduct;
use crate::components::{EYEBROW, SectionLabel};
use crate::nav;
use crate::pages::{ProductIntro, ProductSections};
use crate::state::{use_catalog, use_storefront_staff};

/// Section numbers, for the sections after the editions.
const NUMS: [&str; 9] = ["01", "02", "03", "04", "05", "06", "07", "08", "09"];

/// An edition as the page's selector offers it.
#[derive(Clone)]
struct Choice {
    /// The edition's id.
    id: String,
    /// What the package details show for it.
    details: Option<AircraftProduct>,
    /// `details` is the edition's own catalog product, pictures included,
    /// rather than a stand-in ([`stand_in`]).
    own: bool,
}

/// Details for an edition the catalog has no product copy for: the built-in
/// write-up, or failing that what the edition includes, with the family's
/// support links and license terms.
fn stand_in(edition: &Edition, lead: &AircraftProduct) -> AircraftProduct {
    let details = edition.details.clone().unwrap_or_else(|| Details {
        description: Vec::new(),
        // The card also says what an edition leaves out; that isn't a feature.
        features: edition
            .includes
            .iter()
            .filter(|line| !line.starts_with("Does not include"))
            .cloned()
            .collect(),
        specs: Vec::new(),
    });
    AircraftProduct {
        // Decides which aircraft the manual link opens on.
        slug: edition.slug.clone().unwrap_or_else(|| lead.slug.clone()),
        name: edition.name.clone(),
        long_description: details.description,
        features: details.features,
        specs: details.specs,
        // The license then names the edition instead of the lead product.
        eula_product_ref: None,
        ..lead.clone()
    }
}

fn gallery_items(p: &AircraftProduct) -> Vec<MediaItem> {
    let mut items: Vec<MediaItem> = p
        .media
        .iter()
        .map(|m| MediaItem {
            kind: if m.kind == "video" {
                MediaKind::Video
            } else {
                MediaKind::Image
            },
            url: m.url.clone(),
            thumbnail: m.thumbnail.clone(),
            alt: None,
        })
        .collect();
    if items.is_empty() && !p.card_image.is_empty() {
        items.push(MediaItem {
            kind: MediaKind::Image,
            url: p.card_image.clone(),
            thumbnail: None,
            alt: None,
        });
    }
    items
}

#[component]
pub fn FamilyPage(
    family: Family,
    /// The edition id the URL named (`/aircraft/md-10` → `md10`).
    highlight: String,
    /// The catalog product the family's media comes from.
    product: Option<AircraftProduct>,
) -> impl IntoView {
    let go = nav::use_go();
    let store = use_store();
    let owned = store.owned();

    let developer = product
        .as_ref()
        .map(|p| p.developer.clone())
        .filter(|d| !d.is_empty())
        .unwrap_or_else(|| family.developer.clone());

    // This family's slice of the cart, priced on its own for the sticky bar.
    let family_id = StoredValue::new(family.id.clone());
    let selection = Memo::new(move |_| {
        store.catalog.with(|catalog| {
            let items: Vec<String> = store.cart.with(|c| {
                c.iter()
                    .filter(|id| {
                        catalog
                            .edition(id)
                            .is_some_and(|e| family_id.with_value(|f| e.family == *f))
                    })
                    .cloned()
                    .collect()
            });
            owned.with(|o| pricing::price_cart(&items, catalog, o))
        })
    });

    let (editions, bundles, from) = store.catalog.with_untracked(|c| {
        (
            c.family_editions(&family)
                .cloned()
                .collect::<Vec<Edition>>(),
            c.family_bundles(&family).cloned().collect::<Vec<Bundle>>(),
            c.lowest_cents(&family),
        )
    });
    let columns = editions.len() + bundles.len();
    let name = family.name.clone();

    // The selector's choices: every edition the cards below offer. One the
    // catalog has product copy for, on a product the viewer may see, shows
    // that; the others show their built-in write-up.
    let staff = use_storefront_staff().get_untracked();
    let choices: Vec<Choice> = use_catalog().0.value.with_untracked(|products| {
        let products = products.as_deref().unwrap_or_default();
        editions
            .iter()
            .map(|e| {
                let own = e
                    .slug
                    .as_deref()
                    .and_then(|slug| products.iter().find(|p| p.slug == slug))
                    .filter(|p| staff || (p.storefront && !p.dev_only))
                    .filter(|p| {
                        !p.long_description.is_empty()
                            || !p.features.is_empty()
                            || !p.specs.is_empty()
                    });
                Choice {
                    id: e.id.clone(),
                    details: own
                        .cloned()
                        .or_else(|| product.as_ref().map(|lead| stand_in(e, lead))),
                    own: own.is_some(),
                }
            })
            .collect()
    });
    let tabs: Vec<TabItem> = editions
        .iter()
        .map(|e| TabItem::new(e.id.clone(), e.chip.clone()))
        .collect();
    // The edition being viewed, starting with the one the URL named. The
    // selector at the top and the edition cards both set it; the gallery, the
    // cards and the package details follow it.
    let selected = RwSignal::new(highlight);
    let select = Callback::new(move |id: String| selected.set(id));
    let has_details = choices.iter().any(|c| c.details.is_some());
    let choices = StoredValue::new(choices);
    let chosen = Memo::new(move |_| {
        selected.with(|id| choices.with_value(|cs| cs.iter().position(|c| c.id == *id)))
    });
    // The gallery shows the edition's own pictures, or the lead product's.
    let lead = StoredValue::new(product);
    let gallery = Memo::new(move |_| {
        chosen
            .get()
            .and_then(|i| {
                choices.with_value(|cs| {
                    cs[i]
                        .details
                        .as_ref()
                        .filter(|_| cs[i].own)
                        .map(gallery_items)
                })
            })
            .or_else(|| lead.with_value(|p| p.as_ref().map(gallery_items)))
            .unwrap_or_default()
    });
    let details_num = if family.compare.is_empty() { 1 } else { 2 };

    view! {
        <div class="relative z-10 min-h-screen text-white">
            <div class="mx-auto max-w-6xl px-6 py-10 md:px-10 md:py-14">
                <TestModeBar />
                <nav class=cn!("mb-6 flex flex-wrap items-center gap-x-3 gap-y-1", EYEBROW)>
                    <span>"Infinity"</span>
                    <span class="text-white/25">"/"</span>
                    <button
                        type="button"
                        on:click=move |_| go.run(nav::AIRCRAFT.to_string())
                        class="uppercase transition-colors hover:text-accent-300"
                    >
                        "Aircraft"
                    </button>
                    <span class="text-white/25">"/"</span>
                    <span class="text-white/80">{name.clone()}</span>
                </nav>

                <div class="mb-10">
                    {(tabs.len() > 1)
                        .then(|| {
                            view! {
                                <Tabs
                                    value=selected
                                    on_change=select
                                    items=Signal::derive(move || tabs.clone())
                                    class="max-w-full overflow-x-auto"
                                />
                            }
                        })}
                </div>

                <PreviewNotice class="mb-8" />

                <div class="grid items-start gap-12 lg:grid-cols-2 lg:gap-14">
                    {
                        let label = name.clone();
                        // Remounted when the pictures change, so it starts at the first one.
                        move || {
                            let items = gallery.get();
                            view! {
                                <MediaGallery
                                    items=Signal::derive(move || items.clone())
                                    label=label.clone()
                                    class="relative z-10"
                                />
                            }
                        }
                    }
                    <div class="relative z-10">
                        <div class="mb-4 flex flex-wrap gap-2">
                            {family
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
                                .collect_view()}
                        </div>
                        <h1 class="text-4xl leading-[1.02] font-extralight tracking-tight md:text-6xl">
                            {name.clone()}
                        </h1>
                        <p class="mt-3 text-base font-light text-white/55">
                            "by " <span class="font-medium text-accent-300">{developer}</span>
                        </p>
                        <p class="mt-8 border-l border-accent-400/40 pl-5 leading-relaxed font-light text-white/70">
                            {family.description.clone()}
                        </p>
                        <div class="mt-10 border-t border-white/15 pt-5">
                            <p class=cn!("mb-2", EYEBROW)>"From"</p>
                            <span class="text-4xl font-light tracking-tight">
                                {format_price(from)}
                            </span>
                        </div>
                    </div>
                </div>

                <section class="mt-24" id="editions">
                    <SectionLabel num="01" label="Choose your edition" />
                    <div class=cn!(
                        "grid gap-4 sm:grid-cols-2",
                        if columns >= 4 { "lg:grid-cols-4" } else { "lg:grid-cols-3" },
                    )>
                        {editions
                            .into_iter()
                            .map(|e| {
                                view! { <EditionColumn edition=e selected=selected on_select=select /> }
                            })
                            .collect_view()}
                        {bundles
                            .into_iter()
                            .map(|b| view! { <BundleColumn bundle=b /> })
                            .collect_view()}
                    </div>
                </section>

                {(!family.compare.is_empty())
                    .then(|| {
                        view! {
                            <section class="mt-20">
                                <SectionLabel num="02" label="Compare" />
                                <CompareTable family=family.clone() />
                                {(!family.features.is_empty())
                                    .then(|| {
                                        view! { <FeatureList groups=family.features.clone() /> }
                                    })}
                            </section>
                        }
                    })}

                {has_details
                    .then(|| {
                        let nums = [
                            NUMS[details_num + 1],
                            NUMS[details_num + 2],
                            NUMS[details_num + 3],
                        ];
                        view! {
                            <section class="mt-20" id="details">
                                <SectionLabel num=NUMS[details_num] label="Package details" />
                                {move || {
                                    chosen
                                        .get()
                                        .and_then(|i| choices.with_value(|cs| cs[i].details.clone()))
                                        .map(|p| view! { <PackageDetails product=p nums=nums /> })
                                }}
                            </section>
                        }
                    })}
            </div>

            <StickyBar top="bottom-0" class="border-t">
                <div class="mx-auto flex w-full max-w-6xl items-center gap-4 px-2 md:px-6">
                    <div class="min-w-0 flex-1">
                        <p class=EYEBROW>{name.clone()}</p>
                        <p class="truncate text-sm text-white/70">
                            {move || selection_summary(&selection.get())}
                        </p>
                    </div>
                    {move || {
                        let q = selection.get();
                        (!q.is_empty())
                            .then(|| {
                                view! {
                                    <PriceTag
                                        cents=q.total_cents
                                        list_cents=q.subtotal_cents
                                        size=Size::Md
                                    />
                                }
                            })
                    }}
                    <Button
                        variant=Variant::Solid
                        icon=icons::SHOPPING_CART
                        on_click=Callback::new(move |()| store.drawer.set(true))
                    >
                        "View cart"
                    </Button>
                </div>
            </StickyBar>
        </div>
    }
}

/// One package's product copy, as its own product page had it.
#[component]
fn PackageDetails(product: AircraftProduct, nums: [&'static str; 3]) -> impl IntoView {
    let eula_open = RwSignal::new(false);
    // Without specifications, Support takes their number.
    let nums = if product.specs.is_empty() {
        [nums[0], nums[1], nums[1]]
    } else {
        nums
    };
    view! {
        <div>
            <h2 class="text-3xl leading-[1.05] font-extralight tracking-tight md:text-4xl">
                {product.name.clone()}
            </h2>
            <div class="max-w-3xl">
                <ProductIntro product=product.clone() />
            </div>
            <ProductSections product=product nums=nums eula_open=eula_open />
        </div>
    }
}

fn selection_summary(q: &Quote) -> String {
    match q.item_count() {
        0 => "Nothing selected yet".to_string(),
        n => {
            let names: Vec<&str> = q.lines.iter().map(pricing::Line::name).collect();
            format!("{n} selected · {}", names.join(", "))
        }
    }
}

const COLUMN: &str = "flex flex-col rounded-sm border p-5 transition-colors";

fn bullets(lines: Vec<String>) -> impl IntoView {
    view! {
        <ul class="mb-6 flex-1 space-y-2 text-sm font-light text-white/65">
            {lines
                .into_iter()
                .map(|line| {
                    view! {
                        <li class="flex gap-2">
                            <Icon icon=icons::CHECK class="mt-1 h-3.5 w-3.5 shrink-0 text-accent-300" />
                            {line}
                        </li>
                    }
                })
                .collect_view()}
        </ul>
    }
}

/// An edition's card. Clicking it anywhere but its button does what the
/// selector at the top of the page does.
#[component]
fn EditionColumn(
    edition: Edition,
    /// The id of the edition being viewed.
    #[prop(into)]
    selected: Signal<String>,
    on_select: Callback<String>,
) -> impl IntoView {
    let store = use_store();
    let owned = store.owned();
    let id = StoredValue::new(edition.id.clone());
    let viewing = Signal::derive(move || id.with_value(|id| selected.with(|s| s == id)));
    let entitlement = edition.entitlement.clone();
    let is_owned = Signal::derive(move || owned.with(|o| o.contains(&entitlement)));
    let in_cart = Signal::derive(move || id.with_value(|id| store.contains(id)));
    let free = edition.is_free();
    // The free edition is out once its product is on the storefront. The
    // worker's release action does both at once: the aircraft goes to the
    // Manager's stable channel, and its product onto the storefront.
    let catalog = use_catalog();
    let slug = edition.slug.clone();
    let released = Signal::derive(move || {
        slug.as_deref()
            .and_then(|slug| catalog.by_slug(slug))
            .is_some_and(|p| p.storefront && !p.dev_only)
    });

    view! {
        <div class=move || {
            cn!(
                COLUMN,
                "relative",
                if in_cart.get() {
                    "border-accent-400/60 bg-accent-400/[0.05]"
                } else if viewing.get() {
                    "border-white/30"
                } else {
                    "border-white/10 hover:border-white/20 hover:bg-white/[0.02]"
                },
            )
        }>
            <p class=cn!("mb-3 h-4", EYEBROW)>
                {move || viewing.get().then_some("You're viewing")}
            </p>
            <h3 class="text-xl font-medium tracking-tight">
                // Covers the whole card; the card's own button sits above it.
                <button
                    type="button"
                    aria-pressed=move || viewing.get().to_string()
                    on:click=move |_| on_select.run(id.get_value())
                    class="text-left after:absolute after:inset-0 after:rounded-sm focus-visible:outline-none focus-visible:after:outline focus-visible:after:outline-2 focus-visible:after:outline-accent-400"
                >
                    {edition.name.clone()}
                </button>
            </h3>
            <div class="mt-2 mb-5">
                <PriceTag cents=edition.price_cents size=Size::Lg />
            </div>
            {bullets(edition.includes.clone())}
            // A disabled button lets the click through to the card.
            <div class="relative z-10 has-[:disabled]:pointer-events-none">
                {move || {
                    // The free edition needs no account and isn't sold: it comes
                    // from the Manager.
                    if free && !released.get() {
                        return view! {
                            <Button
                                variant=Variant::Glass
                                icon=icons::CLOCK
                                full_width=true
                                disabled=true
                                class="!opacity-100"
                            >
                                "Coming soon"
                            </Button>
                        }
                            .into_any();
                    }
                    if free {
                        return view! {
                            <Button
                                variant=Variant::Soft
                                icon=icons::DOWNLOAD
                                full_width=true
                                href=nav::MANAGER
                            >
                                "Get free"
                            </Button>
                        }
                            .into_any();
                    }
                    if is_owned.get() {
                        return view! {
                            <Button variant=Variant::Glass icon=icons::CIRCLE_CHECK full_width=true disabled=true>
                                "Owned"
                            </Button>
                        }
                            .into_any();
                    }
                    let added = in_cart.get();
                    view! {
                        <Button
                            attr:aria-pressed=added.to_string()
                            variant=if added { Variant::Solid } else { Variant::Soft }
                            icon=if added { icons::CHECK } else { icons::SHOPPING_CART }
                            full_width=true
                            on_click=Callback::new(move |()| {
                                id.with_value(|id| {
                                    if added {
                                        store.remove(&[id.as_str()]);
                                    } else {
                                        store.add(&[id.as_str()]);
                                    }
                                })
                            })
                        >
                            {if added { "In cart ✓" } else { "Add to cart" }}
                        </Button>
                    }
                        .into_any()
                }}
            </div>
        </div>
    }
}

#[component]
fn BundleColumn(bundle: Bundle) -> impl IntoView {
    let store = use_store();
    let owned = store.owned();
    let (list, saving, names) = store.catalog.with_untracked(|c| {
        (
            c.bundle_list_cents(&bundle),
            c.bundle_saving_cents(&bundle),
            c.bundle_editions(&bundle)
                .map(|e| e.name.clone())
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
        <div class=move || {
            cn!(
                COLUMN,
                "relative border-accent-400/60",
                if complete.get() && offered.get() { "bg-accent-400/[0.08]" } else { "bg-accent-400/[0.03]" },
                (!offered.get()).then_some("opacity-60"),
            )
        }>
            <div class="mb-3 flex h-4 items-center justify-between">
                <span class=EYEBROW>"Bundle"</span>
                <Badge squared=true icon=icons::SPARKLES>
                    "Best value"
                </Badge>
            </div>
            <h3 class="text-xl font-medium tracking-tight">{bundle.name.clone()}</h3>
            <div class="mt-2">
                <PriceTag cents=bundle.price_cents list_cents=list size=Size::Lg />
            </div>
            <p class=cn!("mt-1 mb-5 text-xs", SAVING)>{format!("Save {}", format_cents(saving))}</p>
            {bullets(bundle.includes.clone())}
            {move || {
                if !offered.get() {
                    return view! {
                        <p class="text-xs text-white/50">
                            "You own part of this bundle, so it isn't offered. The remaining editions are available at list price."
                        </p>
                    }
                        .into_any();
                }
                let selected = complete.get();
                view! {
                    <Button
                        variant=Variant::Solid
                        icon=if selected { icons::CHECK } else { icons::PACKAGE }
                        full_width=true
                        on_click=Callback::new(move |()| {
                            held.with_value(|b| {
                                if selected {
                                    store.remove(&b.editions);
                                } else {
                                    store.add(&b.editions);
                                }
                            })
                        })
                    >
                        {if selected { "In cart ✓" } else { "Add bundle" }}
                    </Button>
                }
                    .into_any()
            }}
            <p class="mt-2 text-center font-mono text-[10px] text-white/35">{names.join(" + ")}</p>
        </div>
    }
}

/// The dropdown under the compare table: everything every edition has.
#[component]
fn FeatureList(groups: Vec<FeatureGroup>) -> impl IntoView {
    let groups = StoredValue::new(groups);
    view! {
        <Accordion
            title="Full feature list"
            summary="What every edition includes"
            class="mt-6"
        >
            <div class="grid gap-x-10 gap-y-2 pt-2 sm:grid-cols-2 lg:grid-cols-3">
                {groups
                    .get_value()
                    .into_iter()
                    .map(|group| {
                        view! {
                            <div>
                                <h3 class="mb-3 text-sm font-medium text-white">{group.title}</h3>
                                {bullets(group.items)}
                            </div>
                        }
                    })
                    .collect_view()}
            </div>
        </Accordion>
    }
}

#[component]
fn CompareTable(family: Family) -> impl IntoView {
    let store = use_store();
    let ids: Vec<(String, String)> = store.catalog.with_untracked(|c| {
        c.family_editions(&family)
            .map(|e| (e.id.clone(), e.chip.clone()))
            .chain(
                c.family_bundles(&family)
                    .map(|b| (b.id.clone(), "Bundle".to_string())),
            )
            .collect()
    });

    let mut columns = vec![Column::new("Feature")];
    columns.extend(
        ids.iter()
            .map(|(_, label)| Column::new(label.clone()).aligned(Align::Center)),
    );
    // Feature, then whether each column includes it.
    let rows: Vec<(String, Vec<bool>)> = family
        .compare
        .iter()
        .map(|row| {
            (
                row.feature.clone(),
                ids.iter().map(|(id, _)| row.columns.contains(id)).collect(),
            )
        })
        .collect();

    view! {
        <Table columns=columns caption=format!("{} editions compared", family.name)>
            {rows
                .into_iter()
                .map(|(feature, cells)| {
                    view! {
                        <Row>
                            <Cell header=true>{feature}</Cell>
                            {cells
                                .into_iter()
                                .enumerate()
                                .map(|(i, has)| {
                                    view! {
                                        <Cell index=i + 1>
                                            {if has {
                                                view! {
                                                    <Icon
                                                        icon=icons::CHECK
                                                        class="mx-auto h-4 w-4 text-accent-300"
                                                    />
                                                    <span class="sr-only">"Included"</span>
                                                }
                                                    .into_any()
                                            } else {
                                                view! {
                                                    <span class="text-white/20" aria-label="Not included">
                                                        "—"
                                                    </span>
                                                }
                                                    .into_any()
                                            }}
                                        </Cell>
                                    }
                                })
                                .collect_view()}
                        </Row>
                    }
                })
                .collect_view()}
        </Table>
    }
}
