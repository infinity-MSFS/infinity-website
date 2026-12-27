//! Which web manuals the site offers, and which catalog products link to
//! them. The Flight Manual picker lists these, and the aircraft page reads
//! them to show its Flight Manual card.

use infinity_ui::prelude::*;

use crate::auth::{Entitlements, use_auth};
use crate::state::{Catalog, use_catalog, use_customer_view};

pub const MANUAL_BASE_PATH: &str = "/manual";

/// The product whose release opens the Flight Manual section.
const OPENS_WITH: &str = "dc-10";

/// Whether the Flight Manual section is open to the public: once the DC-10
/// is on the storefront, `comingSoon` included. The worker's launch action
/// (`POST /v1/admin/launch/dc10`, run by `scripts/release-dc10.ps1` or the
/// manager's Developer → Launch button) puts it there, so the manuals open
/// with the aircraft and need no rebuild. Until then `/manual` and every
/// manual in it are for developers and beta testers only
/// ([`Entitlements::can_preview_manuals`]), whatever a manual's own release
/// state: everyone else sees "coming soon" on the docs page and the picker,
/// gets "not found" from a manual's address, and product pages keep pointing
/// at the in-sim EFB. After it, each manual's own release rule
/// ([`is_released`]) decides.
pub fn manuals_public(catalog: &Catalog) -> bool {
    catalog.on_sale(OPENS_WITH)
}

/// A debug build (`trunk serve`) opens every manual, drafts included, signed
/// in or not: a local preview of content that is still being written, where
/// the sign-in service is often not configured at all. Release builds — every
/// deploy (`scripts/deploy.ps1` builds `--release`) — keep the gates.
pub const LOCAL_PREVIEW: bool = cfg!(debug_assertions);

/// Whether the viewer may open the Flight Manual section at all.
pub fn section_open(entitlements: &Entitlements, catalog: &Catalog) -> bool {
    LOCAL_PREVIEW || manuals_public(catalog) || entitlements.can_preview_manuals()
}

pub struct SiteManual {
    /// `Manual::id`, which names its file in `public/manual-data/`.
    pub id: &'static str,
    /// The manual's name on the picker, e.g. "DC-10 Series".
    pub name: &'static str,
    /// One line under the name on the picker.
    pub description: &'static str,
    /// The aircraft the manual covers, as the picker lists them.
    pub covers: &'static [&'static str],
    /// Catalog products whose detail page links to this manual, each with the
    /// aircraft the manual opens on. The manual is public once any of them is
    /// on the storefront, and developer-only until then.
    pub products: &'static [ManualProduct],
    /// Still being written. Developer-only even once its aircraft is on the
    /// storefront, "coming soon" on the picker for everyone else, and linked
    /// from the product page only for those who can open it.
    pub draft: bool,
}

pub struct ManualProduct {
    pub slug: &'static str,
    pub aircraft: &'static str,
}

pub const SITE_MANUALS: &[SiteManual] = &[
    SiteManual {
        id: "t38",
        name: "T-38A/C Talon Professional",
        description: "The Air Force's supersonic trainer, in its original and avionics-modernized forms.",
        covers: &["T-38A", "T-38C"],
        products: &[ManualProduct {
            slug: "t-38",
            aircraft: "T-38A",
        }],
        draft: false,
    },
    SiteManual {
        id: "t38n",
        name: "T-38N / F-5B Professional",
        description: "NASA's glass-cockpit Talon and the two-seat Freedom Fighter trainer.",
        covers: &["T-38N", "F-5B"],
        products: &[ManualProduct {
            slug: "t-38n",
            aircraft: "T-38N",
        }],
        // The F-5B's reference speeds and limits aren't confirmed yet; its
        // limitations page says not to publish them until they are.
        draft: true,
    },
    SiteManual {
        id: "dc10",
        name: "DC-10 Series",
        description: "One study-level manual for the three-crew DC-10, the KC-10A tanker and the two-crew MD-10.",
        covers: &["DC-10", "KC-10", "MD-10"],
        products: &[
            ManualProduct {
                slug: "dc-10",
                aircraft: "DC-10",
            },
            // Not in the catalog yet; its page links here once it is.
            ManualProduct {
                slug: "kc-10",
                aircraft: "KC-10",
            },
            ManualProduct {
                slug: "md-10",
                aircraft: "MD-10",
            },
        ],
        draft: false,
    },
];

pub fn find_site_manual(id: &str) -> Option<&'static SiteManual> {
    SITE_MANUALS.iter().find(|manual| manual.id == id)
}

pub fn manual_path(id: &str) -> String {
    format!("{MANUAL_BASE_PATH}/{id}")
}

/// `?aircraft=…` opening a manual on one of its aircraft.
pub fn aircraft_query(aircraft: &str) -> String {
    let value = String::from(js_sys::encode_uri_component(&aircraft.to_lowercase()));
    format!("?aircraft={value}")
}

/// Whether one of the manual's aircraft is on the storefront.
pub fn aircraft_on_sale(manual: &SiteManual, catalog: &Catalog) -> bool {
    manual
        .products
        .iter()
        .any(|product| catalog.on_sale(product.slug))
}

/// Whether a manual is public: the section is ([`manuals_public`]), the
/// manual isn't a draft, and one of its aircraft is on the storefront (the
/// same rule as the aircraft detail page). Until then only developers and beta
/// testers may read it. False while the catalog loads.
pub fn is_released(manual: &SiteManual, catalog: &Catalog) -> bool {
    manuals_public(catalog) && !manual.draft && aircraft_on_sale(manual, catalog)
}

/// The link from a product's page: its manual, opened on its aircraft, for a
/// viewer who may open it. That is the manual page's own rule: anyone once it
/// is released ([`is_released`]), developers and beta testers before that,
/// except a developer viewing the store as a customer. None for everyone
/// else, so the page keeps pointing them at the in-sim EFB.
pub fn use_manual_link(product_slug: &str) -> Signal<Option<String>> {
    let found = SITE_MANUALS.iter().find_map(|manual| {
        let product = manual.products.iter().find(|p| p.slug == product_slug)?;
        Some((
            manual,
            format!(
                "{}{}",
                manual_path(manual.id),
                aircraft_query(product.aircraft)
            ),
        ))
    });
    let auth = use_auth();
    let catalog = use_catalog();
    let customer = use_customer_view().0;
    Signal::derive(move || {
        let (manual, link) = found.as_ref()?;
        let preview = LOCAL_PREVIEW || auth.entitlements.with(Entitlements::can_preview_manuals);
        ((preview && !customer.get()) || is_released(manual, &catalog)).then(|| link.clone())
    })
}
