//! `/claim?token=…`: where the activation link lands that we mail to someone
//! who bought on another storefront (Contrail).
//!
//! That storefront knows the buyer by an email address, not by an Infinity
//! account, so the order waits at the worker until the buyer says which
//! account it belongs on. This page shows the order, has them sign in or sign
//! up, and then shows the account and asks before anything is granted: an
//! activation is for one account and can't be moved, and plenty of people have
//! more than one (a password login and a Google login under the same address
//! are two accounts).
//!
//! The worker (`claim.ts` in infinity-cdn-worker) decides everything. Nothing
//! here is more than what it answered.

use infinity_ui::prelude::*;
use leptos::task::spawn_local;
use leptos_router::hooks::use_query_map;

use super::legal::LINK;
use crate::api::{self, Claim, ClaimError};
use crate::auth::{LoginMode, use_auth};
use crate::components::{DownloadButton, EYEBROW, SectionLabel};
use crate::nav;
use crate::state::use_manager;

#[derive(Clone, Debug, PartialEq)]
enum Lookup {
    Loading,
    Found(Claim),
    Failed(ClaimError),
}

/// "A", "A and B", "A, B and C".
fn list_of(names: &[String]) -> String {
    match names {
        [] => "your purchase".to_string(),
        [one] => one.clone(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

const LEAD: &str = "max-w-xl border-l border-accent-400/40 pl-5 text-base leading-relaxed font-light text-white/65 md:text-lg";
const WARNING: &str =
    "max-w-xl border-l border-amber-300/50 pl-5 text-sm leading-relaxed font-light text-amber-200/85";
const FAILURE: &str =
    "max-w-xl border-l border-red-400/60 pl-5 text-sm leading-relaxed font-light text-red-200";

#[component]
pub fn ClaimPage() -> impl IntoView {
    let auth = use_auth();
    let query = use_query_map();
    let code = Signal::derive(move || {
        query
            .read()
            .get("token")
            .map(|c| c.trim().to_string())
            .filter(|c| !c.is_empty())
    });
    let lookup = RwSignal::new(Lookup::Loading);
    let confirming = RwSignal::new(false);
    let failure = RwSignal::new(None::<ClaimError>);
    // Counts lookups, so an answer for an account since switched away from
    // is dropped.
    let turn = StoredValue::new(0u32);

    let load = move || {
        let Some(code) = code.get_untracked() else {
            return;
        };
        let mine = turn.get_value() + 1;
        turn.set_value(mine);
        spawn_local(async move {
            let token = if auth.is_authenticated.get_untracked() {
                auth.token().await
            } else {
                None
            };
            let answer = api::claim_lookup(&code, token.as_deref()).await;
            if turn.try_get_value() != Some(mine) {
                return;
            }
            if let Ok(claim) = &answer
                && claim.mine == Some(true)
            {
                // Activated on an earlier visit: make sure the token has caught up.
                auth.sync_until_granted(claim.entitlements.clone());
            }
            let _ = lookup.try_set(match answer {
                Ok(claim) => Lookup::Found(claim),
                Err(e) => Lookup::Failed(e),
            });
        });
    };

    // Once the session is known, and again when the account changes: what the
    // account owns is part of the answer.
    Effect::new(move |_| {
        if auth.loading.get() {
            return;
        }
        auth.user.with(|u| u.as_ref().and_then(|u| u.sub.clone()));
        code.track();
        load();
    });

    // Only ever called from the Confirm button.
    let confirm = move || {
        let Some(code) = code.get_untracked() else {
            return;
        };
        if confirming.get_untracked() {
            return;
        }
        confirming.set(true);
        failure.set(None);
        spawn_local(async move {
            let result = match auth.token().await {
                Some(token) => api::claim(&token, &code).await,
                None => Err(ClaimError {
                    code: "auth_required".to_string(),
                    message: "Your session has expired. Sign in again to continue.".to_string(),
                }),
            };
            match result {
                Ok(claim) => {
                    auth.sync_until_granted(claim.entitlements.clone());
                    let _ = lookup.try_set(Lookup::Found(claim));
                }
                Err(e) => {
                    let _ = failure.try_set(Some(e));
                    // The order may have changed under us (claimed elsewhere,
                    // refunded): show where it stands now.
                    load();
                }
            }
            let _ = confirming.try_set(false);
        });
    };

    // Sign-in comes back to this link, code and all.
    let sign_in = move |mode: LoginMode| {
        let Some(code) = code.get_untracked() else {
            return;
        };
        let code: String = js_sys::encode_uri_component(&code).into();
        auth.login_returning(format!("{}?token={code}", nav::CLAIM), mode);
    };

    let activated = Signal::derive(move || {
        lookup.with(|l| matches!(l, Lookup::Found(c) if c.status == "claimed" && c.mine == Some(true)))
    });

    view! {
        <AnimatedPage class="min-h-screen text-white">
            <div class="mx-auto max-w-6xl px-6 py-10 md:px-10 md:py-14">
                <header class="mb-12 max-w-3xl">
                    <p class=cn!("mb-10", EYEBROW)>"Infinity / Activate"</p>
                    <h1 class="text-4xl leading-[1.05] font-extralight tracking-tight md:text-6xl">
                        {move || {
                            if activated.get() {
                                view! {
                                    "It's on your "
                                    <span class="font-semibold text-accent-300">"account."</span>
                                }
                                    .into_any()
                            } else {
                                view! {
                                    "Activate your "
                                    <span class="font-semibold text-accent-300">"purchase."</span>
                                }
                                    .into_any()
                            }
                        }}
                    </h1>
                </header>

                {move || {
                    if code.with(Option::is_none) {
                        return view! {
                            <Notice title="This link is incomplete.">
                                "Open the link in your activation email again, or copy its whole address into the browser."
                            </Notice>
                        }
                            .into_any();
                    }
                    match lookup.get() {
                        Lookup::Loading => {
                            view! {
                                <p class=cn!("flex items-center gap-3", EYEBROW)>
                                    <Spinner size=Size::Xs />
                                    "Checking your link…"
                                </p>
                            }
                                .into_any()
                        }
                        Lookup::Failed(e) if e.code == "claim_unknown" => {
                            view! { <Notice title="This link isn't valid.">{e.message}</Notice> }
                                .into_any()
                        }
                        Lookup::Failed(e) if e.code == "auth_forbidden" => {
                            view! { <Notice title="This account can't be used.">{e.message}</Notice> }
                                .into_any()
                        }
                        Lookup::Failed(e) => {
                            view! {
                                <Notice title="We couldn't check this link.">
                                    {e.message}
                                </Notice>
                                <div class="mt-8">
                                    <Button
                                        icon=icons::REFRESH_CW
                                        on_click=Callback::new(move |()| {
                                            lookup.set(Lookup::Loading);
                                            load();
                                        })
                                    >
                                        "Try again"
                                    </Button>
                                </div>
                            }
                                .into_any()
                        }
                        Lookup::Found(claim) => {
                            let signed_in = auth.is_authenticated.get();
                            match (claim.status.as_str(), claim.mine) {
                                ("claimed", Some(true)) => view! { <Activated claim=claim /> }.into_any(),
                                ("claimed", _) if signed_in => {
                                    view! {
                                        <Notice title="Already activated on another account.">
                                            "This order is on a different Infinity account from the one you are signed in to. If that account is yours too, switch to it to install your aircraft."
                                        </Notice>
                                        <div class="mt-8">
                                            <Button
                                                icon=icons::USERS
                                                on_click=Callback::new(move |()| sign_in(LoginMode::Switch))
                                            >
                                                "Use a different account"
                                            </Button>
                                        </div>
                                    }
                                        .into_any()
                                }
                                ("claimed", _) => {
                                    view! {
                                        <Notice title="Already activated.">
                                            "This order is on an Infinity account already. Sign in to that account to install your aircraft."
                                        </Notice>
                                        <div class="mt-8">
                                            <Button
                                                variant=Variant::Solid
                                                icon=icons::LOG_IN
                                                on_click=Callback::new(move |()| sign_in(LoginMode::SignIn))
                                            >
                                                "Sign in"
                                            </Button>
                                        </div>
                                    }
                                        .into_any()
                                }
                                ("pending", _) if signed_in => {
                                    view! {
                                        <ConfirmAccount
                                            claim=claim
                                            confirming=confirming
                                            failure=failure
                                            on_confirm=Callback::new(move |()| confirm())
                                            on_switch=Callback::new(move |()| sign_in(LoginMode::Switch))
                                        />
                                    }
                                        .into_any()
                                }
                                ("pending", _) => {
                                    view! {
                                        <SignedOut
                                            claim=claim
                                            on_sign_in=Callback::new(move |()| sign_in(LoginMode::SignIn))
                                            on_sign_up=Callback::new(move |()| sign_in(LoginMode::SignUp))
                                        />
                                    }
                                        .into_any()
                                }
                                _ => {
                                    view! {
                                        <Notice title="This order was refunded or cancelled.">
                                            "It can't be activated any more. If you think this is a mistake, get in touch from your "
                                            <a href=nav::USER class=LINK>
                                                "dashboard"
                                            </a>
                                            " or on our "
                                            <a
                                                href=nav::DISCORD_URL
                                                target="_blank"
                                                rel="noopener noreferrer"
                                                class=LINK
                                            >
                                                "Discord"
                                            </a>
                                            "."
                                        </Notice>
                                    }
                                        .into_any()
                                }
                            }
                        }
                    }
                }}
            </div>
        </AnimatedPage>
    }
}

/// A state with nothing to do but read it.
#[component]
fn Notice(title: &'static str, children: Children) -> impl IntoView {
    view! {
        <div class="max-w-3xl">
            <h2 class="mb-4 text-2xl font-extralight tracking-tight md:text-3xl">{title}</h2>
            <p class=LEAD>{children()}</p>
        </div>
    }
}

/// What the order holds, and where it was bought.
#[component]
fn OrderSummary(claim: Claim) -> impl IntoView {
    let reference = match &claim.order_number {
        Some(number) => format!("{} order {number}", claim.store),
        None => format!("{} order", claim.store),
    };
    view! {
        <div class="max-w-xl">
            <p class=cn!("mb-3", EYEBROW)>{reference}</p>
            <ul class="divide-y divide-white/10 border-y border-white/10">
                {claim
                    .items
                    .into_iter()
                    .map(|item| {
                        view! {
                            <li class="flex items-center justify-between gap-4 py-3 text-white/85">
                                <span>{item.name}</span>
                                {(item.owned == Some(true))
                                    .then(|| {
                                        view! {
                                            <span class="font-mono text-[11px] tracking-[0.2em] text-amber-200/80 uppercase">
                                                "Already owned"
                                            </span>
                                        }
                                    })}
                            </li>
                        }
                    })
                    .collect_view()}
            </ul>
        </div>
    }
}

#[component]
fn SignedOut(claim: Claim, on_sign_in: Callback<()>, on_sign_up: Callback<()>) -> impl IntoView {
    let store = claim.store.clone();
    view! {
        <section class="mb-16">
            <SectionLabel num="01" label="Your order" />
            <OrderSummary claim=claim />
        </section>
        <section class="mb-16">
            <SectionLabel num="02" label="Choose the account" />
            <p class=cn!("mb-8", LEAD)>
                "Our aircraft are installed and kept up to date by the Infinity Manager, which signs in with an Infinity account. Sign in to the account you want this purchase on, or create one. It doesn't have to use the email address you gave "
                {store}
                "."
            </p>
            <div class="flex flex-wrap items-center gap-3">
                <Button variant=Variant::Solid icon=icons::LOG_IN on_click=on_sign_in>
                    "Sign in"
                </Button>
                <Button on_click=on_sign_up>"Create an account"</Button>
            </div>
            <p class="mt-6 max-w-xl text-xs leading-relaxed font-light text-white/45">
                "Nothing is activated yet. You'll be shown the account and asked to confirm first."
            </p>
        </section>
    }
}

/// The step the whole page exists for: which account, said plainly, before
/// the claim is spent on it.
#[component]
fn ConfirmAccount(
    claim: Claim,
    confirming: RwSignal<bool>,
    failure: RwSignal<Option<ClaimError>>,
    on_confirm: Callback<()>,
    on_switch: Callback<()>,
) -> impl IntoView {
    let auth = use_auth();
    let names: Vec<String> = claim.items.iter().map(|i| i.name.clone()).collect();
    let owned: Vec<String> = claim
        .items
        .iter()
        .filter(|i| i.owned == Some(true))
        .map(|i| i.name.clone())
        .collect();
    // The worker refuses this too (`already_owned`): the claim would be spent
    // on an account that gains nothing.
    let owns_all = !names.is_empty() && owned.len() == names.len();
    let what = list_of(&names);
    let owned_note = (!owns_all && !owned.is_empty()).then(|| {
        format!(
            "This account already owns {}; it will gain the rest.",
            list_of(&owned)
        )
    });

    view! {
        <section class="mb-16">
            <SectionLabel num="01" label="Your order" />
            <OrderSummary claim=claim />
        </section>
        <section class="mb-16">
            <SectionLabel num="02" label="Confirm the account" />
            <div class="max-w-xl border border-white/10 bg-white/[0.03] p-6">
                <p class=cn!("mb-4", EYEBROW)>"You are signed in as"</p>
                {move || {
                    auth.user
                        .get()
                        .map(|user| {
                            let name = user.display_name();
                            let email = user.email.clone().filter(|e| *e != name);
                            let provider = user.provider_label();
                            view! {
                                <div class="flex items-center gap-4">
                                    {user
                                        .picture
                                        .clone()
                                        .map(|src| {
                                            view! {
                                                <img
                                                    src=src
                                                    alt=""
                                                    referrerpolicy="no-referrer"
                                                    class="h-12 w-12 shrink-0 rounded-full border border-white/10"
                                                />
                                            }
                                        })}
                                    <div class="min-w-0">
                                        <p class="truncate text-lg font-medium text-white">{name}</p>
                                        {email
                                            .map(|email| {
                                                view! {
                                                    <p class="truncate text-sm font-light text-white/65">
                                                        {email}
                                                    </p>
                                                }
                                            })}
                                        {provider
                                            .map(|provider| {
                                                view! {
                                                    <p class="mt-1 font-mono text-[11px] tracking-[0.15em] text-white/45 uppercase">
                                                        {format!("Signed in with {provider}")}
                                                    </p>
                                                }
                                            })}
                                    </div>
                                </div>
                            }
                        })
                }}
            </div>

            {if owns_all {
                view! {
                    <p class=cn!("mt-8", WARNING)>
                        "This account already owns everything in this order, so activating it here would gain you nothing. Switch to the account you want it on. If you bought it twice by mistake, contact us from your "
                        <a href=nav::USER class=LINK>
                            "dashboard"
                        </a>
                        "."
                    </p>
                }
                    .into_any()
            } else {
                view! {
                    <p class=cn!("mt-8", LEAD)>
                        "Add "
                        <strong class="font-medium text-white">{what}</strong>
                        " to this account? An activation can't be moved to another account afterwards, so check this is the one you will sign in to the Infinity Manager with."
                    </p>
                    {owned_note.map(|note| view! { <p class=cn!("mt-4", WARNING)>{note}</p> })}
                }
                    .into_any()
            }}

            {move || {
                failure
                    .get()
                    .map(|e| view! { <p class=cn!("mt-6", FAILURE) role="alert">{e.message}</p> })
            }}

            <div class="mt-8 flex flex-wrap items-center gap-3">
                {(!owns_all)
                    .then(|| {
                        view! {
                            <Button
                                variant=Variant::Solid
                                icon=icons::CIRCLE_CHECK
                                loading=confirming
                                on_click=on_confirm
                            >
                                "Yes, add it to this account"
                            </Button>
                        }
                    })}
                <Button
                    variant=if owns_all { Variant::Solid } else { Variant::Soft }
                    icon=icons::USERS
                    disabled=confirming
                    on_click=on_switch
                >
                    "Use a different account"
                </Button>
            </div>
        </section>
    }
}

/// Claimed, by this account: what to do next.
#[component]
fn Activated(claim: Claim) -> impl IntoView {
    let go = nav::use_go();
    let auth = use_auth();
    let manager = use_manager();
    let platforms = manager.platforms();
    let loading = manager.0.loading();
    let version = manager.version();

    let wanted = claim.entitlements.clone();
    let synced = Signal::derive(move || {
        auth.entitlements
            .with(|e| wanted.iter().all(|id| e.products.contains(id)))
    });
    let names: Vec<String> = claim.items.iter().map(|i| i.name.clone()).collect();
    let account = Signal::derive(move || {
        auth.user
            .with(|u| u.as_ref().map(|u| u.email.clone().unwrap_or_else(|| u.display_name())))
    });

    view! {
        <section class="mb-16">
            <p class=cn!("mb-8", LEAD)>
                {format!("{} ", list_of(&names))}
                {if names.len() > 1 { "are" } else { "is" }}
                " now part of your Infinity account"
                {move || account.get().map(|a| format!(" ({a})"))}
                ". Thank you for your purchase."
            </p>
            <ul class="max-w-xl divide-y divide-white/10 border-y border-white/10">
                {names
                    .iter()
                    .cloned()
                    .map(|name| {
                        view! {
                            <li class="flex items-center gap-3 py-3 text-white/80">
                                {move || {
                                    if synced.get() {
                                        view! {
                                            <Icon icon=icons::CIRCLE_CHECK class="h-4 w-4 text-emerald-300" />
                                        }
                                            .into_any()
                                    } else {
                                        view! { <Spinner size=Size::Xs /> }.into_any()
                                    }
                                }}
                                {name}
                            </li>
                        }
                    })
                    .collect_view()}
            </ul>
            <Show when=move || !synced.get() && !auth.syncing.get()>
                <p class=cn!("mt-6", WARNING)>
                    "Your account has not caught up yet. It can take a few minutes; if your aircraft still isn't on your dashboard after that, sign out and back in, or contact support."
                </p>
            </Show>
        </section>

        <section class="mb-16">
            <SectionLabel num="01" label="Install your aircraft" />
            <ol class="max-w-3xl border-b border-white/10">
                {[
                    "Download the Infinity Manager, our installer and launcher for all Infinity aircraft.",
                    "Sign in to it with this same account.",
                    "Open the Library tab and install your new aircraft.",
                    "Restart Microsoft Flight Simulator. Your aircraft will appear in the selection menu.",
                ]
                    .into_iter()
                    .enumerate()
                    .map(|(index, step)| {
                        view! {
                            <li class="grid grid-cols-[3rem_1fr] items-baseline border-t border-white/10 py-4 font-light text-white/70">
                                <span class="font-mono text-[11px] text-accent-400/80">
                                    {format!("{:02}", index + 1)}
                                </span>
                                <span>{step}</span>
                            </li>
                        }
                    })
                    .collect_view()}
            </ol>
        </section>

        <section class="mb-16">
            <SectionLabel num="02" label="Download" />
            <div class="flex flex-col gap-8 md:flex-row md:items-end md:justify-between">
                <div class="max-w-xl">
                    <h2 class="text-3xl font-extralight tracking-tight md:text-4xl">
                        "Infinity "
                        <span class="font-semibold">"Manager"</span>
                    </h2>
                    <p class="mt-3 text-sm font-light text-white/55">
                        "Updates automatically once installed."
                    </p>
                    {move || {
                        version
                            .get()
                            .map(|v| {
                                view! {
                                    <p class="mt-4 font-mono text-[11px] text-accent-300">{format!("v{v}")}</p>
                                }
                            })
                    }}
                </div>
                <DownloadButton platforms=platforms loading=loading class="shrink-0" />
            </div>
        </section>

        <div class="flex flex-wrap items-center gap-3">
            <Button
                trailing_icon=icons::ARROW_RIGHT
                on_click=Callback::new(move |()| go.run(nav::USER.to_string()))
            >
                "Go to your dashboard"
            </Button>
        </div>
    }
}
