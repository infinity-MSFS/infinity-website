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
    /// Short label for the edition selector, the compare table and chips
    /// ("DC-Premium" rather than "DC-10 Premium").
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

/// A heading and its lines in the family page's full feature list.
pub struct FeatureGroupDef {
    pub title: &'static str,
    pub items: &'static [&'static str],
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
    /// The full feature list under the compare table: what every edition
    /// has, the free one included. What only some editions have belongs in
    /// `compare`.
    pub features: &'static [FeatureGroupDef],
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
        includes: &[
            "DC-10-30 passenger and freighter",
            "DC-10-30 fire tanker and KC-10A",
            "Complex systems simulation, down to the circuit breakers",
            "Electronic flight bag with performance, charts and ground ops",
            "Virtual flight crew",
            "Classic equipment fit",
            "No account needed",
        ],
    },
    EditionDef {
        id: "dc10-premium",
        family: "dc10",
        name: "DC-10 Premium",
        chip: "DC-Premium",
        entitlement: "aerodynamics-dc10-prem",
        slug: None,
        price_cents: 4999,
        owner_price: None,
        includes: &[
            "Every DC-10: the -10, -15, -30, -40 and KDC-10",
            "Professional equipment: INS-61B, HT-9100, digital instruments, EGPWS",
            "Systems viewer, failures and Shared Cockpit",
            "Does not include the MD-10",
        ],
    },
    EditionDef {
        id: "md10",
        family: "dc10",
        name: "MD-10",
        chip: "MD-Premium",
        entitlement: "aerodynamics-md10",
        slug: Some("md-10"),
        price_cents: 4999,
        owner_price: None,
        includes: &[
            "MD-10-10 and MD-10-30 freighters",
            "Two-crew glass flight deck, with or without HUD",
            "ACARS through Hoppie or SayIntentions",
            "Systems viewer, failures and Shared Cockpit",
            "Does not include the Premium DC-10s or their equipment",
        ],
    },
    EditionDef {
        id: "t-38",
        family: "t38",
        name: "T-38A/C Talon",
        chip: "T-38A/C",
        entitlement: "aerodynamics-t38c",
        slug: Some("t-38"),
        price_cents: 2999,
        owner_price: None,
        includes: &["T-38A and T-38C Talon", "USAF supersonic trainer"],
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
        includes: &["T-38N Talon", "F-5B Freedom Fighter"],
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
            "DC-10 Premium and the MD-10",
            "Every variant and all Professional equipment",
            "Systems viewer, failures and Shared Cockpit",
        ],
    },
    BundleDef {
        id: "t38-complete",
        family: "t38",
        name: "T-38 Family Bundle",
        editions: &["t-38", "t-38n"],
        price_cents: 5499,
        includes: &["T-38A/C Talon", "T-38N and F-5B"],
    },
];

pub const FAMILIES: &[FamilyDef] = &[
    FamilyDef {
        id: "dc10",
        name: "DC-10 Family",
        developer: "Infinity Simulations",
        description: "The DC-10 is free to fly: the -30 passenger and freighter, the fire tanker and the KC-10A, no account needed. \
                      DC-10 Premium adds every other DC-10 (the -10, -15, -40 and KDC-10) and the Professional equipment. \
                      The MD-10 is its own aircraft: the two-crew glass freighter conversion, without the Premium DC-10s. \
                      Either one unlocks the Systems viewer, failures and Shared Cockpit. Want both? Take the Complete Bundle.",
        lead_slug: "dc-10",
        editions: &["dc10-base", "dc10-premium", "md10"],
        bundles: &["dc10-complete"],
        family_page: true,
        badges: &["New"],
        compare: &[
            CompareRowDef {
                feature: "Complex systems simulation",
                columns: &["dc10-base", "dc10-premium", "md10", "dc10-complete"],
            },
            CompareRowDef {
                feature: "Electronic flight bag: SimBrief, Navigraph charts, performance",
                columns: &["dc10-base", "dc10-premium", "md10", "dc10-complete"],
            },
            CompareRowDef {
                feature: "Virtual flight crew",
                columns: &["dc10-base", "dc10-premium", "md10", "dc10-complete"],
            },
            CompareRowDef {
                feature: "Cargo, passenger, fuel and pushback operations",
                columns: &["dc10-base", "dc10-premium", "md10", "dc10-complete"],
            },
            CompareRowDef {
                feature: "DC-10-30, fire tanker and KC-10A",
                columns: &["dc10-base", "dc10-premium", "md10", "dc10-complete"],
            },
            CompareRowDef {
                feature: "DC-10-10, -15, -40 and KDC-10",
                columns: &["dc10-premium", "dc10-complete"],
            },
            CompareRowDef {
                feature: "Professional equipment (INS, FMS, digital instruments, EGPWS)",
                columns: &["dc10-premium", "dc10-complete"],
            },
            CompareRowDef {
                feature: "MD-10-10 and MD-10-30 freighters",
                columns: &["md10", "dc10-complete"],
            },
            CompareRowDef {
                feature: "KC-10A: ACARS/CPDLC (Hoppie, SayIntentions)",
                columns: &["dc10-base", "dc10-premium", "md10", "dc10-complete"],
            },
            CompareRowDef {
                feature: "MD-10: ACARS (Hoppie, SayIntentions)",
                columns: &["md10", "dc10-complete"],
            },
            CompareRowDef {
                feature: "Systems viewer",
                columns: &["dc10-premium", "md10", "dc10-complete"],
            },
            CompareRowDef {
                feature: "Failures: random and per system",
                columns: &["dc10-premium", "md10", "dc10-complete"],
            },
            CompareRowDef {
                feature: "Shared Cockpit",
                columns: &["dc10-premium", "md10", "dc10-complete"],
            },
        ],
        features: &[
            FeatureGroupDef {
                title: "Integrations",
                items: &[
                    "KC-10A: ACARS/CPDLC through Hoppie or SayIntentions",
                    "GSX Pro: boarding, cargo, services and pushback from the tablet",
                    "SimBrief: route, fuel and payload from your latest flight plan",
                    "Navigraph charts with your aircraft on them (Navigraph subscription)",
                    "Community mods, with a documented modding API",
                ],
            },
            FeatureGroupDef {
                title: "Controls and setup",
                items: &[
                    "Custom keybinds: put any cockpit control on your own buttons and keys",
                    "Casual or Fully Simulated realism, with a realism rating after the flight",
                    "Wear and switch positions carried from one flight to the next",
                    "One-press states from cold and dark to ready for takeoff, plus your own saved states",
                ],
            },
            FeatureGroupDef {
                title: "Systems",
                items: &[
                    "Hydraulics, electrics, fuel and pneumatics simulated as working networks",
                    "Individual circuit breakers",
                    "Engines, APU, air conditioning, pressurization, anti-ice and fire protection",
                    "Autopilot, flight director and autothrottle, with autoland",
                    "Weather radar and ground proximity warning",
                ],
            },
            FeatureGroupDef {
                title: "Flight deck and crew",
                items: &[
                    "Working flight engineer's station on the DC-10 and KC-10A",
                    "Virtual first officer and flight engineer: off, manual or automatic",
                    "Checklists the virtual crew can run with you",
                    "Choice of classic navigation on the DC-10, including Carousel IV-A and AINS-70",
                ],
            },
            FeatureGroupDef {
                title: "Electronic flight bag",
                items: &[
                    "Takeoff, enroute and landing performance",
                    "The full flight manual, searchable in the cockpit",
                    "Web browser, notes and imported PDFs",
                    "Pair a real tablet or a browser through the Infinity Manager",
                ],
            },
            FeatureGroupDef {
                title: "Ground handling and tankers",
                items: &[
                    "Cargo loaded position by position, passengers seat by seat",
                    "Ground power, air, stairs, servicing and pushback, with or without GSX",
                    "KC-10A air refueling: boom, and hose and drogue",
                    "Fire tanker retardant loading and drops",
                ],
            },
        ],
    },
    FamilyDef {
        id: "t38",
        name: "T-38 Family",
        developer: "Aerodynamics",
        description: "Two packages: the T-38A/C Talon, the USAF's supersonic trainer, and the T-38N with the F-5B. \
                      Pick the one you want, or take both in the Family Bundle.",
        lead_slug: "t-38",
        editions: &["t-38", "t-38n"],
        bundles: &["t38-complete"],
        family_page: true,
        badges: &[],
        compare: &[
            CompareRowDef {
                feature: "T-38A and T-38C Talon",
                columns: &["t-38", "t38-complete"],
            },
            CompareRowDef {
                feature: "T-38N Talon",
                columns: &["t-38n", "t38-complete"],
            },
            CompareRowDef {
                feature: "F-5B Freedom Fighter",
                columns: &["t-38n", "t38-complete"],
            },
        ],
        features: &[],
    },
];
