//! This is gonna be the only messy part of the port, since auth0 doesnt ship any wasm bindings natively, we will create some js helpers in auth0.js then bind that in wasm here

use std::collections::BTreeSet;

use infinity_ui::prelude::*;
use leptos::task::spawn_local;
use serde::Deserialize;
use wasm_bindgen::prelude::*;

pub const AUTH0_DOMAIN: &str = env!("AUTH0_DOMAIN");
pub const AUTH0_CLIENT_ID: &str = env!("AUTH0_CLIENT_ID");
pub const AUTH0_AUDIENCE: &str = env!("AUTH0_AUDIENCE");

#[wasm_bindgen(module = "/auth0.js")]
extern "C" {
    #[wasm_bindgen(js_name = "init")]
    async fn js_init(domain: &str, client_id: &str, audience: &str) -> JsValue;

    #[wasm_bindgen(js_name = "login")]
    async fn js_login(return_to: Option<String>, mode: Option<String>);

    #[wasm_bindgen(js_name = "logout")]
    async fn js_logout();

    #[wasm_bindgen(js_name = "token")]
    async fn js_token(force: bool) -> JsValue;

    #[wasm_bindgen(js_name = "refresh")]
    async fn js_refresh() -> JsValue;

    #[wasm_bindgen(js_name = "deviceId")]
    fn js_device_id() -> String;
}

/// This browser's random id, sent with signed-in worker calls so a suspended
/// account can't simply continue under a new one. `None` when the browser
/// gives us no storage to keep it in.
pub fn device_id() -> Option<String> {
    Some(js_device_id()).filter(|id| !id.is_empty())
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
pub struct User {
    pub sub: Option<String>,
    pub name: Option<String>,
    /// Only present when the identity provider supplies it (social logins
    /// usually do; database users usually don't).
    pub given_name: Option<String>,
    pub family_name: Option<String>,
    pub nickname: Option<String>,
    pub email: Option<String>,
    pub picture: Option<String>,
}

impl User {
    pub fn display_name(&self) -> String {
        self.name
            .clone()
            .or_else(|| self.nickname.clone())
            .or_else(|| self.email.clone())
            .unwrap_or_else(|| "Account".to_string())
    }

    pub fn connection(&self) -> Option<&str> {
        self.sub.as_deref()?.split('|').next()
    }

    pub fn is_database_user(&self) -> bool {
        self.connection() == Some("auth0")
    }

    /// How this account signs in, for telling two accounts with the same
    /// email address apart. `None` for a provider we have no name for.
    pub fn provider_label(&self) -> Option<&'static str> {
        let sub = self.sub.as_deref()?;
        Some(match sub.split('|').next()? {
            "auth0" => "email and password",
            "google-oauth2" => "Google",
            "windowslive" => "Microsoft",
            "github" => "GitHub",
            "apple" => "Apple",
            "facebook" => "Facebook",
            "discord" => "Discord",
            "oauth2" if sub.starts_with("oauth2|discord|") => "Discord",
            _ => return None,
        })
    }
}

/// What the Auth0 page opens on, for `Auth::login_returning`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoginMode {
    SignIn,
    SignUp,
    /// Ask for credentials even though someone is signed in, so they can
    /// pick another account.
    Switch,
}

/// Permissions that describe the account rather than something it owns.
/// `banned` rides on the worker's ban role; without it here a suspended
/// account would list "banned" among its products. `vantrel` opens the
/// Vantrel test builds.
const ROLE_CLAIMS: [&str; 3] = ["developer", "banned", "vantrel"];

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Entitlements {
    pub products: Vec<String>,
    pub channels: Vec<String>,
    pub roles: Vec<String>,
}

impl Entitlements {
    fn from_permissions(permissions: Vec<String>) -> Self {
        let mut products = Vec::new();
        let mut channels = BTreeSet::from(["stable".to_string()]);
        let mut roles = Vec::new();
        for permission in permissions {
            if let Some(channel) = permission.strip_prefix("channel:") {
                if !channel.is_empty() {
                    channels.insert(channel.to_string());
                }
            } else if ROLE_CLAIMS.contains(&permission.as_str()) {
                roles.push(permission);
            } else {
                products.push(permission);
            }
        }
        Self {
            products,
            channels: channels.into_iter().collect(),
            roles,
        }
    }

    pub fn is_developer(&self) -> bool {
        self.roles.iter().any(|role| role == "developer")
    }

    /// May download Vantrel test builds. The worker checks the same
    /// permission on the download itself.
    pub fn has_vantrel(&self) -> bool {
        self.roles.iter().any(|role| role == "vantrel")
    }

    /// May read flight manuals before they are released, drafts included:
    /// developers and beta testers. A beta programme's Auth0 role (for example
    /// `dc10-beta-tester`) doesn't put its name in the token; it grants the
    /// `channel:beta` permission, the same one that opens beta builds in the
    /// Manager, so that is what marks a tester here.
    pub fn can_preview_manuals(&self) -> bool {
        self.is_developer() || self.channels.iter().any(|channel| channel == "beta")
    }

    /// The token says the account is suspended. The worker can also say so
    /// before the token catches up; see `Catalog::suspended`.
    pub fn is_banned(&self) -> bool {
        self.roles.iter().any(|role| role == "banned")
    }

    pub fn owns_any(&self, ids: &[String]) -> bool {
        ids.iter().any(|id| self.products.contains(id))
    }
}

/// JWT verification is all handled server side thus we just decode it here
fn permissions_from_token(token: &str) -> Vec<String> {
    #[derive(Deserialize)]
    struct Claims {
        #[serde(default)]
        permissions: Vec<String>,
    }

    let Some(payload) = token.split('.').nth(1) else {
        return Vec::new();
    };

    let normalised = payload.replace('-', "+").replace('_', "/");
    let padded = match normalised.len() % 4 {
        0 => normalised,
        n => format!("{normalised}{}", "=".repeat(4 - n)),
    };
    let Some(window) = web_sys::window() else {
        return Vec::new();
    };
    let Ok(binary) = window.atob(&padded) else {
        return Vec::new();
    };
    let bytes: Vec<u8> = binary.chars().map(|c| c as u32 as u8).collect();
    serde_json::from_slice::<Claims>(&bytes)
        .map(|claims| claims.permissions)
        .unwrap_or_default()
}

#[derive(Clone, Copy)]
pub struct Auth {
    pub user: RwSignal<Option<User>>,
    pub entitlements: RwSignal<Entitlements>,
    pub loading: RwSignal<bool>,
    pub is_authenticated: Signal<bool>,
    pub syncing: RwSignal<bool>,
}

impl Auth {
    pub fn login(&self) {
        // Sign-in normally lands on the home page. From the activation page
        // (`/claim?token=…`) it must come back: the address is the only copy
        // of the buyer's code, and the nav's Sign In button is on that page too.
        let return_to = web_sys::window().and_then(|w| {
            let location = w.location();
            let path = location.pathname().ok()?;
            (path == crate::nav::CLAIM)
                .then(|| format!("{path}{}", location.search().unwrap_or_default()))
        });
        spawn_local(async move {
            js_login(return_to, None).await;
        });
    }

    /// Sign in and come back to `return_to`, a path on this site (query
    /// included). Plain `login` lands on the home page.
    pub fn login_returning(&self, return_to: String, mode: LoginMode) {
        let mode = match mode {
            LoginMode::SignIn => None,
            LoginMode::SignUp => Some("signup".to_string()),
            LoginMode::Switch => Some("switch".to_string()),
        };
        spawn_local(async move {
            js_login(Some(return_to), mode).await;
        });
    }

    pub fn logout(&self) {
        let user = self.user;
        let entitlements = self.entitlements;
        spawn_local(async move {
            js_logout().await;
            user.set(None);
            entitlements.set(Entitlements::default());
        })
    }

    pub async fn token(&self) -> Option<String> {
        js_token(false).await.as_string()
    }

    pub async fn refresh_entitlements(&self, force: bool) {
        let Some(token) = js_token(force).await.as_string() else {
            self.entitlements.set(Entitlements::default());
            return;
        };
        self.entitlements
            .set(Entitlements::from_permissions(permissions_from_token(
                &token,
            )));
    }

    /// pull for new token after a purchase so the user can see their product right away.
    /// Done when the token holds every id in `targets`, or with no targets,
    /// when it holds any product it didn't before.
    pub fn sync_until_granted(&self, targets: Vec<String>) {
        const BACKOFF_MS: [u64; 10] = [
            2000, 2000, 4000, 4000, 8000, 8000, 15000, 15000, 30000, 30000,
        ];

        let auth = *self;
        spawn_local(async move {
            auth.syncing.set(true);
            let baseline: BTreeSet<String> = auth
                .entitlements
                .get_untracked()
                .products
                .into_iter()
                .collect();

            let granted = |entitlements: &Entitlements| {
                if targets.is_empty() {
                    entitlements.products.iter().any(|p| !baseline.contains(p))
                } else {
                    targets.iter().all(|t| entitlements.products.contains(t))
                }
            };

            auth.refresh_entitlements(false).await;
            if granted(&auth.entitlements.get_untracked()) {
                auth.syncing.set(false);
                return;
            }

            for delay in BACKOFF_MS {
                sleep(delay).await;
                auth.refresh_entitlements(true).await;
                if granted(&auth.entitlements.get_untracked()) {
                    break;
                }
            }
            auth.syncing.set(false);
        })
    }
}

pub(crate) async fn sleep(ms: u64) {
    let promise = js_sys::Promise::new(&mut |resolve, _| {
        let _ = web_sys::window()
            .unwrap()
            .set_timeout_with_callback_and_timeout_and_arguments_0(&resolve, ms as i32);
    });
    let _ = wasm_bindgen_futures::JsFuture::from(promise).await;
}

pub fn provide_auth() -> Auth {
    let user = RwSignal::new(None::<User>);
    let entitlements = RwSignal::new(Entitlements::default());
    let loading = RwSignal::new(true);
    let syncing = RwSignal::new(false);
    let is_authenticated = Signal::derive(move || user.with(Option::is_some));

    let auth = Auth {
        user,
        entitlements,
        loading,
        is_authenticated,
        syncing,
    };
    provide_context(auth);

    spawn_local(async move {
        let session = js_init(AUTH0_DOMAIN, AUTH0_CLIENT_ID, AUTH0_AUDIENCE).await;
        if let Some(json) = session.as_string() {
            user.set(serde_json::from_str::<User>(&json).ok());
            auth.refresh_entitlements(false).await;
        }
        loading.set(false);
    });

    let visibility = window_event_listener(leptos::ev::visibilitychange, move |_| {
        if !auth.is_authenticated.get_untracked() {
            return;
        }
        if !document().hidden() {
            spawn_local(async move {
                auth.refresh_entitlements(false).await;
            });
        }
    });
    on_cleanup(move || visibility.remove());
    auth
}

pub fn use_auth() -> Auth {
    expect_context::<Auth>()
}
