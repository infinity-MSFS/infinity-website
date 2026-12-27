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
    /// Its package details, for an edition whose copy isn't in the catalog.
    /// The DC-10 launch puts only the free DC-10's product on the storefront,
    /// so copy in the MD-10's catalog entry wouldn't show to customers.
    pub details: Option<DetailsDef>,
}

/// An edition's package details.
pub struct DetailsDef {
    /// One entry per paragraph.
    pub description: &'static [&'static str],
    pub features: &'static [&'static str],
    /// Label and value.
    pub specs: &'static [(&'static str, &'static str)],
    /// YouTube id of its trailer, shown before the pictures.
    pub video: Option<&'static str>,
    /// Its pictures: file names under [`DC10_IMAGES`], without `.webp`. Each
    /// has a small copy for the thumbnail strip, named `<file>-thumb.webp`.
    pub pictures: &'static [&'static str],
}

/// Where the DC-10 family's pictures are.
pub const DC10_IMAGES: &str = "https://cdn.infinity-simulations.com/images/dc10-images/";

/// The trailer DC-10 Premium and the MD-10 share.
const DC10_PREMIUM_TRAILER: &str = "-cy5BBbBq4U";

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
        details: None,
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
        details: Some(DetailsDef {
            description: &[
                "DC-10 Premium adds the rest of the DC-10 family to the free aircraft: the short-wing DC-10-10, the DC-10-15 for hot and high airfields, the Pratt & Whitney powered DC-10-40, and the KDC-10. They differ where it counts, in their engines, wing, landing gear and fuel tanks, and so in how they fly.",
                "It also opens the Professional equipment, the upgrades airlines fitted to their DC-10s over the years. Trade the original dials for electronic displays or full flat panels, navigate with an INS-61B or the GPS-based HT-9100, and add TCAS, a terrain display or EGPWS. You choose each item on the cockpit tablet, so your DC-10 can be as original or as modern as you like.",
                "The Systems viewer shows the hydraulics, electrics, fuel and air at work while you fly. Set up failures yourself or let them surprise you, and share the flight deck with up to two friends in Shared Cockpit. Keep Infinity Manager running and signed in when you fly: it unlocks what you bought.",
            ],
            features: &[
                "Everything in the free DC-10",
                "DC-10-10 passenger and freighter",
                "DC-10-10 fire tanker",
                "DC-10-15, the short-wing DC-10 with more power",
                "DC-10-40 passenger and freighter with JT9D engines",
                "DC-10-40 refueler with two wing pods",
                "KDC-10 with refueling boom and boom operator's station",
                "Collins INS-61B or GPS-based HT-9100 navigation",
                "Electronic ADI and HSI, or full flat-panel displays",
                "Digital engine, fuel and vertical speed instruments",
                "TCAS, terrain display and EGPWS",
                "Digital radios and transponder",
                "Systems viewer with live system diagrams",
                "Failures: random, scheduled or on demand",
                "Shared Cockpit for up to three people",
            ],
            specs: &[
                ("Engines, DC-10-10", "3 × CF6-6D"),
                ("Engines, DC-10-15", "3 × CF6-50C2F"),
                ("Engines, DC-10-40", "3 × JT9D-59A"),
                ("Engines, KDC-10", "3 × CF6-50C2"),
                ("Wingspan, -10 and -15", "155 ft 5 in"),
                ("Wingspan, -40 and KDC-10", "165 ft 4 in"),
                ("Fuel Capacity, DC-10-10", "145,400 lb"),
                ("Fuel Capacity, DC-10-40", "232,500 lb"),
            ],
            video: Some(DC10_PREMIUM_TRAILER),
            pictures: &[
                "dc-premium-1",
                "dc-premium-2",
                "dc-premium-3",
                "dc-premium-4",
                "dc-premium-5",
            ],
        }),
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
        details: Some(DetailsDef {
            description: &[
                "The MD-10 is the DC-10's second career: freighters rebuilt with the MD-11's two-crew glass flight deck. You get the short-wing MD-10-10 and the long-wing MD-10-30, each with or without a head-up display for the captain.",
                "Six display units replace the dials, automatic controllers do the flight engineer's work, and a Pegasus flight management system takes over from the inertial sets. The airframe, engines and systems are still the DC-10's, so it flies like the DC-10 it was built from while you operate it like an MD-11.",
                "Send your SimBrief route from the tablet to the FMS, and request departure and oceanic clearances by ACARS through Hoppie or SayIntentions. The Systems viewer, failures and Shared Cockpit are included. Keep Infinity Manager running and signed in when you fly: it unlocks what you bought.",
            ],
            features: &[
                "MD-10-10 and MD-10-30 freighters",
                "Two-crew glass flight deck with six display units",
                "Captain's head-up display on the HUD versions",
                "Pegasus flight management system",
                "Automatic system controllers in place of the flight engineer",
                "System diagrams and alerts on the flight deck displays",
                "Autopilot and autothrottle with autoland",
                "ACARS through Hoppie or SayIntentions, with departure and oceanic clearances",
                "EGPWS with voice warnings",
                "Virtual first officer who runs the checklists with you",
                "Main-deck and lower-hold cargo, loaded position by position",
                "Electronic flight bag with SimBrief and Navigraph charts",
                "Systems viewer with live system diagrams",
                "Failures: random, scheduled or on demand",
                "Shared Cockpit for up to three people",
            ],
            specs: &[
                ("Engines, MD-10-10", "3 × CF6-6D"),
                ("Engines, MD-10-30", "3 × CF6-50C2"),
                ("Max Takeoff Weight, -10", "440,000 lb"),
                ("Max Takeoff Weight, -30", "580,000 lb"),
                ("Wingspan, MD-10-10", "155 ft 5 in"),
                ("Wingspan, MD-10-30", "165 ft 4 in"),
                ("Fuel Capacity, MD-10-10", "145,400 lb"),
                ("Fuel Capacity, MD-10-30", "243,200 lb"),
            ],
            video: Some(DC10_PREMIUM_TRAILER),
            pictures: &[
                "md-premium-1",
                "md-premium-2",
                "md-premium-3",
                "md-premium-4",
            ],
        }),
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
        details: None,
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
        details: None,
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
