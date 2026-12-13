//! Account bans. Developer-gated.
//!
//! A view over the worker's `/v1/admin/bans` endpoints, which hold all the
//! logic: banning an account here also bans the addresses, devices, Discord
//! account and mailbox it is known by, and the worker then bans new accounts
//! that turn up on any of them. Those derived bans are listed under the one
//! they came from. As on the beta queue, the gate on this page is UX; the real
//! one is `requireDeveloper`, checked worker-side on every call.

use infinity_ui::prelude::*;
use leptos::task::spawn_local;

use super::refund_evidence::{BuyerLookup, RefundHistory};
use crate::api::{self, Ban};
use crate::auth::use_auth;
use crate::components::{EYEBROW, SectionLabel};

pub(super) const TAG: &str = "font-mono text-[11px] tracking-[0.2em] uppercase";

/// "2026-11-28 19:04 UTC" from an ISO timestamp.
pub(super) fn stamp(iso: &str) -> String {
    let chars: Vec<char> = iso.chars().collect();
    if chars.len() < 16 {
        return iso.to_string();
    }
    let date: String = chars[..10].iter().collect();
    let time: String = chars[11..16].iter().collect();
    format!("{date} {time} UTC")
}

/// A stored signal key as staff should read it: `ban:ip:1.2.3.4` → "IP 1.2.3.4".
fn signal_label(key: &str) -> String {
    let rest = key.strip_prefix("ban:").unwrap_or(key);
    let (kind, value) = rest.split_once(':').unwrap_or(("", rest));
    let kind = match kind {
        "ip" => "IP",
        "dev" => "Device",
        "discord" => "Discord",
        "email" => "Email",
        other => other,
    };
    format!("{kind} {value}")
}

fn matched_on(signal: Option<&str>) -> &'static str {
    match signal {
        Some("ip") => "same IP address",
        Some("device") => "same device",
        Some("discord") => "same Discord account",
        Some("email") => "same email address",
        _ => "linked",
    }
}

#[component]
pub fn BansAdmin() -> impl IntoView {
    let auth = use_auth();

    view! {
        <Show
            when=move || !auth.loading.get()
            fallback=|| {
                view! {
                    <div class=cn!("flex min-h-screen items-center justify-center", EYEBROW)>
                        "Loading…"
                    </div>
                }
            }
        >
            <Show
                when=move || auth.entitlements.get().is_developer()
                fallback=|| view! { <crate::pages::NotFound /> }
            >
                <Bans />
            </Show>
        </Show>
    }
}

#[component]
fn Bans() -> impl IntoView {
    let auth = use_auth();

    let bans = RwSignal::new(None::<Vec<Ban>>);
    let error = RwSignal::new(None::<String>);
    let notice = RwSignal::new(None::<String>);

    let user = RwSignal::new(String::new());
    let reason = RwSignal::new(String::new());
    let ban_ips = RwSignal::new(true);
    let saving = RwSignal::new(false);

    let refresh = move || {
        spawn_local(async move {
            let Some(token) = auth.token().await else {
                return;
            };
            match api::bans(&token).await {
                Ok(list) => {
                    error.set(None);
                    bans.set(Some(list));
                }
                Err(err) => error.set(Some(err)),
            }
        });
    };

    Effect::new(move |_| {
        if auth.is_authenticated.get() {
            refresh();
        }
    });

    let incomplete = Signal::derive(move || {
        user.get().trim().is_empty() || reason.get().trim().is_empty()
    });

    let submit = move |()| {
        saving.set(true);
        error.set(None);
        notice.set(None);
        spawn_local(async move {
            let Some(token) = auth.token().await else {
                saving.set(false);
                error.set(Some("Your session expired. Sign in again.".into()));
                return;
            };
            let target = user.get_untracked().trim().to_string();
            let why = reason.get_untracked().trim().to_string();
            match api::ban_user(&token, &target, &why, ban_ips.get_untracked()).await {
                Ok(banned) => {
                    // The role is only a mirror of the ban, but staff should
                    // know when Auth0 doesn't show it.
                    let unsynced = banned.iter().find(|ban| !ban.role_synced);
                    let mut message = match banned.len() {
                        1 => format!("Banned {}.", banned[0].sub),
                        n => format!("Banned {n} accounts registered to {target}."),
                    };
                    if let Some(ban) = unsynced {
                        let why = ban.role_error.clone().unwrap_or_default();
                        message.push_str(&format!(
                            " The ban is in force, but the Auth0 role didn't go on: {why}"
                        ));
                    }
                    notice.set(Some(message));
                    user.set(String::new());
                    reason.set(String::new());
                    refresh();
                }
                Err(err) => error.set(Some(err)),
            }
            saving.set(false);
        });
    };

    let form = NodeRef::<leptos::html::Section>::new();
    // "Ban" on a buyer fills the form in rather than banning outright: the
    // reason is worth reading over, and the IP choice still has to be made.
    let pick = Callback::new(move |(who, why): (String, String)| {
        user.set(who);
        reason.set(why);
        notice.set(None);
        if let Some(form) = form.get_untracked() {
            form.scroll_into_view();
        }
    });

    // Derived bans hang off the ban they were matched to; only originals are
    // rows of their own. A derived ban whose original is gone is shown too,
    // or it would be invisible.
    let roots = Signal::derive(move || {
        let all = bans.get().unwrap_or_default();
        all.iter()
            .filter(|ban| match &ban.linked_to {
                None => true,
                Some(root) => !all.iter().any(|other| &other.sub == root),
            })
            .cloned()
            .collect::<Vec<_>>()
    });

    view! {
        <AnimatedPage class="min-h-screen text-white">
            <div class="mx-auto max-w-6xl px-6 py-10 md:px-10 md:py-14">
                <header class="mb-16">
                    <p class=cn!("mb-10", EYEBROW)>"Infinity / Admin / Bans"</p>
                    <h1 class="text-4xl leading-[1.05] font-extralight tracking-tight md:text-6xl">
                        "Account "
                        <span class="font-semibold text-accent-300">"bans"</span>
                    </h1>
                    <p class="mt-8 max-w-2xl border-l border-accent-400/40 pl-5 font-light text-white/65">
                        "For refund abuse and chargebacks. A banned account can't see the store, buy, or download. New accounts from the same device, Discord account, email address or recent IP address are banned automatically."
                    </p>
                    <p class="mt-4 font-mono text-[11px] tracking-[0.2em] text-amber-300 uppercase">
                        "Staff"
                    </p>
                </header>

                <BuyerLookup on_ban=pick />
                <RefundHistory on_ban=pick />

                <section node_ref=form class="mb-20 scroll-mt-[8rem]">
                    <SectionLabel num="03" label="Ban an account" />
                    {move || {
                        error
                            .get()
                            .map(|message| {
                                view! {
                                    <Alert
                                        tone=Tone::Danger
                                        title="That didn't work"
                                        description=message
                                        class="mb-6"
                                    />
                                }
                            })
                    }}
                    {move || {
                        notice
                            .get()
                            .map(|message| {
                                view! {
                                    <Alert
                                        tone=Tone::Accent
                                        title="Done"
                                        description=message
                                        class="mb-6"
                                    />
                                }
                            })
                    }}
                    <div class="grid gap-4 md:grid-cols-2">
                        <Field label="Email or Auth0 user id" required=true>
                            <TextInput
                                value=user
                                on_input=Callback::new(move |v| user.set(v))
                                placeholder="buyer@example.com or auth0|64f…"
                                disabled=saving
                            />
                        </Field>
                        <Field label="Reason" required=true>
                            <TextInput
                                value=reason
                                on_input=Callback::new(move |v| reason.set(v))
                                placeholder="Chargeback on order #1234"
                                disabled=saving
                            />
                        </Field>
                    </div>
                    <div class="mt-5 flex flex-col gap-4 md:flex-row md:items-center md:justify-between">
                        <label class="flex cursor-pointer items-start gap-2.5 text-sm font-light text-white/60 select-none">
                            <input
                                type="checkbox"
                                prop:checked=move || ban_ips.get()
                                on:change=move |ev| ban_ips.set(event_target_checked(&ev))
                                class="mt-0.5 h-4 w-4 shrink-0 cursor-pointer rounded border-white/20 bg-white/5 accent-accent-600"
                            />
                            <span>
                                "Also ban the IP addresses they used in the last 30 days. Untick for a shared network such as a university. Their devices are banned either way."
                            </span>
                        </label>
                        <Button
                            variant=Variant::Solid
                            loading=saving
                            disabled=incomplete
                            on_click=Callback::new(submit)
                            class="shrink-0"
                        >
                            "Ban account"
                        </Button>
                    </div>
                </section>

                <section class="mb-20">
                    <SectionLabel num="04" label="Banned accounts" />
                    {move || {
                        if bans.with(Option::is_none) {
                            return view! {
                                <p class=cn!("border-t border-white/10 py-8", EYEBROW)>"Loading…"</p>
                            }
                                .into_any();
                        }
                        let rows = roots.get();
                        if rows.is_empty() {
                            return view! {
                                <p class="border-t border-white/10 py-8 font-light text-white/55">
                                    "Nobody is banned."
                                </p>
                            }
                                .into_any();
                        }
                        let all = bans.get().unwrap_or_default();
                        view! {
                            <div class="border-b border-white/10">
                                {rows
                                    .into_iter()
                                    .map(|ban| {
                                        let derived = all
                                            .iter()
                                            .filter(|other| {
                                                other.linked_to.as_deref() == Some(ban.sub.as_str())
                                            })
                                            .cloned()
                                            .collect::<Vec<_>>();
                                        view! {
                                            <BanRow
                                                ban=ban
                                                derived=derived
                                                on_changed=Callback::new(move |message: String| {
                                                    notice.set(Some(message));
                                                    refresh();
                                                })
                                                on_error=Callback::new(move |message: String| {
                                                    error.set(Some(message));
                                                })
                                            />
                                        }
                                    })
                                    .collect_view()}
                            </div>
                        }
                            .into_any()
                    }}
                </section>
            </div>
        </AnimatedPage>
    }
}

#[component]
fn BanRow(
    ban: Ban,
    derived: Vec<Ban>,
    #[prop(into)] on_changed: Callback<String>,
    #[prop(into)] on_error: Callback<String>,
) -> impl IntoView {
    let auth = use_auth();
    let confirm = RwSignal::new(false);
    let busy = RwSignal::new(false);
    let sub = StoredValue::new(ban.sub.clone());

    let unban = move |()| {
        confirm.set(false);
        busy.set(true);
        spawn_local(async move {
            let Some(token) = auth.token().await else {
                busy.set(false);
                on_error.run("Your session expired. Sign in again.".into());
                return;
            };
            match api::unban_user(&token, &sub.get_value()).await {
                Ok(lifted) => on_changed.run(format!(
                    "Lifted {} ban{}. Each account has to sign out and back in before it works again.",
                    lifted.len(),
                    if lifted.len() == 1 { "" } else { "s" },
                )),
                Err(err) => on_error.run(err),
            }
            busy.set(false);
        });
    };

    let title = ban.email.clone().unwrap_or_else(|| ban.sub.clone());
    let dialog_title = title.clone();
    let derived_count = derived.len();
    // A derived ban listed on its own has lost its original.
    let orphaned = ban.linked_to.is_some();

    view! {
        <div class="border-t border-white/10 py-6">
            <div class="flex flex-col gap-4 md:flex-row md:items-start md:justify-between">
                <div class="min-w-0">
                    <div class="flex flex-wrap items-baseline gap-x-4 gap-y-1">
                        <span class="truncate text-base font-medium">{title}</span>
                        <span class=cn!(TAG, "text-red-300")>
                            {if orphaned { "Derived ban" } else { "Banned" }}
                        </span>
                        {(!ban.role_synced)
                            .then(|| {
                                view! {
                                    <span
                                        class=cn!(TAG, "text-amber-300")
                                        title=ban.role_error.clone().unwrap_or_default()
                                    >
                                        "Auth0 role missing"
                                    </span>
                                }
                            })}
                    </div>
                    <p class="mt-1 font-mono text-[11px] break-all text-white/45">
                        {format!("{} · {}", ban.sub, stamp(&ban.banned_at))}
                    </p>
                    <p class="mt-3 max-w-2xl text-sm leading-relaxed font-light text-white/75">
                        {ban.reason.clone()}
                    </p>
                    <Signals keys=ban.signals.clone() />
                </div>
                <Button
                    variant=Variant::Ghost
                    size=Size::Xs
                    loading=busy
                    on_click=Callback::new(move |()| confirm.set(true))
                    class="shrink-0 self-start"
                >
                    "Lift ban"
                </Button>
            </div>

            {(!derived.is_empty())
                .then(|| {
                    view! {
                        <div class="mt-5 border-l border-white/15 pl-5">
                            <p class=cn!("mb-3", EYEBROW)>"Caught evading this ban"</p>
                            {derived
                                .into_iter()
                                .map(|alt| {
                                    view! {
                                        <div class="py-2">
                                            <p class="font-mono text-[11px] break-all text-white/70">
                                                {alt.email.clone().unwrap_or_else(|| alt.sub.clone())}
                                                <span class="text-white/40">
                                                    {format!(
                                                        " · {} · {}",
                                                        matched_on(alt.signal.as_deref()),
                                                        stamp(&alt.banned_at),
                                                    )}
                                                </span>
                                            </p>
                                            <Signals keys=alt.signals.clone() />
                                        </div>
                                    }
                                })
                                .collect_view()}
                        </div>
                    }
                })}

            <ConfirmDialog
                open=confirm
                on_close=Callback::new(move |()| confirm.set(false))
                on_confirm=Callback::new(unban)
                title="Lift this ban?"
                message=format!(
                    "{dialog_title} gets access back, and the addresses, devices and other signals banned with the account are released.{}",
                    match derived_count {
                        0 => String::new(),
                        1 => " The 1 account caught evading this ban is unbanned too.".to_string(),
                        n => format!(" The {n} accounts caught evading this ban are unbanned too."),
                    },
                )
                confirm_label="Lift ban"
                tone=Tone::Danger
            />
        </div>
    }
}

/// What was banned along with an account.
#[component]
fn Signals(keys: Vec<String>) -> impl IntoView {
    (!keys.is_empty()).then(|| {
        view! {
            <p class="mt-3 flex flex-wrap gap-x-4 gap-y-1 font-mono text-[11px] text-white/40">
                {keys
                    .iter()
                    .map(|key| view! { <span class="break-all">{signal_label(key)}</span> })
                    .collect_view()}
            </p>
        }
    })
}
