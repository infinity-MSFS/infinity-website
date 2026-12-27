//! The storefront: families, editions, bundles, a cart and a Stripe
//! checkout through the worker (`POST /v1/website/checkout`).
//!
//! Until launch it renders only for developers; see [`use_public`].
//! Everyone else sees the site as before, Lemon Squeezy buy button included.
//! A developer can switch to customer view to see the site as everyone else
//! does ([`crate::state::CustomerView`]).
//!
//! What is sold, its copy and the cart's pricing are in
//! `crates/store-catalog`, which the Infinity Manager's store uses too.
//!
//! The cart lives in localStorage as a list of edition ids, nothing more.

mod cart;
mod checkout;
mod family;
mod home;
mod test_mode;
mod widgets;

use std::collections::BTreeSet;

use infinity_ui::prelude::*;

use crate::auth::{Auth, use_auth};
use crate::state::{use_catalog, use_customer_view, use_storefront_staff};
pub use infinity_store_catalog::{catalog, pricing};

use catalog::StoreCatalog;
use pricing::Quote;

pub use cart::{AddToCart, CartButton, CartDrawer};
pub use checkout::CheckoutModal;
pub use family::FamilyPage;
pub use home::StoreHome;
pub use test_mode::TestModeBar;

/// **The launch switch**: the website catalog's `storePublic`, set by the
/// worker's release action (`POST /v1/admin/launch/dc10`, the manager's
/// Developer → Launch button), so opening the store needs no rebuild.
/// `false`: the store (family pages, cart, checkout) shows only to accounts
/// with the `developer` permission. `true`: to everyone. The developer-only
/// extras (test mode) stay developer-only either way.
pub fn use_public() -> Signal<bool> {
    let catalog = use_catalog();
    Signal::derive(move || catalog.2.get())
}

/// Whether the store shows at all. Everything in this module, and every page
/// that switches to it, goes through here. A developer in customer view
/// (see [`crate::state::CustomerView`]) sees it only once it's public.
pub fn use_enabled() -> Signal<bool> {
    let staff = use_storefront_staff();
    let public = use_public();
    Signal::derive(move || public.get() || staff.get())
}

const CART_KEY: &str = "infinity.store-concept.cart";

#[derive(Clone, Copy)]
pub struct Store {
    /// Edition ids. A set: digital goods, quantity is always one.
    pub cart: RwSignal<BTreeSet<String>>,
    pub drawer: RwSignal<bool>,
    pub checkout: RwSignal<bool>,
    /// Developer test mode: the store pretends the account owns
    /// [`Self::test_owned`] instead of what it really owns. See
    /// [`Store::owned`].
    pub test_mode: RwSignal<bool>,
    /// Entitlement ids the store treats as owned while in test mode.
    pub test_owned: RwSignal<BTreeSet<String>>,
    /// What is for sale: the catalog's `store` blocks over the built-in data.
    pub catalog: Memo<StoreCatalog>,
    // Kept here: event handlers can't look contexts up.
    auth: Auth,
    customer_view: RwSignal<bool>,
}

impl Store {
    pub fn contains(&self, id: &str) -> bool {
        self.cart.with(|c| c.contains(id))
    }

    /// Adds what can be bought: free, owned and unknown editions are skipped.
    pub fn add<S: AsRef<str>>(&self, ids: &[S]) {
        let owned = self.owned().get_untracked();
        let addable: Vec<String> = self.catalog.with_untracked(|catalog| {
            ids.iter()
                .map(AsRef::as_ref)
                .filter(|id| pricing::can_add(catalog, id, &owned))
                .map(str::to_owned)
                .collect()
        });
        self.cart.update(|c| c.extend(addable));
    }

    pub fn remove<S: AsRef<str>>(&self, ids: &[S]) {
        self.cart.update(|c| {
            for id in ids {
                c.remove(id.as_ref());
            }
        });
    }

    /// Drops cart items the account really owns (test mode aside), for when
    /// the worker says the cart holds something already owned.
    pub fn prune_owned(&self) {
        let owned = self.real_owned();
        let stale: Vec<String> = self.catalog.with_untracked(|catalog| {
            self.cart.with_untracked(|c| {
                c.iter()
                    .filter(|id| {
                        catalog
                            .edition(id)
                            .is_some_and(|e| pricing::owns(&owned, e))
                    })
                    .cloned()
                    .collect()
            })
        });
        if !stale.is_empty() {
            self.remove(&stale);
        }
    }

    /// The cart's edition ids as they go to the worker. Never touched by
    /// test mode.
    pub fn items(&self) -> Vec<String> {
        self.cart.with_untracked(|c| c.iter().cloned().collect())
    }

    /// What the store treats as owned: the signed-in account's products
    /// (from the token's permissions), or in developer test mode the
    /// simulated set.
    ///
    /// The only place the store reads ownership. Test mode stops here: it
    /// is an in-memory signal of this module, never written to `Auth`,
    /// never stored, never sent anywhere, so downloads, the account page
    /// and the server still see only what the account really owns.
    pub fn owned(&self) -> Signal<Vec<String>> {
        let auth = self.auth;
        let test_mode = self.test_mode;
        let test_owned = self.test_owned;
        let customer = self.customer_view;
        Signal::derive(move || {
            let developer = auth.entitlements.with(|e| e.is_developer()) && !customer.get();
            if developer && test_mode.get() {
                return test_owned.with(|t| t.iter().cloned().collect());
            }
            auth.entitlements.with(|e| e.products.clone())
        })
    }

    /// The real account's products, ignoring test mode.
    pub(crate) fn real_owned(&self) -> Vec<String> {
        self.auth
            .entitlements
            .with_untracked(|e| e.products.clone())
    }

    pub fn quote(&self) -> Memo<Quote> {
        let cart = self.cart;
        let owned = self.owned();
        let catalog = self.catalog;
        Memo::new(move |_| {
            let items: Vec<String> = cart.with(|c| c.iter().cloned().collect());
            catalog.with(|catalog| owned.with(|owned| pricing::price_cart(&items, catalog, owned)))
        })
    }
}

/// Whether developer test mode can be used: developers only, whatever
/// [`use_public`] says, and not in customer view.
pub fn use_developer() -> Signal<bool> {
    use_storefront_staff()
}

pub fn provide_store() {
    let products = use_catalog().0.value;
    let staff = use_storefront_staff();
    let catalog = Memo::new(move |_| {
        let mut products = products.with(|p| p.clone().unwrap_or_default());
        // The worker sends developers a coming-soon product's store block.
        // Customer view leaves it out, as customers don't get it.
        if !staff.get() {
            for p in products.iter_mut().filter(|p| p.coming_soon) {
                p.store = None;
            }
        }
        StoreCatalog::build(&products)
    });
    let store = Store {
        catalog,
        cart: RwSignal::new(load_cart()),
        drawer: RwSignal::new(false),
        checkout: RwSignal::new(false),
        test_mode: RwSignal::new(false),
        test_owned: RwSignal::new(BTreeSet::new()),
        auth: use_auth(),
        customer_view: use_customer_view().0,
    };
    provide_context(store);

    // Test mode ends with developer access (sign-out, account switch).
    let developer = use_developer();
    Effect::new(move |_| {
        if !developer.get() {
            store.test_mode.set(false);
            store.test_owned.set(BTreeSet::new());
        }
    });

    Effect::new(move |first: Option<()>| {
        let ids: Vec<String> = store.cart.with(|c| c.iter().cloned().collect());
        // Nothing to write until the cart changes.
        if first.is_some() {
            save_cart(&ids);
        }
    });

    // Another tab changed the cart, for example the purchase-success page
    // clearing what was just bought.
    let listener = window_event_listener(leptos::ev::storage, move |ev| {
        if ev.key().as_deref() == Some(CART_KEY) {
            let fresh = load_cart();
            if store.cart.with_untracked(|c| *c != fresh) {
                store.cart.set(fresh);
            }
        }
    });
    on_cleanup(move || listener.remove());
}

pub fn use_store() -> Store {
    expect_context::<Store>()
}

fn load_cart() -> BTreeSet<String> {
    let Some(storage) = window().local_storage().ok().flatten() else {
        return BTreeSet::new();
    };
    let Some(raw) = storage.get_item(CART_KEY).ok().flatten() else {
        return BTreeSet::new();
    };
    // Unknown ids are kept: the catalog may not have loaded yet, and pricing
    // skips what it doesn't know.
    serde_json::from_str::<Vec<String>>(&raw)
        .unwrap_or_default()
        .into_iter()
        .collect()
}

fn save_cart(ids: &[String]) {
    // Storage can be unavailable (private windows, blocked cookies); the cart
    // then lasts as long as the tab.
    let Some(storage) = window().local_storage().ok().flatten() else {
        return;
    };
    let _ = if ids.is_empty() {
        storage.remove_item(CART_KEY)
    } else {
        storage.set_item(
            CART_KEY,
            &serde_json::to_string(ids).unwrap_or_else(|_| "[]".into()),
        )
    };
}
