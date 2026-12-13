use indexmap::IndexMap;
use serde::{Deserialize, Serialize};

pub const WORKER_URL: &str = match option_env!("CDN_WORKER_URL") {
    Some(url) if !url.is_empty() => url,
    _ => "https://manager.infinity-simulations.com",
};
pub const SUPPORT_API_URL: &str = env!("SUPPORT_API_URL");

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct ManagerPlatform {
    pub url: String,
    pub version: String,
    #[serde(default)]
    pub pub_date: Option<String>,
    #[serde(default)]
    pub notes: Option<String>,
}
pub type Platforms = IndexMap<String, ManagerPlatform>;

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct ManagerLatest {
    pub channel: String,
    pub version: String,
    #[serde(default)]
    pub pub_date: Option<String>,
    #[serde(default)]
    pub platforms: Platforms,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MediaItem {
    #[serde(rename = "type", default)]
    pub kind: String,
    pub url: String,
    #[serde(default)]
    pub thumbnail: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct SpecItem {
    pub label: String,
    pub value: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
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
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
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
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StoreEdition {
    pub id: String,
    pub name: String,
    pub entitlement: String,
    pub price_cents: u32,
    #[serde(default)]
    pub owner_price: Option<StoreOwnerPrice>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StoreOwnerPrice {
    /// The entitlement that earns the owner price.
    pub requires: String,
    pub price_cents: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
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

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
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

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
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

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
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

#[derive(Clone, Debug, Default, Deserialize)]
struct ApiError {
    #[serde(default)]
    code: String,
    #[serde(default)]
    message: String,
}

async fn read_error(response: gloo_net::http::Response, fallback: &str) -> (String, String) {
    let status = response.status();
    let body = response.json::<ApiError>().await.unwrap_or_default();
    let message = if body.message.is_empty() {
        format!("{fallback} ({status})")
    } else {
        body.message
    };
    (body.code, message)
}

/// Sign a request. The device id goes only on signed requests: they already
/// need a CORS preflight, whereas adding a custom header to the anonymous
/// catalog fetch would cost every visitor an extra round trip.
fn authed(request: gloo_net::http::RequestBuilder, token: &str) -> gloo_net::http::RequestBuilder {
    let request = request.header("Authorization", &format!("Bearer {token}"));
    match crate::auth::device_id() {
        Some(id) => request.header("X-Device-Id", &id),
        None => request,
    }
}

fn bearer(
    request: gloo_net::http::RequestBuilder,
    token: Option<&str>,
) -> gloo_net::http::RequestBuilder {
    match token {
        Some(token) => authed(request, token),
        None => request,
    }
}

async fn get_json<T: for<'de> Deserialize<'de>>(
    base: &str,
    path: &str,
    token: Option<&str>,
) -> Result<T, String> {
    let url = format!("{base}{path}");
    let response = bearer(gloo_net::http::Request::get(&url), token)
        .send()
        .await
        .map_err(|e| e.to_string())?;
    if !response.ok() {
        return Err(read_error(response, "Request failed").await.1);
    }
    response.json::<T>().await.map_err(|e| e.to_string())
}

async fn post_json<B: Serialize, T: for<'de> Deserialize<'de>>(
    base: &str,
    path: &str,
    token: &str,
    body: &B,
    fallback: &str,
) -> Result<T, (String, String)> {
    let url = format!("{base}{path}");
    let response = authed(gloo_net::http::Request::post(&url), token)
        .json(body)
        .map_err(|e| ("internal".to_string(), e.to_string()))?
        .send()
        .await
        .map_err(|e| ("network".to_string(), e.to_string()))?;

    if !response.ok() {
        let (code, message) = read_error(response, fallback).await;
        let code = if code.is_empty() {
            "internal".to_string()
        } else {
            code
        };
        return Err((code, message));
    }
    response
        .json::<T>()
        .await
        .map_err(|e| ("internal".to_string(), e.to_string()))
}

async fn delete_json<T: for<'de> Deserialize<'de>>(
    base: &str,
    path: &str,
    token: &str,
    fallback: &str,
) -> Result<T, String> {
    let url = format!("{base}{path}");
    let response = authed(gloo_net::http::Request::delete(&url), token)
        .send()
        .await
        .map_err(|e| e.to_string())?;
    if !response.ok() {
        return Err(read_error(response, fallback).await.1);
    }
    response.json::<T>().await.map_err(|e| e.to_string())
}

pub async fn manager_latest() -> Result<ManagerLatest, String> {
    get_json(WORKER_URL, "/v1/manager/latest", None).await
}

/// The newest Vantrel test build. Needs the `vantrel` permission; the links
/// are presigned and expire (the worker's `PRESIGN_TTL_SECONDS`, 30 min).
pub async fn vantrel_latest(token: &str) -> Result<ManagerLatest, String> {
    get_json(WORKER_URL, "/v1/vantrel/latest", Some(token)).await
}

pub async fn website_catalog(token: Option<&str>) -> Result<WebsiteCatalog, String> {
    get_json(WORKER_URL, "/v1/website/catalog", token).await
}

#[derive(Clone, Debug, Deserialize)]
pub struct Checkout {
    pub url: String,
    #[serde(default)]
    #[allow(dead_code)]
    pub discounted: bool,
}

#[derive(Clone, Debug)]
pub struct CheckoutError {
    pub code: String,
    pub message: String,
}

pub async fn create_checkout(
    slug: &str,
    token: &str,
    email: Option<String>,
    name: Option<String>,
) -> Result<Checkout, CheckoutError> {
    #[derive(Serialize)]
    struct Prefill {
        #[serde(skip_serializing_if = "Option::is_none")]
        email: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        name: Option<String>,
    }

    post_json(
        WORKER_URL,
        &format!("/v1/website/checkout/{slug}"),
        token,
        &Prefill { email, name },
        "Couldn't prepare your checkout",
    )
    .await
    .map_err(|(code, message)| CheckoutError { code, message })
}

/// One line of a cart checkout quote: an edition, or a bundle of them.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QuoteLine {
    /// `edition` or `bundle`.
    #[serde(default)]
    pub kind: String,
    pub id: String,
    #[serde(default)]
    pub name: String,
    pub price_cents: u32,
    #[serde(default)]
    pub list_cents: u32,
    /// For a bundle, the edition ids it holds.
    #[serde(default)]
    pub includes: Vec<String>,
}

/// The worker's priced cart. `url` and `session_id` come only from a real
/// (not dry-run) checkout.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CartQuote {
    #[serde(default)]
    pub lines: Vec<QuoteLine>,
    #[serde(default)]
    pub subtotal_cents: u32,
    #[serde(default)]
    pub savings_cents: u32,
    #[serde(default)]
    pub total_cents: u32,
    #[serde(default)]
    pub entitlements: Vec<String>,
    #[serde(default)]
    pub url: Option<String>,
    #[serde(default)]
    pub session_id: Option<String>,
}

/// Price the cart (`dry_run`) or open a Stripe Checkout Session for it. The
/// worker is the price authority and reads ownership from the token.
pub async fn cart_checkout(
    token: &str,
    items: &[String],
    email: Option<String>,
    name: Option<String>,
    dry_run: bool,
) -> Result<CartQuote, CheckoutError> {
    #[derive(Serialize)]
    #[serde(rename_all = "camelCase")]
    struct Body<'a> {
        items: &'a [String],
        #[serde(skip_serializing_if = "Option::is_none")]
        email: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        name: Option<String>,
        #[serde(skip_serializing_if = "std::ops::Not::not")]
        dry_run: bool,
    }

    post_json(
        WORKER_URL,
        "/v1/website/checkout",
        token,
        &Body {
            items,
            email,
            name,
            dry_run,
        },
        "Couldn't prepare your checkout",
    )
    .await
    .map_err(|(code, message)| CheckoutError { code, message })
}

/// A Stripe checkout as the worker last saw it.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct CheckoutSession {
    /// `open`, `complete`, `granted` or `expired`.
    pub status: String,
    #[serde(default)]
    pub entitlements: Vec<String>,
}

pub async fn checkout_session(token: &str, id: &str) -> Result<CheckoutSession, String> {
    let id: String = js_sys::encode_uri_component(id).into();
    get_json(
        WORKER_URL,
        &format!("/v1/website/checkout/session/{id}"),
        Some(token),
    )
    .await
}

/// The beta programme this site currently runs. The worker is programme-aware
/// (`/v1/beta/:program/…`) so a second aircraft only needs a new id here.
pub const BETA_PROGRAM: &str = "dc10";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BetaStatus {
    /// No application on file for this account.
    #[default]
    None,
    Requested,
    /// Passed review: the documents are unlocked, but this is not yet a
    /// tester. Final approval comes after the paperwork is checked.
    Accepted,
    /// Paperwork checked and the beta role granted. They're in.
    Approved,
    Rejected,
    Withdrawn,
    /// Was approved, then the beta role was taken away in Discord. The
    /// signatures are kept; staff can approve again.
    Revoked,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
pub struct QuizScore {
    #[serde(default)]
    pub correct: u32,
    #[serde(default)]
    pub total: u32,
    #[serde(default)]
    pub percent: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct QuizChoice {
    pub id: String,
    pub text: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct QuizQuestion {
    pub id: String,
    #[serde(default)]
    pub topic: String,
    pub prompt: String,
    #[serde(default)]
    pub choices: Vec<QuizChoice>,
}

/// A written question. Never graded — it exists so a reviewer can hear an
/// applicant think, which a multiple-choice paper cannot test.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OpenQuestion {
    pub id: String,
    pub prompt: String,
    #[serde(default)]
    pub hint: Option<String>,
    #[serde(default)]
    pub min_length: usize,
    #[serde(default)]
    pub required: bool,
}

/// The paper as served: the answer key stays on the worker, so nothing here
/// tells the client which choice is right.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QuizPaper {
    #[serde(default)]
    pub version: String,
    #[serde(default)]
    pub questions: Vec<QuizQuestion>,
    #[serde(default)]
    pub open_questions: Vec<OpenQuestion>,
}

/// Signing state for one document, as reported alongside the beta status.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BetaDocumentState {
    pub id: String,
    pub title: String,
    pub version: String,
    #[serde(default)]
    pub summary: String,
    #[serde(default)]
    pub signed: bool,
    #[serde(default)]
    pub signed_at: Option<String>,
    /// Set when an older version was signed and the document has since changed.
    #[serde(default)]
    pub superseded_version: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BetaState {
    #[serde(default)]
    pub aircraft: String,
    #[serde(default)]
    pub status: BetaStatus,
    #[serde(default)]
    pub application_id: Option<String>,
    #[serde(default)]
    pub submitted_at: Option<String>,
    #[serde(default)]
    pub decision_note: Option<String>,
    #[serde(default)]
    pub score: Option<QuizScore>,
    /// Populated only once accepted; empty at every other status.
    #[serde(default)]
    pub documents: Vec<BetaDocumentState>,
    #[serde(default)]
    pub documents_complete: bool,
    /// Absent from workers that predate Discord linking.
    #[serde(default)]
    pub discord: Option<DiscordLink>,
}

/// The Discord account linked to this website account.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiscordLink {
    /// False when the worker has no Discord app configured: the beta form
    /// then falls back to a typed username.
    #[serde(default)]
    pub available: bool,
    #[serde(default)]
    pub linked: bool,
    #[serde(default)]
    pub id: Option<String>,
    #[serde(default)]
    pub username: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BetaContact {
    /// "First Last". Still sent alongside the split name: it is what the review
    /// queue lists applicants by and what the signing page offers as the signer.
    pub display_name: String,
    /// Empty on applications made before the name was split.
    #[serde(default)]
    pub first_name: String,
    #[serde(default)]
    pub last_name: String,
    pub email: String,
    /// Username. When Discord is linked the worker overwrites this with the
    /// linked account's, whatever the form sent.
    pub discord: String,
    /// Linked Discord user id; set by the worker, never by the form.
    #[serde(default, skip_serializing)]
    pub discord_id: Option<String>,
    pub timezone: String,
    /// ISO `YYYY-MM-DD`, as the date input produces it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub date_of_birth: Option<String>,
    /// Home address. The agreement binds the person, so it needs somewhere
    /// they can be served — the same reason the signing page asks for one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub address: Option<PostalAddress>,
    /// FAA certificate number, if they hold one. Shown as "FAA Certificate
    /// Number"; `faaId` on the wire, as the worker stores it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub faa_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct QuizAnswer {
    pub question_id: String,
    pub choice_id: String,
    /// How long the question was on screen, summed over every visit.
    /// Reviewers see it; the applicant never does.
    pub time_ms: u64,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OpenAnswer {
    pub question_id: String,
    pub answer: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BetaApplication {
    pub contact: BetaContact,
    pub why_you: String,
    pub answers: Vec<QuizAnswer>,
    pub open_answers: Vec<OpenAnswer>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BetaReceipt {
    pub application_id: String,
    #[serde(default)]
    pub score: QuizScore,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct DocumentSection {
    /// Empty for a preamble that sits above the first heading.
    #[serde(default)]
    pub heading: String,
    #[serde(default)]
    pub body: Vec<String>,
    /// Numbered clauses, rendered after `body`. A document made only of
    /// paragraphs leaves this empty.
    #[serde(default)]
    pub clauses: Vec<DocumentClause>,
}

/// One numbered clause of an agreement. The number travels as text rather than
/// being derived from position, so it always matches the cross-references the
/// agreement makes to itself ("Section II of this Article").
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct DocumentClause {
    pub number: String,
    /// Run-in heading with its punctuation, e.g. "Beta Materials.".
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub text: String,
    /// Lettered sub-clauses.
    #[serde(default)]
    pub items: Vec<DocumentItem>,
    /// Paragraphs after the lettered list that still belong to this clause.
    #[serde(default)]
    pub after: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct DocumentItem {
    pub label: String,
    /// Set on items whose text is a block under a heading, like a notice
    /// address under "If to Company:".
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub text: String,
}

/// A document with its full text. Only served to accepted testers, and never
/// cached client-side: a revision must reach everyone the moment it deploys.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BetaDocument {
    pub id: String,
    pub title: String,
    pub version: String,
    #[serde(default)]
    pub effective_date: String,
    #[serde(default)]
    pub summary: String,
    #[serde(default)]
    pub sections: Vec<DocumentSection>,
    #[serde(default)]
    pub signed: bool,
    #[serde(default)]
    pub signed_at: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BetaDocuments {
    /// The name on the application — shown as the expected signer.
    #[serde(default)]
    pub signer_name: String,
    /// Details from a previous signature, so the second document doesn't ask
    /// for the same address twice.
    #[serde(default)]
    pub signer: Option<SignerIdentity>,
    #[serde(default)]
    pub documents: Vec<BetaDocument>,
    #[serde(default)]
    pub documents_complete: bool,
}

/// Where a signer can actually be reached. A binding agreement needs a party
/// that can be identified and served, which a display name and a Discord
/// handle are not.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PostalAddress {
    pub line1: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub line2: Option<String>,
    pub city: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub region: Option<String>,
    pub postal_code: String,
    pub country: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SignerIdentity {
    pub legal_name: String,
    pub email: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub phone: Option<String>,
    pub address: PostalAddress,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum SignatureMethod {
    Drawn,
    Typed,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SignatureSubmission {
    /// Echoed back so the worker can reject a signature against stale wording.
    pub document_version: String,
    pub typed_name: String,
    /// Snapshotted onto the receipt, so a later edit can't rewrite what a
    /// past signature claimed.
    pub signer: SignerIdentity,
    pub method: SignatureMethod,
    /// `data:image/png;base64,…` from the signature pad. Absent when typed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub signature_image: Option<String>,
    pub agreed: bool,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SignReceipt {
    pub receipt_id: String,
    pub signed_at: String,
    #[serde(default)]
    pub documents_complete: bool,
}

pub async fn beta_status(token: &str) -> Result<BetaState, String> {
    get_json(
        WORKER_URL,
        &format!("/v1/beta/{BETA_PROGRAM}/status"),
        Some(token),
    )
    .await
}

pub async fn beta_quiz(token: &str) -> Result<QuizPaper, String> {
    get_json(
        WORKER_URL,
        &format!("/v1/beta/{BETA_PROGRAM}/quiz"),
        Some(token),
    )
    .await
}

pub async fn submit_beta_application(
    token: &str,
    application: &BetaApplication,
) -> Result<BetaReceipt, String> {
    post_json(
        WORKER_URL,
        &format!("/v1/beta/{BETA_PROGRAM}/apply"),
        token,
        application,
        "Couldn't submit your application",
    )
    .await
    .map_err(|(_, message)| message)
}

pub async fn beta_documents(token: &str) -> Result<BetaDocuments, String> {
    get_json(
        WORKER_URL,
        &format!("/v1/beta/{BETA_PROGRAM}/documents"),
        Some(token),
    )
    .await
}

pub async fn sign_beta_document(
    token: &str,
    document_id: &str,
    submission: &SignatureSubmission,
) -> Result<SignReceipt, String> {
    post_json(
        WORKER_URL,
        &format!("/v1/beta/{BETA_PROGRAM}/documents/{document_id}/sign"),
        token,
        submission,
        "Couldn't record your signature",
    )
    .await
    .map_err(|(_, message)| message)
}

// --- Beta review (developer-gated) -----------------------------------------

/// One graded answer with the correct choice attached, so a reviewer can see
/// *what* someone got wrong rather than only a percentage.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AdminAnswer {
    pub question_id: String,
    #[serde(default)]
    pub topic: Option<String>,
    #[serde(default)]
    pub prompt: Option<String>,
    /// Absent when the applicant left the question blank.
    #[serde(default)]
    pub chosen: Option<String>,
    #[serde(default)]
    pub correct_choice: Option<String>,
    #[serde(default)]
    pub explanation: Option<String>,
    #[serde(default)]
    pub correct: bool,
    /// Time the question was on screen. Absent on applications made before
    /// the systems check was timed.
    #[serde(default)]
    pub time_ms: Option<u64>,
}

/// Signature evidence. The listing carries the metadata; `image_url` and the
/// audit fields only come back from the per-application detail endpoint, which
/// presigns the ink for a short window.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AdminSignature {
    pub document_id: String,
    pub document_version: String,
    pub signed_at: String,
    pub method: String,
    pub receipt_id: String,
    #[serde(default)]
    pub typed_name: Option<String>,
    #[serde(default)]
    pub signer: Option<SignerIdentity>,
    #[serde(default)]
    pub document_hash: Option<String>,
    #[serde(default)]
    pub image_url: Option<String>,
    #[serde(default)]
    pub ip: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AdminOpenAnswer {
    pub question_id: String,
    /// Absent if the question was removed from the programme since.
    #[serde(default)]
    pub prompt: Option<String>,
    #[serde(default)]
    pub answer: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AdminApplication {
    pub application_id: String,
    /// Auth0 subject — the id every admin action addresses the applicant by.
    pub sub: String,
    #[serde(default)]
    pub status: BetaStatus,
    #[serde(default)]
    pub submitted_at: String,
    #[serde(default)]
    pub decided_at: Option<String>,
    #[serde(default)]
    pub decision_note: Option<String>,
    pub contact: BetaContact,
    #[serde(default)]
    pub why_you: String,
    #[serde(default)]
    pub score: QuizScore,
    #[serde(default)]
    pub answers: Vec<AdminAnswer>,
    #[serde(default)]
    pub open_answers: Vec<AdminOpenAnswer>,
    #[serde(default)]
    pub signatures: Vec<AdminSignature>,
    #[serde(default)]
    pub documents_complete: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AdminApplications {
    #[serde(default)]
    pub applications: Vec<AdminApplication>,
    /// Set when R2 had more objects than one page; feed it back to continue.
    #[serde(default)]
    pub cursor: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AdminClientMeta {
    #[serde(default)]
    pub ip: Option<String>,
    #[serde(default)]
    pub user_agent: Option<String>,
    #[serde(default)]
    pub country: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AdminApplicationDetail {
    #[serde(default)]
    pub signatures: Vec<AdminSignature>,
    #[serde(default)]
    pub client_meta: AdminClientMeta,
}

#[derive(Clone, Debug, Serialize)]
pub struct BetaDecision {
    pub sub: String,
    pub status: BetaStatus,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

/// The worker writes the record before touching Auth0, so a decision can land
/// with the role grant still outstanding. `role_synced` is what says which.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DecisionOutcome {
    /// Role the worker tried to assign or remove. `None` when the
    /// programme isn't in `BETA_PROGRAM_MAP` at all.
    #[serde(default)]
    pub role: Option<String>,
    #[serde(default)]
    pub role_synced: bool,
    #[serde(default)]
    pub role_error: Option<String>,
    /// Discord role id mirrored onto the tester. `None` when the programme
    /// isn't mirrored to Discord.
    #[serde(default)]
    pub discord_role: Option<String>,
    #[serde(default)]
    pub discord_synced: bool,
    /// Why Discord wasn't updated — not linked, not in the server, or a failure.
    #[serde(default)]
    pub discord_error: Option<String>,
    /// Why an email to the applicant that was due (moving into accepted or
    /// approved) did not go. `None` when it went or none was due.
    #[serde(default)]
    pub email_error: Option<String>,
}

pub async fn beta_applications(token: &str) -> Result<AdminApplications, String> {
    get_json(
        WORKER_URL,
        &format!("/v1/admin/beta/{BETA_PROGRAM}/applications"),
        Some(token),
    )
    .await
}

pub async fn beta_application(token: &str, sub: &str) -> Result<AdminApplicationDetail, String> {
    // Subjects contain `|`, which has to survive as a query value.
    let encoded = String::from(js_sys::encode_uri_component(sub));
    get_json(
        WORKER_URL,
        &format!("/v1/admin/beta/{BETA_PROGRAM}/application?sub={encoded}"),
        Some(token),
    )
    .await
}

/// Erase an application outright so the account can apply again from scratch.
/// Destructive: the signed documents go with it. Rejecting is what keeps the
/// evidence — this is for putting a test account back to square one.
pub async fn remove_beta_application(token: &str, sub: &str) -> Result<(), String> {
    #[derive(Deserialize)]
    struct Ignored {}

    let encoded = String::from(js_sys::encode_uri_component(sub));
    delete_json::<Ignored>(
        WORKER_URL,
        &format!("/v1/admin/beta/{BETA_PROGRAM}/application?sub={encoded}"),
        token,
        "Couldn't remove that application",
    )
    .await
    .map(|_| ())
}

/// Fetch the executed agreements as a PDF. Returns the bytes and the filename
/// the worker chose, so the download lands with a sensible name.
pub async fn beta_export_pdf(
    token: &str,
    sub: &str,
    document_id: Option<&str>,
) -> Result<(Vec<u8>, String), String> {
    let encoded = String::from(js_sys::encode_uri_component(sub));
    let doc = document_id.unwrap_or("all");
    let url = format!("{WORKER_URL}/v1/admin/beta/{BETA_PROGRAM}/export?sub={encoded}&doc={doc}",);
    let response = authed(gloo_net::http::Request::get(&url), token)
        .send()
        .await
        .map_err(|e| e.to_string())?;
    if !response.ok() {
        return Err(read_error(response, "Couldn't build that PDF").await.1);
    }

    // The worker names the file; fall back to something sane if the header
    // didn't survive (a proxy stripping it, say).
    let filename = response
        .headers()
        .get("content-disposition")
        .and_then(|value| {
            value
                .split("filename=\"")
                .nth(1)?
                .split('"')
                .next()
                .map(str::to_string)
        })
        .filter(|name| !name.is_empty())
        .unwrap_or_else(|| format!("{BETA_PROGRAM}-{doc}.pdf"));

    let bytes = response.binary().await.map_err(|e| e.to_string())?;
    Ok((bytes, filename))
}

pub async fn decide_beta_application(
    token: &str,
    decision: &BetaDecision,
) -> Result<DecisionOutcome, String> {
    post_json(
        WORKER_URL,
        &format!("/v1/admin/beta/{BETA_PROGRAM}/decision"),
        token,
        decision,
        "Couldn't record that decision",
    )
    .await
    .map_err(|(_, message)| message)
}

/// One account the forced resync couldn't put right.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ResyncIssue {
    pub name: String,
    pub status: BetaStatus,
    pub error: String,
}

/// What `POST /v1/admin/beta/:program/resync` did.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ResyncOutcome {
    /// Applications whose role was re-applied from their status.
    pub checked: u32,
    /// Auth0 role changes that failed.
    #[serde(default)]
    pub role_failures: Vec<ResyncIssue>,
    /// Approved testers whose Discord role couldn't be set.
    #[serde(default)]
    pub discord_issues: Vec<ResyncIssue>,
    /// Set when the Auth0/Discord reconcile pass itself failed.
    #[serde(default)]
    pub reconcile_error: Option<String>,
}

/// Re-apply every application's role from its status, then reconcile Discord.
pub async fn resync_beta_roles(token: &str) -> Result<ResyncOutcome, String> {
    post_json(
        WORKER_URL,
        &format!("/v1/admin/beta/{BETA_PROGRAM}/resync"),
        token,
        &serde_json::json!({}),
        "Couldn't resync roles",
    )
    .await
    .map_err(|(_, message)| message)
}

// --- Account bans (developer-gated) ------------------------------------------

/// One suspended account, as the worker stores it.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Ban {
    pub sub: String,
    #[serde(default)]
    pub reason: String,
    #[serde(default)]
    pub banned_at: String,
    /// `manual` for one staff made, `linked` for one the worker derived from it.
    #[serde(default)]
    pub source: String,
    /// The original ban a derived one was matched to.
    #[serde(default)]
    pub linked_to: Option<String>,
    /// What matched on a derived ban: `ip`, `device`, `discord` or `email`.
    #[serde(default)]
    pub signal: Option<String>,
    #[serde(default)]
    pub email: Option<String>,
    /// KV keys of what was banned along with the account, e.g. `ban:ip:1.2.3.4`.
    #[serde(default)]
    pub signals: Vec<String>,
    /// Whether the Auth0 ban role went on. The ban holds either way.
    #[serde(default)]
    pub role_synced: bool,
    #[serde(default)]
    pub role_error: Option<String>,
}

pub async fn bans(token: &str) -> Result<Vec<Ban>, String> {
    #[derive(Deserialize)]
    struct Listing {
        #[serde(default)]
        bans: Vec<Ban>,
    }

    get_json::<Listing>(WORKER_URL, "/v1/admin/bans", Some(token))
        .await
        .map(|listing| listing.bans)
}

/// Ban by email or Auth0 user id. An email can belong to several accounts (a
/// password login beside a social one); every one of them is banned and
/// returned.
pub async fn ban_user(
    token: &str,
    user: &str,
    reason: &str,
    ban_ips: bool,
) -> Result<Vec<Ban>, String> {
    #[derive(Serialize)]
    #[serde(rename_all = "camelCase")]
    struct Body<'a> {
        user: &'a str,
        reason: &'a str,
        ban_ips: bool,
    }
    #[derive(Deserialize)]
    struct Banned {
        #[serde(default)]
        banned: Vec<Ban>,
    }

    post_json::<_, Banned>(
        WORKER_URL,
        "/v1/admin/bans",
        token,
        &Body {
            user,
            reason,
            ban_ips,
        },
        "Couldn't ban that account",
    )
    .await
    .map(|banned| banned.banned)
    .map_err(|(_, message)| message)
}

/// Lift a ban, and with it every ban the worker derived from it. Returns the
/// accounts that were unbanned.
pub async fn unban_user(token: &str, sub: &str) -> Result<Vec<String>, String> {
    #[derive(Deserialize)]
    struct Unbanned {
        #[serde(default)]
        unbanned: Vec<String>,
    }

    let encoded = String::from(js_sys::encode_uri_component(sub));
    delete_json::<Unbanned>(
        WORKER_URL,
        &format!("/v1/admin/bans?sub={encoded}"),
        token,
        "Couldn't lift that ban",
    )
    .await
    .map(|unbanned| unbanned.unbanned)
}

// --- Refund evidence (developer-gated) -----------------------------------------

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct OrderRefund {
    /// `refund`, `partial` or `dispute`.
    pub kind: String,
    pub at: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BuyerOrder {
    pub provider: String,
    pub order_id: String,
    #[serde(default)]
    pub order_number: Option<String>,
    #[serde(default)]
    pub names: Vec<String>,
    pub at: String,
    #[serde(default)]
    pub refund: Option<OrderRefund>,
    #[serde(default)]
    pub delivered_at: Option<String>,
    /// What the policy says of a change-of-mind refund: `refunded`, `final`,
    /// `final_recent`, `open`, `closed` or `unknown` (the worker's `purchases.ts`).
    pub standing: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct BuyerDelivery {
    pub product: String,
    /// `download` or `unlock`.
    pub kind: String,
    pub first: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct BuyerAccount {
    pub sub: String,
    #[serde(default)]
    pub email: Option<String>,
    pub banned: bool,
    pub refunds: u32,
    pub disputes: u32,
    #[serde(default)]
    pub orders: Vec<BuyerOrder>,
    #[serde(default)]
    pub deliveries: Vec<BuyerDelivery>,
}

/// Every account behind an email address or Auth0 user id, with its orders.
pub async fn buyer(token: &str, user: &str) -> Result<Vec<BuyerAccount>, String> {
    #[derive(Deserialize)]
    struct Found {
        accounts: Vec<BuyerAccount>,
    }

    let encoded = String::from(js_sys::encode_uri_component(user));
    get_json::<Found>(
        WORKER_URL,
        &format!("/v1/admin/purchases?user={encoded}"),
        Some(token),
    )
    .await
    .map(|found| found.accounts)
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RefundedOrder {
    pub kind: String,
    pub at: String,
    #[serde(default)]
    pub delivered_at: Option<String>,
    #[serde(default)]
    pub names: String,
}

/// A buyer who has had money back. Partial refunds are listed, not counted.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RefundedBuyer {
    #[serde(default)]
    pub email: Option<String>,
    #[serde(default)]
    pub subs: Vec<String>,
    pub refunds: u32,
    pub disputes: u32,
    pub after_delivery: u32,
    pub orders: Vec<RefundedOrder>,
    pub banned: bool,
}

/// Everyone refunded, most refunds first.
pub async fn refunded_buyers(token: &str) -> Result<Vec<RefundedBuyer>, String> {
    #[derive(Deserialize)]
    struct Listing {
        buyers: Vec<RefundedBuyer>,
    }

    get_json::<Listing>(WORKER_URL, "/v1/admin/refunds", Some(token))
        .await
        .map(|listing| listing.buyers)
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RefundImport {
    pub last_page: u32,
    pub added: u32,
}

/// Bring in one page of Lemon Squeezy's own refund history. Safe to repeat.
pub async fn import_refunds(token: &str, page: u32) -> Result<RefundImport, String> {
    #[derive(Serialize)]
    struct Body {
        page: u32,
    }

    post_json(
        WORKER_URL,
        "/v1/admin/refunds/import",
        token,
        &Body { page },
        "Couldn't import from Lemon Squeezy",
    )
    .await
    .map_err(|(_, message)| message)
}

// --- Discord account linking -------------------------------------------------

pub async fn discord_link(token: &str) -> Result<DiscordLink, String> {
    get_json(WORKER_URL, "/v1/discord/link", Some(token)).await
}

/// Start linking. Returns the Discord authorize URL to navigate to; Discord
/// sends the browser back to `return_to` with `?discord=linked|cancelled|taken|error`.
pub async fn start_discord_link(token: &str, return_to: &str) -> Result<String, String> {
    #[derive(Serialize)]
    #[serde(rename_all = "camelCase")]
    struct Body<'a> {
        return_to: &'a str,
    }
    #[derive(Deserialize)]
    struct Started {
        url: String,
    }

    post_json::<_, Started>(
        WORKER_URL,
        "/v1/discord/link",
        token,
        &Body { return_to },
        "Couldn't start linking Discord",
    )
    .await
    .map(|started| started.url)
    .map_err(|(_, message)| message)
}

pub async fn unlink_discord(token: &str) -> Result<(), String> {
    #[derive(Deserialize)]
    struct Ignored {}

    delete_json::<Ignored>(
        WORKER_URL,
        "/v1/discord/link",
        token,
        "Couldn't unlink Discord",
    )
    .await
    .map(|_| ())
}

pub async fn change_password(token: &str, current: &str, next: &str) -> Result<(), String> {
    #[derive(Serialize)]
    #[serde(rename_all = "camelCase")]
    struct Body<'a> {
        current_password: &'a str,
        new_password: &'a str,
    }
    #[derive(Deserialize)]
    struct Ignored {}

    post_json::<_, Ignored>(
        WORKER_URL,
        "/v1/account/password",
        token,
        &Body {
            current_password: current,
            new_password: next,
        },
        "Couldn't change your password. Try again.",
    )
    .await
    .map(|_| ())
    .map_err(|(_, message)| message)
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SupportTicket {
    pub name: String,
    pub email: String,
    pub discord_name: String,
    pub subject: String,
    pub message: String,
    pub user_email: String,
}

pub async fn submit_support_ticket(token: &str, ticket: &SupportTicket) -> Result<(), String> {
    #[derive(Deserialize)]
    struct Ignored {}

    post_json::<_, Ignored>(
        SUPPORT_API_URL,
        "/support",
        token,
        ticket,
        "Couldn't send your message",
    )
    .await
    .map(|_| ())
    .map_err(|(_, message)| message)
}

pub const MIN_PASSWORD_LENGTH: usize = 8;

pub fn provider_label(sub: Option<&str>) -> Option<&'static str> {
    match sub?.split('|').next()? {
        "google-oauth2" => Some("Google"),
        "windowslive" => Some("Microsoft"),
        "discord" => Some("Discord"),
        "github" => Some("GitHub"),
        "facebook" => Some("Facebook"),
        "apple" => Some("Apple"),
        "twitter" => Some("X"),
        _ => None,
    }
}
