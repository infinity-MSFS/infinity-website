//! Built-in store data: the copy the website catalog doesn't carry (family
//! descriptions, badges, compare rows, an edition's bullet list), plus the
//! editions, prices and bundles to fall back on for a family the catalog has
//! no `store` block for. [`super::catalog::StoreCatalog::build`] merges this
//! with the catalog; the catalog wins on names, prices, editions and bundles.

/// One SKU. `price_cents == 0` is a free edition: never a cart item.
pub struct EditionDef {
    pub id: &'static str,
    pub family: &'static str,
    pub name: &'static str,
    /// Short label for chips ("Premium" rather than "DC-10 Premium").
    pub chip: &'static str,
    pub entitlement: &'static str,
    /// The catalog product this edition is, when there is one.
    pub slug: Option<&'static str>,
    pub price_cents: u32,
    /// Price for owners of `.0`.
    pub owner_price: Option<(&'static str, u32)>,
    pub includes: &'static [&'static str],
}

pub struct BundleDef {
    pub id: &'static str,
    pub family: &'static str,
    pub name: &'static str,
    pub editions: &'static [&'static str],
    pub price_cents: u32,
    pub includes: &'static [&'static str],
}

/// A row of the family page's compare table: which columns (edition or
/// bundle ids) include the feature.
pub struct CompareRowDef {
    pub feature: &'static str,
    pub columns: &'static [&'static str],
}

pub struct FamilyDef {
    pub id: &'static str,
    pub name: &'static str,
    pub developer: &'static str,
    pub description: &'static str,
    /// The catalog product whose images stand in for the family.
    pub lead_slug: &'static str,
    pub editions: &'static [&'static str],
    pub bundles: &'static [&'static str],
    /// Whether `/aircraft/<slug>` of its editions opens the family page.
    pub family_page: bool,
    pub badges: &'static [&'static str],
    pub compare: &'static [CompareRowDef],
}

pub const EDITIONS: &[EditionDef] = &[
    // Free, needs no account and isn't sold; listed so the family page can
    // point at the Manager download.
    EditionDef {
        id: "dc10-base",
        family: "dc10",
        name: "DC-10",
        chip: "DC-10",
        entitlement: "aerodynamics-dc10",
        slug: Some("dc-10"),
        price_cents: 0,
        owner_price: None,
        includes: &["Base DC-10 airframe", "Flight model and core systems"],
    },
    EditionDef {
        id: "dc10-premium",
        family: "dc10",
        name: "DC-10 Premium",
        chip: "Premium",
        entitlement: "aerodynamics-dc10-prem",
        slug: None,
        price_cents: 4999,
        owner_price: None,
        includes: &[
            "Everything in the base DC-10",
            "Premium systems & equipment",
            "Shared Cockpit and the Systems viewer",
        ],
    },
    EditionDef {
        id: "md10",
        family: "dc10",
        name: "MD-10",
        chip: "MD-10",
        entitlement: "aerodynamics-md10",
        slug: Some("md-10"),
        price_cents: 4999,
        owner_price: None,
        includes: &[
            "MD-10 freighter variant",
            "Two-crew glass flight deck",
            "Shared Cockpit and the Systems viewer",
        ],
    },
    EditionDef {
        id: "t-38",
        family: "t38",
        name: "T-38 Talon",
        chip: "T-38",
        entitlement: "aerodynamics-t38c",
        slug: Some("t-38"),
        price_cents: 2999,
        owner_price: None,
        includes: &["T-38A/C Talon Professional"],
    },
    EditionDef {
        id: "t-38n",
        family: "t38",
        name: "T-38N & F-5B",
        chip: "T-38N & F-5B",
        entitlement: "aerodynamics-t38n",
        slug: Some("t-38n"),
        price_cents: 2999,
        owner_price: None,
        includes: &["T-38N / F-5B Professional"],
    },
];

pub const BUNDLES: &[BundleDef] = &[
    BundleDef {
        id: "dc10-complete",
        family: "dc10",
        name: "DC-10 Complete Bundle",
        editions: &["dc10-premium", "md10"],
        price_cents: 8999,
        includes: &[
            "DC-10 Premium",
            "MD-10 freighter",
            "Every future DC-10 family update",
        ],
    },
    BundleDef {
        id: "t38-complete",
        family: "t38",
        name: "T-38 Family Bundle",
        editions: &["t-38", "t-38n"],
        price_cents: 5499,
        includes: &["T-38A/C Talon Professional", "T-38N / F-5B Professional"],
    },
];

pub const FAMILIES: &[FamilyDef] = &[
    FamilyDef {
        id: "dc10",
        name: "DC-10 Family",
        developer: "Infinity Simulations",
        description: "The trijet, three ways: the free base DC-10, a Premium edition with the full systems and equipment, and the MD-10 freighter.",
        lead_slug: "dc-10",
        editions: &["dc10-base", "dc10-premium", "md10"],
        bundles: &["dc10-complete"],
        family_page: true,
        badges: &["New"],
        compare: &[
            CompareRowDef {
                feature: "Base DC-10 airframe",
                columns: &["dc10-base", "dc10-premium", "dc10-complete"],
            },
            CompareRowDef {
                feature: "Premium systems & equipment",
                columns: &["dc10-premium", "dc10-complete"],
            },
            CompareRowDef {
                feature: "MD-10 freighter variant",
                columns: &["md10", "dc10-complete"],
            },
            CompareRowDef {
                feature: "Shared Cockpit and the Systems viewer",
                columns: &["dc10-premium", "md10", "dc10-complete"],
            },
        ],
    },
    FamilyDef {
        id: "t38",
        name: "T-38 Family",
        developer: "Aerodynamics",
        description: "The supersonic trainer, plus the T-38N and F-5B. Buy either, or both together for less.",
        lead_slug: "t-38",
        editions: &["t-38", "t-38n"],
        bundles: &["t38-complete"],
        family_page: false,
        badges: &[],
        compare: &[],
    },
];
