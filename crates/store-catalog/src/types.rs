//! The website catalog as the worker serves it (`GET /v1/website/catalog`).

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MediaItem {
    #[serde(rename = "type", default)]
    pub kind: String,
    pub url: String,
    #[serde(default)]
    pub thumbnail: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpecItem {
    pub label: String,
    pub value: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AircraftProduct {
    pub slug: String,
    pub name: String,
    #[serde(default)]
    pub developer: String,
    #[serde(default)]
    pub card_image: String,
    #[serde(default)]
    pub entitlement_ids: Vec<String>,
    #[serde(default = "yes")]
    pub storefront: bool,
    /// On the storefront to look at, not to buy yet. The worker then keeps
    /// the `store` block from everyone but developers.
    #[serde(default)]
    pub coming_soon: bool,
    #[serde(default)]
    pub collaborators: Option<String>,
    #[serde(default)]
    pub platform_note: Option<String>,
    #[serde(default)]
    pub price_display: Option<String>,
    #[serde(default)]
    pub short_description: Option<String>,
    #[serde(default)]
    pub long_description: Vec<String>,
    #[serde(default)]
    pub features: Vec<String>,
    #[serde(default)]
    pub specs: Vec<SpecItem>,
    #[serde(default)]
    pub media: Vec<MediaItem>,
    #[serde(default)]
    pub support_discord_url: Option<String>,
    #[serde(default)]
    pub tutorial_url: Option<String>,
    // The legacy `showManual` flag is deliberately not read: it hid a "manual
    // coming soon" placeholder, a state that no longer exists now the manual
    // ships in the in-sim EFB. Drop the manual surfaces with
    // `manualLocation: ""` instead.
    /// Where this aircraft's flight manual lives. `None` means the in-sim EFB
    /// wording shared by every Infinity aircraft; an empty string hides the
    /// manual tile and card entirely. See [`AircraftProduct::manual_location`].
    #[serde(default)]
    pub manual_location: Option<String>,
    #[serde(default)]
    pub eula_company: Option<String>,
    #[serde(default)]
    pub eula_product_ref: Option<String>,
    #[serde(default)]
    pub eula_copyright: Option<String>,
    #[serde(default)]
    pub eula_disclaimer: Option<String>,
    #[serde(default)]
    pub eula_extra_sections: Vec<EulaSection>,
    #[serde(default)]
    pub owner_discount: Option<OwnerDiscount>,
    #[serde(default)]
    pub dev_only: bool,
    #[serde(default)]
    pub is_server_down: bool,
    /// Editions and bundles for the cart checkout. Optional: a product
    /// without it keeps the single-product checkout. A malformed block reads
    /// as absent rather than failing the whole catalog.
    #[serde(default, deserialize_with = "lenient")]
    pub store: Option<ProductStore>,
}

fn yes() -> bool {
    true
}

/// Where every Infinity aircraft carries its manual unless the catalog says
/// otherwise.
pub const DEFAULT_MANUAL_LOCATION: &str = "In the cockpit EFB, under the Aircraft tab";

impl AircraftProduct {
    /// The manual location to show, or `None` when the product has no manual.
    pub fn manual_location(&self) -> Option<&str> {
        let location = self
            .manual_location
            .as_deref()
            .unwrap_or(DEFAULT_MANUAL_LOCATION);
        (!location.trim().is_empty()).then_some(location)
    }

    pub fn entitlements(&self) -> Vec<String> {
        if self.entitlement_ids.is_empty() {
            vec![self.slug.clone()]
        } else {
            self.entitlement_ids.clone()
        }
    }
}

/// A product's `store` block in the website catalog. Products that share a
/// `family` form one family page.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProductStore {
    pub family: String,
    #[serde(default)]
    pub editions: Vec<StoreEdition>,
    #[serde(default)]
    pub bundles: Vec<StoreBundle>,
}

/// One sold edition. The Stripe price id and Auth0 role in the catalog are
/// the worker's business and aren't read here.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StoreEdition {
    pub id: String,
    pub name: String,
    pub entitlement: String,
    pub price_cents: u32,
    #[serde(default)]
    pub owner_price: Option<StoreOwnerPrice>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StoreOwnerPrice {
    /// The entitlement that earns the owner price.
    pub requires: String,
    pub price_cents: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StoreBundle {
    pub id: String,
    pub name: String,
    pub editions: Vec<String>,
    pub price_cents: u32,
}

/// `T` when the value parses as one, `None` otherwise (and when absent).
fn lenient<'de, D, T>(d: D) -> Result<Option<T>, D::Error>
where
    D: serde::Deserializer<'de>,
    T: serde::de::DeserializeOwned,
{
    let value = Option::<serde_json::Value>::deserialize(d)?;
    Ok(value.and_then(|v| serde_json::from_value(v).ok()))
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OwnerDiscount {
    pub requires_product: String,
    #[serde(default)]
    pub price_cents: u32,
    #[serde(default)]
    pub price_display: Option<String>,
}

impl OwnerDiscount {
    pub fn display(&self) -> String {
        self.price_display
            .clone()
            .unwrap_or_else(|| format!("${:.2}", f64::from(self.price_cents) / 100.0))
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EulaSection {
    pub heading: String,
    #[serde(default, deserialize_with = "one_or_many")]
    pub body: Vec<String>,
}

fn one_or_many<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Vec<String>, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum OneOrMany {
        One(String),
        Many(Vec<String>),
    }
    Ok(match OneOrMany::deserialize(d)? {
        OneOrMany::One(text) => vec![text],
        OneOrMany::Many(list) => list,
    })
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WebsiteCatalog {
    #[serde(default)]
    pub schema_version: u32,
    #[serde(default)]
    pub products: Vec<AircraftProduct>,
    /// The worker has suspended this account. `products` is empty when set.
    #[serde(default)]
    pub suspended: bool,
    /// The store is open to everyone (set on release day). Until then it
    /// shows to developers only.
    #[serde(default)]
    pub store_public: bool,
}
