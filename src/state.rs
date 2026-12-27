use infinity_ui::prelude::*;
use leptos::task::spawn_local;

use crate::api::{self, AircraftProduct, ManagerLatest, Platforms};
use crate::auth::use_auth;

pub struct Remote<T: Send + Sync + 'static> {
    pub value: RwSignal<Option<T>>,
    pub error: RwSignal<Option<String>>,
}

impl<T: Send + Sync + 'static> Clone for Remote<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T: Send + Sync + 'static> Copy for Remote<T> {}

impl<T: Send + Sync + 'static> Remote<T> {
    fn new() -> Self {
        Self {
            value: RwSignal::new(None),
            error: RwSignal::new(None),
        }
    }

    pub fn loading(&self) -> Signal<bool> {
        let value = self.value;
        let error = self.error;
        Signal::derive(move || value.with(Option::is_none) && error.with(Option::is_none))
    }
}

/// The storefront feed, plus (`.1`) whether the worker answered it with
/// "this account is suspended" and (`.2`) whether the store is public.
#[derive(Clone, Copy)]
pub struct Catalog(
    pub Remote<Vec<AircraftProduct>>,
    pub RwSignal<bool>,
    /// The worker's `storePublic`: the store is open to everyone.
    pub RwSignal<bool>,
);

impl Catalog {
    /// Whether the signed-in account is suspended. The worker's word arrives
    /// with the catalog and is current; the token's `banned` permission covers
    /// the moment before the catalog has loaded.
    pub fn suspended(&self) -> Signal<bool> {
        let flagged = self.1;
        let auth = use_auth();
        Signal::derive(move || flagged.get() || auth.entitlements.get().is_banned())
    }

    pub fn listing(&self) -> Signal<Vec<AircraftProduct>> {
        let value = self.0.value;
        let staff = use_storefront_staff();
        Signal::derive(move || {
            let staff = staff.get();
            value.with(|products| {
                products
                    .as_deref()
                    .unwrap_or_default()
                    .iter()
                    .filter(|p| staff || (p.storefront && !p.dev_only))
                    .cloned()
                    .collect()
            })
        })
    }

    /// Whether the public can see a product: on the storefront, and not
    /// developer-only. False while the catalog loads.
    pub fn on_sale(&self, slug: &str) -> bool {
        self.0.value.with(|products| {
            products
                .as_deref()
                .unwrap_or_default()
                .iter()
                .any(|p| p.slug == slug && p.storefront && !p.dev_only)
        })
    }

    pub fn by_slug(&self, slug: &str) -> Option<AircraftProduct> {
        self.0.value.with(|products| {
            products
                .as_deref()
                .unwrap_or_default()
                .iter()
                .find(|p| p.slug == slug)
                .cloned()
        })
    }
}

#[derive(Clone, Copy)]
pub struct Manager(pub Remote<ManagerLatest>);

impl Manager {
    pub fn platforms(&self) -> Signal<Platforms> {
        let value = self.0.value;
        Signal::derive(move || {
            value.with(|m| m.as_ref().map(|m| m.platforms.clone()).unwrap_or_default())
        })
    }

    pub fn version(&self) -> Signal<Option<String>> {
        let value = self.0.value;
        Signal::derive(move || value.with(|m| m.as_ref().map(|m| m.version.clone())))
    }
}

const CUSTOMER_VIEW_KEY: &str = "infinity.dev.customer-view";

/// A developer's "view as customer" switch: the storefront (the aircraft
/// listing, product and family pages, the store and its test mode) shows
/// what a customer sees, released products only and no developer extras.
/// Only the storefront: admin pages, docs and the account page are
/// unchanged, and so are the catalog the worker sends and what checkout
/// allows. Remembered in localStorage.
#[derive(Clone, Copy)]
pub struct CustomerView(pub RwSignal<bool>);

pub fn use_customer_view() -> CustomerView {
    expect_context::<CustomerView>()
}

/// Whether the storefront shows developer-only things: a developer who
/// isn't in [`CustomerView`]. Every storefront developer check goes
/// through here.
pub fn use_storefront_staff() -> Signal<bool> {
    let auth = use_auth();
    let customer = use_customer_view().0;
    Signal::derive(move || auth.entitlements.with(|e| e.is_developer()) && !customer.get())
}

fn provide_customer_view() {
    let storage = || window().local_storage().ok().flatten();
    let stored = storage()
        .and_then(|s| s.get_item(CUSTOMER_VIEW_KEY).ok().flatten())
        .is_some_and(|v| v == "1");
    let on = RwSignal::new(stored);
    provide_context(CustomerView(on));
    Effect::new(move |first: Option<()>| {
        let on = on.get();
        // Nothing to write until it changes.
        if first.is_none() {
            return;
        }
        if let Some(s) = storage() {
            let _ = if on {
                s.set_item(CUSTOMER_VIEW_KEY, "1")
            } else {
                s.remove_item(CUSTOMER_VIEW_KEY)
            };
        }
    });
}

pub fn provide_remote_state() {
    provide_customer_view();
    let catalog = Catalog(Remote::new(), RwSignal::new(false), RwSignal::new(false));
    let manager = Manager(Remote::new());
    provide_context(catalog);
    provide_context(manager);

    let auth = use_auth();

    Effect::new(move |_| {
        if auth.loading.get() {
            return;
        }
        let authenticated = auth.is_authenticated.get();
        spawn_local(async move {
            let token = if authenticated {
                auth.token().await
            } else {
                None
            };
            match api::website_catalog(token.as_deref()).await {
                Ok(feed) => {
                    catalog.0.error.set(None);
                    catalog.1.set(feed.suspended);
                    catalog.2.set(feed.store_public);
                    catalog.0.value.set(Some(feed.products));
                }
                Err(err) => {
                    if catalog.0.value.with_untracked(Option::is_none) {
                        catalog.0.error.set(Some(err));
                    }
                }
            }
        });
    });

    spawn_local(async move {
        match api::manager_latest().await {
            Ok(release) => manager.0.value.set(Some(release)),
            Err(err) => manager.0.error.set(Some(err)),
        }
    });
}

pub fn use_catalog() -> Catalog {
    expect_context::<Catalog>()
}

pub fn use_manager() -> Manager {
    expect_context::<Manager>()
}
