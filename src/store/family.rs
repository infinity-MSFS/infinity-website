//! The family page: the product detail reorganised around editions and
//! bundles. Shown while the store is enabled; `AircraftDetail` decides when.

use infinity_ui::prelude::*;
use infinity_ui::{Align, Column, MediaGallery, MediaItem, MediaKind};

use super::catalog::{Bundle, Edition, Family, FeatureGroup};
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

/// A family edition that has its own product copy (description, features,
/// specs), shown in the package details.
#[derive(Clone)]
struct Package {
    /// The tab label: the edition's chip.
    label: String,
    product: AircraftProduct,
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

    // The editions with their own product copy, for the package details.
    // What the listing shows is what can be detailed here.
    let staff = use_storefront_staff().get_untracked();
    let packages: Vec<Package> = use_catalog().0.value.with_untracked(|products| {
        let products = products.as_deref().unwrap_or_default();
        editions
            .iter()
            .filter_map(|e| {
                let slug = e.slug.as_deref()?;
                let product = products.iter().find(|p| p.slug == slug)?;
                let visible = staff || (product.storefront && !product.dev_only);
                let has_copy = !product.long_description.is_empty()
                    || !product.features.is_empty()
                    || !product.specs.is_empty();
                (visible && has_copy).then(|| Package {
                    label: e.chip.clone(),
                    product: product.clone(),
                })
            })
            .collect()
    });
    // The package the URL named, else the family's lead, else the first.
    let has_package = |slug: &str| packages.iter().any(|p| p.product.slug == slug);
    let initial = editions
        .iter()
        .find(|e| e.id == highlight)
        .and_then(|e| e.slug.clone())
        .filter(|s| has_package(s))
        .or_else(|| product.as_ref().map(|p| p.slug.clone()).filter(|s| has_package(s)))
        .or_else(|| packages.first().map(|p| p.product.slug.clone()))
        .unwrap_or_default();
    let selected = RwSignal::new(initial);
    let tabs: Vec<TabItem> = packages
        .iter()
        .map(|p| TabItem::new(p.product.slug.clone(), p.label.clone()))
        .collect();
    let package_count = packages.len();
    let packages = StoredValue::new(packages);
    let chosen = Signal::derive(move || {
        let slug = selected.get();
        packages.with_value(|ps| ps.iter().find(|p| p.product.slug == slug).cloned())
    });
    // The gallery shows the chosen package, or the family's lead product.
    let lead = StoredValue::new(product);
    let gallery_product =
        Signal::derive(move || chosen.get().map(|p| p.product).or_else(|| lead.get_value()));
    let details_num = if family.compare.is_empty() { 1 } else { 2 };

    view! {
        <div class="relative z-10 min-h-screen text-white">
            <div class="mx-auto max-w-6xl px-6 py-10 md:px-10 md:py-14">
                <TestModeBar />
                <nav class=cn!("mb-10 flex flex-wrap items-center gap-x-3 gap-y-1", EYEBROW)>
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

                <PreviewNotice class="mb-8" />

                <div class="grid items-start gap-12 lg:grid-cols-2 lg:gap-14">
                    {
                        let label = name.clone();
                        // Remounted per package, so it starts at the first item.
                        move || {
                            let items = gallery_product.get().map(|p| gallery_items(&p)).unwrap_or_default();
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
                                let highlighted = e.id == highlight;
                                view! { <EditionColumn edition=e highlighted=highlighted /> }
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

                {(package_count > 0)
                    .then(|| {
                        let nums = [
                            NUMS[details_num + 1],
                            NUMS[details_num + 2],
                            NUMS[details_num + 3],
                        ];
                        view! {
                            <section class="mt-20" id="details">
                                <SectionLabel num=NUMS[details_num] label="Package details" />
                                {(package_count > 1)
                                    .then(|| {
                                        let tabs = tabs.clone();
                                        view! {
                                            <Tabs
                                                value=selected
                                                on_change=Callback::new(move |slug: String| selected.set(slug))
                                                items=Signal::derive(move || tabs.clone())
                                                class="mb-10"
                                            />
                                        }
                                    })}
                                {move || {
                                    chosen
                                        .get()
                                        .map(|p| view! { <PackageDetails product=p.product nums=nums /> })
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

#[component]
fn EditionColumn(edition: Edition, highlighted: bool) -> impl IntoView {
    let store = use_store();
    let owned = store.owned();
    let id = StoredValue::new(edition.id.clone());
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
                if in_cart.get() {
                    "border-accent-400/60 bg-accent-400/[0.05]"
                } else if highlighted {
                    "border-white/30"
                } else {
                    "border-white/10"
                },
            )
        }>
            <p class=cn!("mb-3 h-4", EYEBROW)>{highlighted.then_some("You're viewing")}</p>
            <h3 class="text-xl font-medium tracking-tight">{edition.name.clone()}</h3>
            <div class="mt-2 mb-5">
                <PriceTag cents=edition.price_cents size=Size::Lg />
            </div>
            {bullets(edition.includes.clone())}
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
                let selected = in_cart.get();
                view! {
                    <Button
                        attr:aria-pressed=selected.to_string()
                        variant=if selected { Variant::Solid } else { Variant::Soft }
                        icon=if selected { icons::CHECK } else { icons::SHOPPING_CART }
                        full_width=true
                        on_click=Callback::new(move |()| {
                            id.with_value(|id| {
                                if selected {
                                    store.remove(&[id.as_str()]);
                                } else {
                                    store.add(&[id.as_str()]);
                                }
                            })
                        })
                    >
                        {if selected { "In cart ✓" } else { "Add to cart" }}
                    </Button>
                }
                    .into_any()
            }}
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
