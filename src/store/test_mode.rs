//! Developer test mode: try the store as an account that owns something else.
//! It only changes what the store *displays* as owned (see [`Store::owned`]);
//! the account's real entitlements, downloads, the account page and the
//! server are untouched. Nothing here is stored or sent, and while it is on
//! the real checkout is disabled.

use std::collections::BTreeSet;

use infinity_ui::prelude::*;

use super::{Store, use_developer, use_store};
use crate::state::use_customer_view;

#[component]
pub fn TestModeBar() -> impl IntoView {
    let developer = use_developer();
    let store = use_store();
    move || developer.get().then(|| view! { <Bar store=store /> })
}

#[component]
fn Bar(store: Store) -> impl IntoView {
    let on = store.test_mode;
    let customer_view = use_customer_view().0;

    // Starts from what the account really owns, so turning it on changes
    // nothing until an edition is flipped.
    let set_mode = Callback::new(move |enable: bool| {
        if enable {
            let real = store.real_owned();
            let owned: BTreeSet<String> = store.catalog.with_untracked(|c| {
                c.editions
                    .iter()
                    .filter(|e| !e.is_free() && real.contains(&e.entitlement))
                    .map(|e| e.entitlement.clone())
                    .collect()
            });
            store.test_owned.set(owned);
        } else {
            store.test_owned.set(BTreeSet::new());
        }
        on.set(enable);
    });

    view! {
        <div class=move || {
            cn!(
                "mb-10 flex flex-col gap-3 rounded-sm border px-4 py-3",
                if on.get() { "border-amber-400/40 bg-amber-500/[0.06]" } else { "border-white/10" },
            )
        }>
            <div class="flex flex-wrap items-center justify-between gap-3">
                <div class="flex items-center gap-2">
                    <Badge tone=Tone::Dev icon=icons::FLASK_CONICAL squared=true>
                        "Dev"
                    </Badge>
                    <span class="text-sm font-light text-white/60">
                        {move || {
                            if on.get() {
                                "Test mode: the store shows simulated ownership. Nothing is granted, and checkout is off."
                            } else {
                                "Test mode simulates owned products in the store only."
                            }
                        }}
                    </span>
                </div>
                <div class="flex flex-wrap items-center gap-5">
                    // Turning it on hides this bar; the account menu turns it off.
                    <Switch
                        checked=customer_view
                        on_change=Callback::new(move |on: bool| customer_view.set(on))
                        label="Customer view"
                    />
                    <Switch checked=on on_change=set_mode label="Test mode" />
                </div>
            </div>
            <Show when=move || on.get()>
                <div class="flex flex-wrap items-center gap-2">
                    <span class="mr-1 font-mono text-[11px] tracking-[0.2em] text-white/40 uppercase">
                        "Owned"
                    </span>
                    {move || {
                        store
                            .catalog
                            .with(|c| {
                                c.editions
                                    .iter()
                                    .filter(|e| !e.is_free())
                                    .map(|e| (e.entitlement.clone(), e.name.clone()))
                                    .collect::<Vec<_>>()
                            })
                            .into_iter()
                            .map(|(id, name)| {
                            let key = id.clone();
                            let owned = Signal::derive(move || store.test_owned.with(|t| t.contains(&key)));
                            view! {
                                <button
                                    type="button"
                                    aria-pressed=move || owned.get().to_string()
                                    class=move || {
                                        cn!(
                                            "flex items-center gap-1.5 rounded-sm border px-2.5 py-1 text-xs transition-colors",
                                            if owned.get() {
                                                "border-accent-400/50 bg-accent-500/15 text-accent-100"
                                            } else {
                                                "border-white/10 text-white/50 hover:border-white/25 hover:text-white/80"
                                            },
                                        )
                                    }
                                    on:click=move |_| {
                                        store
                                            .test_owned
                                            .update(|t| {
                                                if !t.remove(&id) {
                                                    t.insert(id.clone());
                                                }
                                            });
                                    }
                                >
                                    {move || {
                                        let icon = if owned.get() { icons::CHECK } else { icons::PLUS };
                                        view! { <Icon icon=icon class="h-3 w-3" /> }
                                    }}
                                    {name}
                                </button>
                            }
                        })
                        .collect_view()
                    }}
                    <button
                        type="button"
                        class="ml-auto text-xs text-white/45 underline-offset-4 hover:text-white hover:underline"
                        on:click=move |_| store.test_owned.set(BTreeSet::new())
                    >
                        "Own nothing"
                    </button>
                </div>
            </Show>
        </div>
    }
}
