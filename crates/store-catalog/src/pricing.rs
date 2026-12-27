//! The cart's pricing engine, for the live preview. Pure: a cart of edition
//! ids, the store catalog and what the account owns in, a [`Quote`] out. All
//! money is integer cents. The worker applies the same rules and is the price
//! authority at checkout.

use super::catalog::{Bundle, Edition, StoreCatalog};

/// One priced edition: what it costs here, and its list price.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EditionLine {
    pub edition: Edition,
    pub price_cents: u32,
    pub list_cents: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Line {
    Edition(EditionLine),
    /// Every edition of a bundle was in the cart, so they sell as the bundle.
    Bundle {
        bundle: Bundle,
        children: Vec<EditionLine>,
    },
}

impl Line {
    pub fn name(&self) -> &str {
        match self {
            Line::Edition(line) => &line.edition.name,
            Line::Bundle { bundle, .. } => &bundle.name,
        }
    }

    pub fn list_cents(&self) -> u32 {
        match self {
            Line::Edition(line) => line.list_cents,
            Line::Bundle { children, .. } => children.iter().map(|c| c.list_cents).sum(),
        }
    }

    pub fn price_cents(&self) -> u32 {
        match self {
            Line::Edition(line) => line.price_cents,
            Line::Bundle { bundle, .. } => bundle.price_cents,
        }
    }

    pub fn saving_cents(&self) -> u32 {
        self.list_cents().saturating_sub(self.price_cents())
    }

    pub fn editions(&self) -> Vec<&Edition> {
        match self {
            Line::Edition(line) => vec![&line.edition],
            Line::Bundle { children, .. } => children.iter().map(|c| &c.edition).collect(),
        }
    }
}

/// The cart holds part of a bundle: the rest costs `extra_cents` more.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Upsell {
    pub bundle: Bundle,
    pub missing: Vec<Edition>,
    pub extra_cents: u32,
    pub saving_cents: u32,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Quote {
    pub lines: Vec<Line>,
    pub upsells: Vec<Upsell>,
    /// List price of everything in the quote.
    pub subtotal_cents: u32,
    /// Saved by completing bundles.
    pub bundle_savings_cents: u32,
    /// Saved by owner discounts.
    pub owner_savings_cents: u32,
    pub total_cents: u32,
}

impl Quote {
    pub fn savings_cents(&self) -> u32 {
        self.bundle_savings_cents + self.owner_savings_cents
    }

    /// Editions being paid for, bundle children included.
    pub fn item_count(&self) -> usize {
        self.lines.iter().map(|l| l.editions().len()).sum()
    }

    pub fn is_empty(&self) -> bool {
        self.lines.is_empty()
    }
}

/// Whether an edition can go in the cart: known, paid, on sale, not already
/// owned.
pub fn can_add(catalog: &StoreCatalog, id: &str, owned: &[String]) -> bool {
    catalog
        .edition(id)
        .is_some_and(|e| !e.is_free() && !catalog.is_coming_soon(e) && !owns(owned, e))
}

pub fn owns(owned: &[String], edition: &Edition) -> bool {
    owned.contains(&edition.entitlement)
}

/// A bundle is offered only when the account owns none of it. There is no
/// partial-bundle pricing.
pub fn bundle_offered(catalog: &StoreCatalog, bundle: &Bundle, owned: &[String]) -> bool {
    catalog.bundle_editions(bundle).all(|e| !owns(owned, e))
}

fn edition_line(edition: &Edition, owned: &[String]) -> EditionLine {
    let discounted = edition
        .owner_price
        .as_ref()
        .filter(|o| owned.contains(&o.requires))
        .map(|o| o.price_cents.min(edition.price_cents));
    EditionLine {
        edition: edition.clone(),
        price_cents: discounted.unwrap_or(edition.price_cents),
        list_cents: edition.price_cents,
    }
}

/// Price a cart. Unknown, free, coming-soon and owned editions are dropped; a complete set
/// of a bundle's editions becomes one bundle line; a partial set yields an
/// upsell.
pub fn price_cart(cart: &[String], catalog: &StoreCatalog, owned: &[String]) -> Quote {
    // Catalog order, deduplicated, so the quote doesn't depend on click order.
    let mut items: Vec<&Edition> = catalog
        .editions
        .iter()
        .filter(|e| cart.contains(&e.id))
        .filter(|e| can_add(catalog, &e.id, owned))
        .collect();

    let mut lines = Vec::new();
    let mut upsells = Vec::new();

    for bundle in catalog
        .bundles
        .iter()
        .filter(|b| bundle_offered(catalog, b, owned))
    {
        let components: Vec<&Edition> = catalog.bundle_editions(bundle).collect();
        let (in_cart, missing): (Vec<&Edition>, Vec<&Edition>) = components
            .iter()
            .copied()
            .partition(|e| items.iter().any(|i| i.id == e.id));

        if components.is_empty() || in_cart.is_empty() {
            continue;
        }
        if missing.is_empty() {
            items.retain(|i| !components.iter().any(|c| c.id == i.id));
            lines.push(Line::Bundle {
                bundle: bundle.clone(),
                children: components
                    .iter()
                    .map(|e| EditionLine {
                        edition: (*e).clone(),
                        price_cents: e.price_cents,
                        list_cents: e.price_cents,
                    })
                    .collect(),
            });
        } else {
            let have: u32 = in_cart.iter().map(|e| e.price_cents).sum();
            upsells.push(Upsell {
                bundle: bundle.clone(),
                missing: missing.into_iter().cloned().collect(),
                extra_cents: bundle.price_cents.saturating_sub(have),
                saving_cents: catalog.bundle_saving_cents(bundle),
            });
        }
    }

    lines.extend(
        items
            .into_iter()
            .map(|e| Line::Edition(edition_line(e, owned))),
    );

    let subtotal_cents = lines.iter().map(Line::list_cents).sum();
    let bundle_savings_cents = lines
        .iter()
        .filter(|l| matches!(l, Line::Bundle { .. }))
        .map(Line::saving_cents)
        .sum();
    let owner_savings_cents = lines
        .iter()
        .filter(|l| matches!(l, Line::Edition(_)))
        .map(Line::saving_cents)
        .sum();
    let total_cents = lines.iter().map(Line::price_cents).sum();

    Quote {
        lines,
        upsells,
        subtotal_cents,
        bundle_savings_cents,
        owner_savings_cents,
        total_cents,
    }
}

/// `$49.99` from 4999. Integer math only.
pub fn format_cents(cents: u32) -> String {
    format!("${}.{:02}", cents / 100, cents % 100)
}

/// `Free` for zero, the dollar amount otherwise.
pub fn format_price(cents: u32) -> String {
    if cents == 0 {
        "Free".to_string()
    } else {
        format_cents(cents)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::StoreCatalog;

    fn builtin() -> StoreCatalog {
        StoreCatalog::builtin()
    }

    fn cart(ids: &[&str]) -> Vec<String> {
        ids.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn single_edition_at_list_price() {
        let q = price_cart(&cart(&["md10"]), &builtin(), &[]);
        assert_eq!(q.lines.len(), 1);
        assert_eq!(q.subtotal_cents, 4999);
        assert_eq!(q.savings_cents(), 0);
        assert_eq!(q.total_cents, 4999);
    }

    #[test]
    fn complete_bundle_collapses_to_one_line() {
        let q = price_cart(&cart(&["md10", "dc10-premium"]), &builtin(), &[]);
        assert_eq!(q.lines.len(), 1);
        let Line::Bundle { bundle, children } = &q.lines[0] else {
            panic!("expected a bundle line, got {:?}", q.lines[0]);
        };
        assert_eq!(bundle.id, "dc10-complete");
        assert_eq!(children.len(), 2);
        assert_eq!(q.subtotal_cents, 9998);
        assert_eq!(q.bundle_savings_cents, 999);
        assert_eq!(q.total_cents, 8999);
        assert_eq!(q.item_count(), 2);
        assert!(q.upsells.is_empty());
    }

    #[test]
    fn bundle_detection_ignores_order_and_duplicates() {
        let q = price_cart(
            &cart(&["dc10-premium", "md10", "md10", "dc10-premium"]),
            &builtin(),
            &[],
        );
        assert_eq!(q.lines.len(), 1);
        assert_eq!(q.total_cents, 8999);
    }

    #[test]
    fn bundle_alongside_other_editions() {
        let q = price_cart(&cart(&["t-38", "md10", "dc10-premium"]), &builtin(), &[]);
        assert_eq!(q.lines.len(), 2);
        assert_eq!(q.subtotal_cents, 9998 + 2999);
        assert_eq!(q.total_cents, 8999 + 2999);
        assert_eq!(q.savings_cents(), 999);
    }

    #[test]
    fn upsell_amount_is_bundle_price_minus_cart_part() {
        let q = price_cart(&cart(&["dc10-premium"]), &builtin(), &[]);
        assert_eq!(q.upsells.len(), 1);
        let upsell = &q.upsells[0];
        assert_eq!(upsell.bundle.id, "dc10-complete");
        assert_eq!(upsell.missing.len(), 1);
        assert_eq!(upsell.missing[0].id, "md10");
        assert_eq!(upsell.extra_cents, 4000);
        assert_eq!(upsell.saving_cents, 999);
        // The nudge doesn't change what is in the cart.
        assert_eq!(q.total_cents, 4999);
    }

    #[test]
    fn upsell_stays_within_the_family() {
        let q = price_cart(&cart(&["t-38"]), &builtin(), &[]);
        assert_eq!(q.upsells.len(), 1);
        let upsell = &q.upsells[0];
        assert_eq!(upsell.bundle.id, "t38-complete");
        assert_eq!(upsell.missing[0].id, "t-38n");
        assert_eq!(upsell.extra_cents, 2500);
        assert_eq!(upsell.saving_cents, 499);
    }

    #[test]
    fn owned_editions_are_excluded() {
        let owned = cart(&["aerodynamics-md10"]);
        let q = price_cart(&cart(&["md10"]), &builtin(), &owned);
        assert!(q.is_empty());
        assert_eq!(q.total_cents, 0);
        assert!(!can_add(&builtin(), "md10", &owned));
        assert!(can_add(&builtin(), "dc10-premium", &owned));
    }

    #[test]
    fn owning_part_of_a_bundle_withdraws_it() {
        let owned = cart(&["aerodynamics-md10"]);
        // Premium alone: no upsell towards a bundle the account can't complete.
        let q = price_cart(&cart(&["dc10-premium"]), &builtin(), &owned);
        assert!(q.upsells.is_empty());
        assert_eq!(q.total_cents, 4999);
        // Both in the cart (one stale): Premium at list, no bundle line.
        let q = price_cart(&cart(&["dc10-premium", "md10"]), &builtin(), &owned);
        assert_eq!(q.lines.len(), 1);
        assert!(matches!(q.lines[0], Line::Edition(_)));
        assert_eq!(q.total_cents, 4999);
        let catalog = builtin();
        assert!(!bundle_offered(
            &catalog,
            catalog.bundle("dc10-complete").unwrap(),
            &owned
        ));
    }

    #[test]
    fn free_and_unknown_editions_are_not_cart_items() {
        let q = price_cart(&cart(&["dc10-base", "nonsense"]), &builtin(), &[]);
        assert!(q.is_empty());
        assert!(!can_add(&builtin(), "dc10-base", &[]));
        assert!(!can_add(&builtin(), "nonsense", &[]));
    }

    #[test]
    fn t38_pair_collapses_into_its_bundle() {
        let q = price_cart(&cart(&["t-38", "t-38n"]), &builtin(), &[]);
        assert_eq!(q.subtotal_cents, 5998);
        assert_eq!(q.total_cents, 5499);
        // A T-38 owner pays the plain T-38N price: no owner discount.
        let owned = cart(&["aerodynamics-t38c"]);
        let q = price_cart(&cart(&["t-38n"]), &builtin(), &owned);
        assert_eq!(q.owner_savings_cents, 0);
        assert_eq!(q.total_cents, 2999);
    }

    #[test]
    fn totals_are_exact_cents() {
        let q = price_cart(
            &cart(&["dc10-premium", "md10", "t-38", "t-38n"]),
            &builtin(),
            &cart(&["aerodynamics-t38c"]),
        );
        // t-38 owned → dropped; bundle 89.99 + t-38n 29.99.
        assert_eq!(q.total_cents, 8999 + 2999);
        assert_eq!(q.subtotal_cents, 9998 + 2999);
        assert_eq!(
            q.subtotal_cents - q.savings_cents(),
            q.total_cents,
            "subtotal − savings must equal total"
        );
    }

    #[test]
    fn formats_cents() {
        assert_eq!(format_cents(4999), "$49.99");
        assert_eq!(format_cents(8999), "$89.99");
        assert_eq!(format_cents(4000), "$40.00");
        assert_eq!(format_cents(5), "$0.05");
        assert_eq!(format_price(0), "Free");
    }

    #[test]
    fn prices_follow_the_catalog() {
        let products = serde_json::from_str::<crate::WebsiteCatalog>(
            r#"{ "products": [ { "slug": "dc-10", "name": "DC-10", "store": { "family": "dc10",
                "editions": [
                    { "id": "dc10-premium", "name": "DC-10 Premium", "entitlement": "aerodynamics-dc10-prem", "priceCents": 5999 },
                    { "id": "md10", "name": "MD-10", "entitlement": "aerodynamics-md10", "priceCents": 4999 }
                ],
                "bundles": [ { "id": "dc10-complete", "name": "Complete", "editions": ["dc10-premium", "md10"], "priceCents": 9499 } ]
            } } ] }"#,
        )
        .unwrap()
        .products;
        let catalog = StoreCatalog::build(&products);
        let q = price_cart(&cart(&["dc10-premium"]), &catalog, &[]);
        assert_eq!(q.total_cents, 5999);
        assert_eq!(q.upsells[0].extra_cents, 9499 - 5999);
        assert_eq!(q.upsells[0].saving_cents, 5999 + 4999 - 9499);
        let q = price_cart(&cart(&["dc10-premium", "md10"]), &catalog, &[]);
        assert_eq!(q.lines.len(), 1);
        assert_eq!(q.lines[0].name(), "Complete");
        assert_eq!(q.subtotal_cents, 5999 + 4999);
        assert_eq!(q.total_cents, 9499);
    }
}
