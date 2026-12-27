//! The store's view of what is for sale: families, editions and bundles.
//!
//! Built from the website catalog's optional `store` blocks
//! ([`crate::ProductStore`]) laid over the [`super::builtin`] data. For a
//! family the catalog has a `store` block for, the catalog decides which paid
//! editions and bundles exist and what they cost; the built-in data still
//! supplies the copy (description, badges, compare rows, bullet lists) and
//! the free editions, which the catalog doesn't sell. A family with no
//! `store` block anywhere in the catalog falls back to the built-in data.
//!
//! The worker prices the real checkout; this feeds the live cart preview.

use std::collections::BTreeMap;

use super::builtin;
use crate::types::{AircraftProduct, MediaItem, ProductStore, SpecItem};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OwnerPrice {
    /// The entitlement that earns the owner price.
    pub requires: String,
    pub price_cents: u32,
}

/// One SKU. `price_cents == 0` is a free edition: never a cart item.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Edition {
    pub id: String,
    pub family: String,
    pub name: String,
    /// Short label, as [`super::builtin::EditionDef::chip`].
    pub chip: String,
    pub entitlement: String,
    /// The catalog product this edition is, when there is one.
    pub slug: Option<String>,
    pub price_cents: u32,
    pub owner_price: Option<OwnerPrice>,
    pub includes: Vec<String>,
    /// Built-in package details; the catalog's own copy goes first.
    pub details: Option<Details>,
}

/// An edition's package details, as its catalog product would have them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Details {
    pub description: Vec<String>,
    pub features: Vec<String>,
    pub specs: Vec<SpecItem>,
    /// Its own pictures; empty when it has none.
    pub media: Vec<MediaItem>,
}

impl Edition {
    pub fn is_free(&self) -> bool {
        self.price_cents == 0
    }

    fn from_def(def: &builtin::EditionDef) -> Self {
        Self {
            id: def.id.into(),
            family: def.family.into(),
            name: def.name.into(),
            chip: def.chip.into(),
            entitlement: def.entitlement.into(),
            slug: def.slug.map(Into::into),
            price_cents: def.price_cents,
            owner_price: def.owner_price.map(|(requires, price_cents)| OwnerPrice {
                requires: requires.into(),
                price_cents,
            }),
            includes: strings(def.includes),
            details: def.details.as_ref().map(|d| Details {
                description: strings(d.description),
                features: strings(d.features),
                specs: d
                    .specs
                    .iter()
                    .map(|(label, value)| SpecItem {
                        label: (*label).into(),
                        value: (*value).into(),
                    })
                    .collect(),
                media: d
                    .video
                    .iter()
                    .map(|id| MediaItem {
                        kind: "video".into(),
                        url: format!("https://www.youtube.com/embed/{id}"),
                        thumbnail: Some(format!(
                            "https://img.youtube.com/vi/{id}/maxresdefault.jpg"
                        )),
                    })
                    .chain(d.pictures.iter().map(|file| MediaItem {
                        kind: "image".into(),
                        url: format!("{}{file}.webp", builtin::DC10_IMAGES),
                        thumbnail: Some(format!("{}{file}-thumb.webp", builtin::DC10_IMAGES)),
                    }))
                    .collect(),
            }),
        }
    }
}

/// A set of editions sold together for less.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bundle {
    pub id: String,
    pub family: String,
    pub name: String,
    pub editions: Vec<String>,
    pub price_cents: u32,
    pub includes: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CompareRow {
    pub feature: String,
    /// Edition and bundle ids that include the feature.
    pub columns: Vec<String>,
}

/// A heading and its lines in the family page's full feature list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FeatureGroup {
    pub title: String,
    pub items: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Family {
    pub id: String,
    pub name: String,
    pub developer: String,
    pub description: String,
    /// The catalog product whose images stand in for the family.
    pub lead_slug: String,
    pub editions: Vec<String>,
    pub bundles: Vec<String>,
    /// Whether `/aircraft/<slug>` of its editions opens the family page.
    pub family_page: bool,
    pub badges: Vec<String>,
    pub compare: Vec<CompareRow>,
    /// What every edition has, the free one included.
    pub features: Vec<FeatureGroup>,
    /// Shown with its prices but not on sale: nothing goes in the cart. Its
    /// lead product is `comingSoon` and came without a `store` block, so the
    /// prices are the built-in ones.
    pub coming_soon: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StoreCatalog {
    pub editions: Vec<Edition>,
    pub bundles: Vec<Bundle>,
    pub families: Vec<Family>,
}

/// `present`, in `order`'s order first, then whatever `order` lacks.
fn keep_order(order: &[String], present: Vec<String>) -> Vec<String> {
    let mut ordered: Vec<String> = order
        .iter()
        .filter(|id| present.contains(id))
        .cloned()
        .collect();
    let rest: Vec<String> = present
        .into_iter()
        .filter(|id| !ordered.contains(id))
        .collect();
    ordered.extend(rest);
    ordered
}

fn strings(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| (*s).to_owned()).collect()
}

impl StoreCatalog {
    /// The built-in data alone.
    pub fn builtin() -> Self {
        Self {
            editions: builtin::EDITIONS.iter().map(Edition::from_def).collect(),
            bundles: builtin::BUNDLES
                .iter()
                .map(|b| Bundle {
                    id: b.id.into(),
                    family: b.family.into(),
                    name: b.name.into(),
                    editions: strings(b.editions),
                    price_cents: b.price_cents,
                    includes: strings(b.includes),
                })
                .collect(),
            families: builtin::FAMILIES
                .iter()
                .map(|f| Family {
                    id: f.id.into(),
                    name: f.name.into(),
                    developer: f.developer.into(),
                    description: f.description.into(),
                    lead_slug: f.lead_slug.into(),
                    editions: strings(f.editions),
                    bundles: strings(f.bundles),
                    family_page: f.family_page,
                    badges: strings(f.badges),
                    compare: f
                        .compare
                        .iter()
                        .map(|r| CompareRow {
                            feature: r.feature.into(),
                            columns: strings(r.columns),
                        })
                        .collect(),
                    features: f
                        .features
                        .iter()
                        .map(|g| FeatureGroup {
                            title: g.title.into(),
                            items: strings(g.items),
                        })
                        .collect(),
                    coming_soon: false,
                })
                .collect(),
        }
    }

    /// The built-in data with the catalog's `store` blocks laid over it.
    pub fn build(products: &[AircraftProduct]) -> Self {
        let mut catalog = Self::builtin();

        // Blocks grouped by family, in catalog order.
        let mut blocks: BTreeMap<&str, Vec<(&AircraftProduct, &ProductStore)>> = BTreeMap::new();
        for product in products {
            if let Some(store) = &product.store {
                blocks
                    .entry(store.family.as_str())
                    .or_default()
                    .push((product, store));
            }
        }
        for (family, blocks) in blocks {
            catalog.apply_family(family, &blocks);
        }
        for family in &mut catalog.families {
            family.coming_soon = products
                .iter()
                .any(|p| p.slug == family.lead_slug && p.coming_soon && p.store.is_none());
        }
        catalog
    }

    fn apply_family(&mut self, family: &str, blocks: &[(&AircraftProduct, &ProductStore)]) {
        let edition_ids: Vec<&str> = blocks
            .iter()
            .flat_map(|(_, s)| s.editions.iter().map(|e| e.id.as_str()))
            .collect();
        let bundle_ids: Vec<&str> = blocks
            .iter()
            .flat_map(|(_, s)| s.bundles.iter().map(|b| b.id.as_str()))
            .collect();

        // The catalog decides what this family sells. Free editions stay: the
        // catalog doesn't list what isn't sold.
        self.editions
            .retain(|e| e.family != family || e.is_free() || edition_ids.contains(&e.id.as_str()));
        self.bundles
            .retain(|b| b.family != family || bundle_ids.contains(&b.id.as_str()));

        for (product, store) in blocks {
            for src in &store.editions {
                let owner_price = src.owner_price.as_ref().map(|o| OwnerPrice {
                    requires: o.requires.clone(),
                    price_cents: o.price_cents,
                });
                match self.editions.iter_mut().find(|e| e.id == src.id) {
                    Some(e) => {
                        e.family = family.to_owned();
                        e.name = src.name.clone();
                        e.entitlement = src.entitlement.clone();
                        e.price_cents = src.price_cents;
                        e.owner_price = owner_price;
                    }
                    None => self.editions.push(Edition {
                        id: src.id.clone(),
                        family: family.to_owned(),
                        name: src.name.clone(),
                        chip: src.name.clone(),
                        entitlement: src.entitlement.clone(),
                        slug: product
                            .entitlements()
                            .contains(&src.entitlement)
                            .then(|| product.slug.clone()),
                        price_cents: src.price_cents,
                        owner_price,
                        includes: Vec::new(),
                        details: None,
                    }),
                }
            }
        }

        for (_, store) in blocks {
            for src in &store.bundles {
                let names: Vec<String> = src
                    .editions
                    .iter()
                    .map(|id| {
                        self.edition(id)
                            .map_or_else(|| id.clone(), |e| e.name.clone())
                    })
                    .collect();
                match self.bundles.iter_mut().find(|b| b.id == src.id) {
                    Some(b) => {
                        b.family = family.to_owned();
                        b.name = src.name.clone();
                        b.editions = src.editions.clone();
                        b.price_cents = src.price_cents;
                    }
                    None => self.bundles.push(Bundle {
                        id: src.id.clone(),
                        family: family.to_owned(),
                        name: src.name.clone(),
                        editions: src.editions.clone(),
                        price_cents: src.price_cents,
                        includes: names,
                    }),
                }
            }
        }

        let editions: Vec<String> = self
            .editions
            .iter()
            .filter(|e| e.family == family)
            .map(|e| e.id.clone())
            .collect();
        let bundles: Vec<String> = self
            .bundles
            .iter()
            .filter(|b| b.family == family)
            .map(|b| b.id.clone())
            .collect();

        match self.families.iter_mut().find(|f| f.id == family) {
            Some(f) => {
                f.editions = keep_order(&f.editions, editions);
                f.bundles = keep_order(&f.bundles, bundles);
            }
            None => {
                let lead = blocks[0].0;
                self.families.push(Family {
                    id: family.to_owned(),
                    name: lead.name.clone(),
                    developer: lead.developer.clone(),
                    description: lead.short_description.clone().unwrap_or_default(),
                    lead_slug: lead.slug.clone(),
                    family_page: editions.len() > 1 || !bundles.is_empty(),
                    editions,
                    bundles,
                    badges: Vec::new(),
                    compare: Vec::new(),
                    features: Vec::new(),
                    coming_soon: false,
                });
            }
        }
    }

    pub fn edition(&self, id: &str) -> Option<&Edition> {
        self.editions.iter().find(|e| e.id == id)
    }

    pub fn bundle(&self, id: &str) -> Option<&Bundle> {
        self.bundles.iter().find(|b| b.id == id)
    }

    pub fn family(&self, id: &str) -> Option<&Family> {
        self.families.iter().find(|f| f.id == id)
    }

    /// Whether the edition's family is shown but not on sale yet.
    pub fn is_coming_soon(&self, edition: &Edition) -> bool {
        self.family(&edition.family).is_some_and(|f| f.coming_soon)
    }

    pub fn edition_for_slug(&self, slug: &str) -> Option<&Edition> {
        self.editions
            .iter()
            .find(|e| e.slug.as_deref() == Some(slug))
    }

    pub fn edition_for_entitlement(&self, entitlement: &str) -> Option<&Edition> {
        self.editions.iter().find(|e| e.entitlement == entitlement)
    }

    /// The family page a catalog slug opens, and the edition to highlight.
    pub fn family_page_for_slug(&self, slug: &str) -> Option<(&Family, &Edition)> {
        let edition = self.edition_for_slug(slug)?;
        let family = self.family(&edition.family).filter(|f| f.family_page)?;
        Some((family, edition))
    }

    pub fn family_editions<'a>(&'a self, family: &'a Family) -> impl Iterator<Item = &'a Edition> {
        family.editions.iter().filter_map(|id| self.edition(id))
    }

    pub fn family_bundles<'a>(&'a self, family: &'a Family) -> impl Iterator<Item = &'a Bundle> {
        family.bundles.iter().filter_map(|id| self.bundle(id))
    }

    pub fn bundle_editions<'a>(&'a self, bundle: &'a Bundle) -> impl Iterator<Item = &'a Edition> {
        bundle.editions.iter().filter_map(|id| self.edition(id))
    }

    /// What a bundle's editions cost one by one.
    pub fn bundle_list_cents(&self, bundle: &Bundle) -> u32 {
        self.bundle_editions(bundle).map(|e| e.price_cents).sum()
    }

    pub fn bundle_saving_cents(&self, bundle: &Bundle) -> u32 {
        self.bundle_list_cents(bundle)
            .saturating_sub(bundle.price_cents)
    }

    /// The cheapest edition in the family.
    pub fn lowest_cents(&self, family: &Family) -> u32 {
        self.family_editions(family)
            .map(|e| e.price_cents)
            .min()
            .unwrap_or_default()
    }
}

/// What the family page shows for `edition` in its gallery and package
/// details: its own catalog product when that has copy the viewer may see,
/// else a stand-in made from the built-in write-up and the family's `lead`
/// product. `staff` also sees products that aren't on the storefront.
pub fn package_details(
    edition: &Edition,
    products: &[AircraftProduct],
    lead: Option<&AircraftProduct>,
    staff: bool,
) -> Option<AircraftProduct> {
    edition
        .slug
        .as_deref()
        .and_then(|slug| products.iter().find(|p| p.slug == slug))
        .filter(|p| staff || (p.storefront && !p.dev_only))
        .filter(|p| !p.long_description.is_empty() || !p.features.is_empty() || !p.specs.is_empty())
        .cloned()
        .or_else(|| lead.map(|lead| stand_in(edition, lead)))
}

/// Details for an edition the catalog has no product copy for: the built-in
/// write-up and pictures, or failing that what the edition includes and the
/// lead product's pictures, with the family's support links and license terms.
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
        media: Vec::new(),
    });
    AircraftProduct {
        // Decides which aircraft the manual link opens on.
        slug: edition.slug.clone().unwrap_or_else(|| lead.slug.clone()),
        name: edition.name.clone(),
        long_description: details.description,
        features: details.features,
        specs: details.specs,
        media: if details.media.is_empty() {
            lead.media.clone()
        } else {
            details.media
        },
        // The license then names the edition instead of the lead product.
        eula_product_ref: None,
        ..lead.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{WebsiteCatalog, pricing};

    fn parse(json: &str) -> Vec<AircraftProduct> {
        serde_json::from_str::<WebsiteCatalog>(json)
            .expect("catalog parses")
            .products
    }

    const DC10: &str = r#"{
        "schemaVersion": 1,
        "products": [
            {
                "slug": "dc-10",
                "name": "DC-10",
                "entitlementIds": ["aerodynamics-dc10"],
                "store": {
                    "family": "dc10",
                    "editions": [
                        { "id": "dc10-premium", "name": "DC-10 Premium", "entitlement": "aerodynamics-dc10-prem",
                          "role": "dc10-prem", "priceCents": 5499, "stripePriceId": "price_TODO_dc10_premium",
                          "ownerPrice": null },
                        { "id": "md10", "name": "MD-10", "entitlement": "aerodynamics-md10",
                          "role": "md10-owner", "priceCents": 4999, "stripePriceId": "price_TODO_md10" }
                    ],
                    "bundles": [
                        { "id": "dc10-complete", "name": "DC-10 Complete Bundle",
                          "editions": ["dc10-premium", "md10"], "priceCents": 8999,
                          "stripePriceId": "price_TODO_dc10_bundle" }
                    ]
                }
            },
            {
                "slug": "t-38n",
                "name": "T-38N",
                "entitlementIds": ["aerodynamics-t38n"],
                "store": {
                    "family": "t38",
                    "editions": [
                        { "id": "t-38n", "name": "T-38N & F-5B", "entitlement": "aerodynamics-t38n",
                          "role": "t38-addon-owner", "priceCents": 2999, "stripePriceId": "price_TODO_t38n",
                          "ownerPrice": { "requires": "aerodynamics-t38c", "priceCents": 1799 } }
                    ]
                }
            }
        ]
    }"#;

    #[test]
    fn parses_the_store_block() {
        let products = parse(DC10);
        let store = products[0].store.as_ref().expect("store block");
        assert_eq!(store.family, "dc10");
        assert_eq!(store.editions.len(), 2);
        assert_eq!(store.editions[0].price_cents, 5499);
        assert_eq!(store.editions[0].owner_price, None);
        assert_eq!(store.bundles[0].editions, ["dc10-premium", "md10"]);
        let owner = products[1].store.as_ref().unwrap().editions[0]
            .owner_price
            .as_ref()
            .expect("owner price");
        assert_eq!(owner.requires, "aerodynamics-t38c");
        assert_eq!(owner.price_cents, 1799);
    }

    #[test]
    fn missing_or_malformed_store_block_is_absent() {
        let products = parse(
            r#"{ "products": [
                { "slug": "a", "name": "A" },
                { "slug": "b", "name": "B", "store": null },
                { "slug": "c", "name": "C", "store": { "family": 7 } },
                { "slug": "d", "name": "D", "store": { "family": "x", "editions": [ { "id": "e" } ] } }
            ] }"#,
        );
        assert_eq!(products.len(), 4, "a bad block must not drop the product");
        assert!(products.iter().all(|p| p.store.is_none()));
    }

    #[test]
    fn catalog_prices_override_builtin() {
        let catalog = StoreCatalog::build(&parse(DC10));
        assert_eq!(catalog.edition("dc10-premium").unwrap().price_cents, 5499);
        // Copy the catalog doesn't carry is kept.
        assert_eq!(catalog.edition("dc10-premium").unwrap().chip, "DC-Premium");
        assert!(!catalog.edition("md10").unwrap().includes.is_empty());
        assert!(catalog.edition("dc10-premium").unwrap().details.is_some());
        assert!(catalog.edition("md10").unwrap().details.is_some());
        let md10 = catalog.edition("md10").unwrap().details.as_ref().unwrap();
        assert_eq!(md10.media.len(), 5);
        assert_eq!(md10.media[0].kind, "video");
        assert_eq!(
            md10.media[1].url,
            "https://cdn.infinity-simulations.com/images/dc10-images/md-premium-1.webp"
        );
        let t38n = catalog.edition("t-38n").unwrap();
        assert_eq!(t38n.owner_price.as_ref().unwrap().price_cents, 1799);
        // The free base edition survives, though the catalog doesn't sell it.
        assert!(catalog.edition("dc10-base").unwrap().is_free());
        // The T-38 has no catalog edition but the family has a block, so it
        // isn't sold through the cart.
        assert!(catalog.edition("t-38").is_none());
        let bundle = catalog.bundle("dc10-complete").unwrap();
        assert_eq!(catalog.bundle_list_cents(bundle), 5499 + 4999);
        assert_eq!(catalog.bundle_saving_cents(bundle), 5499 + 4999 - 8999);
    }

    #[test]
    fn catalog_removes_unlisted_editions_and_bundles() {
        let products = parse(
            r#"{ "products": [ { "slug": "md-10", "name": "MD-10",
                "store": { "family": "dc10", "editions": [
                    { "id": "md10", "name": "MD-10", "entitlement": "aerodynamics-md10", "priceCents": 3999 }
                ] } } ] }"#,
        );
        let catalog = StoreCatalog::build(&products);
        assert!(catalog.edition("dc10-premium").is_none());
        assert!(catalog.bundle("dc10-complete").is_none());
        let family = catalog.family("dc10").unwrap();
        assert_eq!(family.editions, ["dc10-base", "md10"]);
        assert!(family.bundles.is_empty());
        // Families without a block keep the built-in data.
        assert_eq!(catalog.edition("t-38").unwrap().price_cents, 2999);
    }

    #[test]
    fn a_coming_soon_family_is_not_sold() {
        let mut products = parse(DC10);
        products[0].coming_soon = true;
        // With the block, as developers get it, the family is on sale.
        assert!(
            !StoreCatalog::build(&products)
                .family("dc10")
                .unwrap()
                .coming_soon
        );

        products[0].store = None;
        let catalog = StoreCatalog::build(&products);
        assert!(catalog.family("dc10").unwrap().coming_soon);
        assert!(!catalog.family("t38").unwrap().coming_soon);
        assert!(!pricing::can_add(&catalog, "dc10-premium", &[]));
        assert!(pricing::can_add(&catalog, "t-38n", &[]));
        let cart = ["dc10-premium", "md10", "t-38n"].map(str::to_owned);
        let quote = pricing::price_cart(&cart, &catalog, &[]);
        assert_eq!(quote.item_count(), 1);
        assert_eq!(quote.total_cents, 2999);
        assert!(quote.upsells.is_empty());
    }

    #[test]
    fn new_family_from_catalog() {
        let products = parse(
            r#"{ "products": [ { "slug": "kc-10", "name": "KC-10", "developer": "Infinity",
                "shortDescription": "Tanker.", "entitlementIds": ["aerodynamics-kc10"],
                "store": { "family": "kc10", "editions": [
                    { "id": "kc10", "name": "KC-10", "entitlement": "aerodynamics-kc10", "priceCents": 5999 },
                    { "id": "kc10-pro", "name": "KC-10 Pro", "entitlement": "aerodynamics-kc10-pro", "priceCents": 6999 }
                ] } } ] }"#,
        );
        let catalog = StoreCatalog::build(&products);
        let family = catalog.family("kc10").unwrap();
        assert_eq!(family.name, "KC-10");
        assert_eq!(family.lead_slug, "kc-10");
        assert!(family.family_page);
        assert_eq!(family.editions, ["kc10", "kc10-pro"]);
        // Only the edition the product's entitlements name is that product.
        assert_eq!(
            catalog.edition("kc10").unwrap().slug.as_deref(),
            Some("kc-10")
        );
        assert_eq!(catalog.edition("kc10-pro").unwrap().slug, None);
        assert_eq!(catalog.lowest_cents(family), 5999);
    }

    #[test]
    fn package_details_use_the_product_or_a_stand_in() {
        let products = parse(
            r#"{ "products": [ { "slug": "dc-10", "name": "DC-10", "storefront": false,
                "features": ["Free"], "media": [ { "type": "image", "url": "lead.png" } ] } ] }"#,
        );
        let catalog = StoreCatalog::builtin();
        let lead = products.first();
        let base = catalog.edition("dc10-base").unwrap();
        // Off the storefront, only staff see the product's own copy.
        let staff = package_details(base, &products, lead, true).unwrap();
        assert_eq!(staff.features, ["Free"]);
        let customer = package_details(base, &products, lead, false).unwrap();
        assert_eq!(customer.features, base.includes);
        assert_eq!(customer.media[0].url, "lead.png");
        // DC-10 Premium has no product: its write-up and pictures are built in.
        let premium = catalog.edition("dc10-premium").unwrap();
        let details = package_details(premium, &products, lead, false).unwrap();
        assert_eq!(details.name, "DC-10 Premium");
        assert_eq!(details.media.len(), 6);
        assert!(package_details(premium, &products, None, false).is_none());
    }

    #[test]
    fn builtin_matches_contract() {
        let catalog = StoreCatalog::builtin();
        let bundle = catalog.bundle("dc10-complete").unwrap();
        assert_eq!(catalog.bundle_list_cents(bundle), 9998);
        assert_eq!(catalog.bundle_saving_cents(bundle), 999);
        assert_eq!(
            catalog
                .family_page_for_slug("md-10")
                .map(|(f, e)| (f.id.as_str(), e.id.as_str())),
            Some(("dc10", "md10"))
        );
        // The T-38s open their family page too, to pick a package or both.
        assert_eq!(
            catalog
                .family_page_for_slug("t-38n")
                .map(|(f, e)| (f.id.as_str(), e.id.as_str())),
            Some(("t38", "t-38n"))
        );
        assert_eq!(
            catalog
                .edition_for_entitlement("aerodynamics-md10")
                .map(|e| e.id.as_str()),
            Some("md10")
        );
    }
}
