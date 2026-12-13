//! What staff need to answer a refund request, on the bans page: where one
//! buyer's orders stand under the refund policy, and who keeps asking for money
//! back. A view over the worker's `/v1/admin/purchases` and `/v1/admin/refunds`
//! (`purchases.ts`), which holds all the logic.

use infinity_ui::prelude::*;
use leptos::task::spawn_local;

use super::bans_admin::{TAG, stamp};
use crate::api::{self, BuyerAccount, BuyerOrder, RefundedBuyer};
use crate::auth::use_auth;
use crate::components::{EYEBROW, SectionLabel};

/// Who to ban, and the reason to suggest.
type BanPick = Callback<(String, String)>;

/// Refunds shown before "Show all".
const HISTORY_ROWS: usize = 25;

fn plural(n: u32, one: &str) -> String {
    format!("{n} {one}{}", if n == 1 { "" } else { "s" })
}

/// "2 refunds, 1 chargeback", for the page and for a ban's reason.
fn tally(refunds: u32, disputes: u32) -> String {
    match (refunds, disputes) {
        (0, 0) => "No refunds".into(),
        (r, 0) => plural(r, "refund"),
        (0, d) => plural(d, "chargeback"),
        (r, d) => format!("{}, {}", plural(r, "refund"), plural(d, "chargeback")),
    }
}

/// The verdict on a change-of-mind refund: a tag, its colour and what to do.
fn verdict(order: &BuyerOrder) -> (&'static str, &'static str, String) {
    let delivered = order.delivered_at.as_deref().map(stamp).unwrap_or_default();
    match order.standing.as_str() {
        "refunded" => {
            let refund = order.refund.as_ref();
            let when = refund.map(|r| stamp(&r.at)).unwrap_or_default();
            (
                match refund.map(|r| r.kind.as_str()) {
                    Some("dispute") => "Chargeback",
                    Some("partial") => "Partly refunded",
                    _ => "Refunded",
                },
                "text-white/55",
                if delivered.is_empty() {
                    format!("{when}. No delivery on record before it.")
                } else {
                    format!("{when}, after it was delivered on {delivered}.")
                },
            )
        }
        "final" => (
            "Sale final",
            "text-red-300",
            format!(
                "Delivered {delivered}, which made the sale final. Only a fault or a mistaken charge may be refunded."
            ),
        ),
        "final_recent" => (
            "Sale final",
            "text-red-300",
            format!(
                "Delivered {delivered}, which made the sale final. It's less than 14 days since they ordered, so a buyer in the EU or UK can probably still cancel by law."
            ),
        ),
        "open" => (
            "Refundable",
            "text-emerald-300",
            "Not downloaded or unlocked, and still inside the 14 days. Outside the UK and EU that's one refund per customer, so check the count above.".into(),
        ),
        "closed" => (
            "Window over",
            "text-red-300",
            "Never downloaded or unlocked, but the 14 days have passed.".into(),
        ),
        _ => (
            "No record",
            "text-amber-300",
            "Ordered before downloads were recorded, so we can't tell whether they have it.".into(),
        ),
    }
}

#[component]
pub fn BuyerLookup(on_ban: BanPick) -> impl IntoView {
    let auth = use_auth();
    let user = RwSignal::new(String::new());
    let busy = RwSignal::new(false);
    let error = RwSignal::new(None::<String>);
    let found = RwSignal::new(None::<Vec<BuyerAccount>>);

    let look_up = move || {
        let who = user.get_untracked().trim().to_string();
        if who.is_empty() || busy.get_untracked() {
            return;
        }
        busy.set(true);
        error.set(None);
        found.set(None);
        spawn_local(async move {
            let result = match auth.token().await {
                Some(token) => api::buyer(&token, &who).await,
                None => Err("Your session expired. Sign in again.".into()),
            };
            match result {
                Ok(accounts) => found.set(Some(accounts)),
                Err(message) => error.set(Some(message)),
            }
            busy.set(false);
        });
    };

    view! {
        <section class="mb-20">
            <SectionLabel num="01" label="Check a refund request" />
            <form
                class="flex flex-col gap-4 md:flex-row md:items-end"
                on:submit=move |ev| {
                    ev.prevent_default();
                    look_up();
                }
            >
                <div class="flex-1">
                    <Field label="Account email or Auth0 user id">
                        <TextInput
                            value=user
                            on_input=Callback::new(move |v| user.set(v))
                            placeholder="buyer@example.com or auth0|64f…"
                        />
                    </Field>
                </div>
                <Button
                    variant=Variant::Solid
                    loading=busy
                    disabled=Signal::derive(move || user.with(|u| u.trim().is_empty()))
                    on_click=Callback::new(move |()| look_up())
                    class="shrink-0"
                >
                    "Look up"
                </Button>
            </form>
            {move || {
                error
                    .get()
                    .map(|message| {
                        view! {
                            <Alert
                                tone=Tone::Danger
                                title="That didn't work"
                                description=message
                                class="mt-6"
                            />
                        }
                    })
            }}
            {move || {
                found
                    .get()
                    .map(|accounts| {
                        accounts
                            .into_iter()
                            .map(|account| view! { <Buyer account=account on_ban=on_ban /> })
                            .collect_view()
                    })
            }}
        </section>
    }
}

#[component]
fn Buyer(account: BuyerAccount, on_ban: BanPick) -> impl IntoView {
    let history = tally(account.refunds, account.disputes);
    let title = account.email.clone().unwrap_or_else(|| account.sub.clone());
    let sub = account.sub.clone();
    let reason = match (account.refunds, account.disputes) {
        (0, 0) => String::new(),
        _ => format!("Refund abuse: {}", history.to_lowercase()),
    };

    view! {
        <div class="mt-8 border-t border-white/10 pt-6">
            <div class="flex flex-col gap-4 md:flex-row md:items-start md:justify-between">
                <div class="min-w-0">
                    <div class="flex flex-wrap items-baseline gap-x-4 gap-y-1">
                        <span class="truncate text-base font-medium">{title}</span>
                        <span class=cn!(
                            TAG,
                            if account.refunds + account.disputes > 0 { "text-amber-300" } else { "text-white/55" }
                        )>{history}</span>
                        {account.banned.then(|| view! { <span class=cn!(TAG, "text-red-300")>"Banned"</span> })}
                    </div>
                    <p class="mt-1 font-mono text-[11px] break-all text-white/45">
                        {account.sub.clone()}
                    </p>
                </div>
                {(!account.banned)
                    .then(|| {
                        view! {
                            <Button
                                variant=Variant::Ghost
                                size=Size::Xs
                                on_click=Callback::new(move |()| {
                                    on_ban.run((sub.clone(), reason.clone()))
                                })
                                class="shrink-0 self-start"
                            >
                                "Ban…"
                            </Button>
                        }
                    })}
            </div>

            {account
                .orders
                .is_empty()
                .then(|| {
                    view! {
                        <p class="mt-5 max-w-2xl text-sm font-light text-white/60">
                            "No orders on record. Orders are kept here from the day this page went live; for older ones, look in Lemon Squeezy."
                        </p>
                    }
                })}
            {account
                .orders
                .iter()
                .map(|order| {
                    let (tag, color, detail) = verdict(order);
                    let store = if order.provider == "lemon" { "Lemon Squeezy" } else { "Stripe" };
                    let reference = order
                        .order_number
                        .as_ref()
                        .map_or_else(|| order.order_id.clone(), |n| format!("#{n}"));
                    // Several separate aircraft on one order: the worker couldn't tell
                    // which one the money was for, so it removed none.
                    let unfinished = order.standing != "refunded"
                        && order.refund.as_ref().is_some_and(|r| r.kind == "partial");
                    view! {
                        <div class="mt-5 border-l border-white/15 pl-5">
                            <div class="flex flex-wrap items-baseline gap-x-4 gap-y-1">
                                <span class="font-medium">{order.names.join(", ")}</span>
                                <span class=cn!(TAG, color)>{tag}</span>
                                {unfinished
                                    .then(|| {
                                        view! {
                                            <span class=cn!(
                                                TAG, "text-amber-300"
                                            )>"Partly refunded, nothing removed"</span>
                                        }
                                    })}
                            </div>
                            <p class="mt-1 font-mono text-[11px] break-all text-white/45">
                                {format!("{store} {reference} · ordered {}", stamp(&order.at))}
                            </p>
                            <p class="mt-2 max-w-2xl text-sm leading-relaxed font-light text-white/75">
                                {detail}
                            </p>
                            {unfinished
                                .then(|| {
                                    view! {
                                        <p class="mt-2 max-w-2xl text-sm leading-relaxed font-light text-white/75">
                                            "Stripe doesn't say which of these aircraft the money was for. Remove that one's role from the account in Auth0."
                                        </p>
                                    }
                                })}
                        </div>
                    }
                })
                .collect_view()}

            {(!account.deliveries.is_empty())
                .then(|| {
                    view! {
                        <p class="mt-5 flex flex-wrap gap-x-4 gap-y-1 font-mono text-[11px] text-white/40">
                            {account
                                .deliveries
                                .iter()
                                .map(|d| {
                                    let verb = if d.kind == "unlock" { "unlocked" } else { "downloaded" };
                                    view! {
                                        <span>
                                            {format!("{} first {verb} {}", d.product, stamp(&d.first))}
                                        </span>
                                    }
                                })
                                .collect_view()}
                        </p>
                    }
                })}
        </div>
    }
}

#[component]
pub fn RefundHistory(on_ban: BanPick) -> impl IntoView {
    let auth = use_auth();
    let buyers = RwSignal::new(None::<Vec<RefundedBuyer>>);
    let error = RwSignal::new(None::<String>);
    let importing = RwSignal::new(None::<String>);
    let show_all = RwSignal::new(false);

    let refresh = move || {
        spawn_local(async move {
            let Some(token) = auth.token().await else {
                return;
            };
            match api::refunded_buyers(&token).await {
                Ok(list) => buyers.set(Some(list)),
                Err(message) => {
                    buyers.set(Some(Vec::new()));
                    error.set(Some(message));
                }
            }
        });
    };
    Effect::new(move |_| {
        if auth.is_authenticated.get() {
            refresh();
        }
    });

    // One page per call, so no single request outgrows the worker's limits. A
    // failure part way keeps what came before it; running it again is safe.
    let import = move |()| {
        error.set(None);
        importing.set(Some("Importing…".into()));
        spawn_local(async move {
            let (mut page, mut added) = (1, 0);
            loop {
                let Some(token) = auth.token().await else {
                    error.set(Some("Your session expired. Sign in again.".into()));
                    break;
                };
                match api::import_refunds(&token, page).await {
                    Ok(done) => {
                        added += done.added;
                        if page >= done.last_page {
                            break;
                        }
                        importing.set(Some(format!(
                            "Page {page} of {}, {} found",
                            done.last_page,
                            plural(added, "refund")
                        )));
                        page += 1;
                    }
                    Err(message) => {
                        error.set(Some(message));
                        break;
                    }
                }
            }
            importing.set(None);
            refresh();
        });
    };

    view! {
        <section class="mb-20">
            <SectionLabel num="02" label="Refund history" />
            <div class="mb-6 flex flex-col gap-4 md:flex-row md:items-center md:justify-between">
                <p class="max-w-2xl text-sm font-light text-white/60">
                    "Everyone who has had money back, most refunds first. Different spellings of one email address count as one buyer. New refunds are added by themselves; import once to bring in the ones Lemon Squeezy made before this page existed."
                </p>
                <Button
                    variant=Variant::Ghost
                    size=Size::Sm
                    loading=Signal::derive(move || importing.with(Option::is_some))
                    on_click=Callback::new(import)
                    class="shrink-0"
                >
                    {move || importing.get().unwrap_or_else(|| "Import old refunds".into())}
                </Button>
            </div>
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
                let Some(list) = buyers.get() else {
                    return view! {
                        <p class=cn!("border-t border-white/10 py-8", EYEBROW)>"Loading…"</p>
                    }
                        .into_any();
                };
                if list.is_empty() {
                    return view! {
                        <p class="border-t border-white/10 py-8 font-light text-white/55">
                            "No refunds on record."
                        </p>
                    }
                        .into_any();
                }
                let total = list.len();
                let shown = if show_all.get() { total } else { HISTORY_ROWS };
                view! {
                    <div class="border-b border-white/10">
                        {list
                            .into_iter()
                            .take(shown)
                            .map(|buyer| view! { <RefundedRow buyer=buyer on_ban=on_ban /> })
                            .collect_view()}
                    </div>
                    {(total > shown)
                        .then(|| {
                            view! {
                                <Button
                                    variant=Variant::Ghost
                                    size=Size::Sm
                                    on_click=Callback::new(move |()| show_all.set(true))
                                    class="mt-4"
                                >
                                    {format!("Show all {total}")}
                                </Button>
                            }
                        })}
                }
                    .into_any()
            }}
        </section>
    }
}

#[component]
fn RefundedRow(buyer: RefundedBuyer, on_ban: BanPick) -> impl IntoView {
    let count = buyer.refunds + buyer.disputes;
    let title = buyer
        .email
        .clone()
        .or_else(|| buyer.subs.first().cloned())
        .unwrap_or_default();
    // The account when we know it; the receipt's address needn't be the one
    // they sign in with.
    let target = buyer.subs.first().cloned().unwrap_or_else(|| title.clone());
    let history = tally(buyer.refunds, buyer.disputes);
    let reason = format!("Refund abuse: {}", history.to_lowercase());

    view! {
        <div class="flex flex-col gap-4 border-t border-white/10 py-5 md:flex-row md:items-start md:justify-between">
            <div class="min-w-0">
                <div class="flex flex-wrap items-baseline gap-x-4 gap-y-1">
                    <span class="truncate text-base font-medium">{title}</span>
                    <span class=cn!(
                        TAG,
                        if count > 1 || buyer.disputes > 0 { "text-amber-300" } else { "text-white/55" }
                    )>{history}</span>
                    {(buyer.after_delivery > 0)
                        .then(|| {
                            view! {
                                <span class=cn!(TAG, "text-amber-300")>
                                    {format!("{} after delivery", buyer.after_delivery)}
                                </span>
                            }
                        })}
                    {buyer.banned.then(|| view! { <span class=cn!(TAG, "text-red-300")>"Banned"</span> })}
                </div>
                {buyer
                    .orders
                    .iter()
                    .map(|order| {
                        let what = match order.kind.as_str() {
                            "dispute" => "chargeback",
                            "partial" => "partial refund",
                            _ => "refund",
                        };
                        let delivered = order
                            .delivered_at
                            .as_deref()
                            .map(|at| format!(" · delivered {}", stamp(at)))
                            .unwrap_or_default();
                        view! {
                            <p class="mt-1 font-mono text-[11px] break-words text-white/45">
                                {format!("{} · {what} {}{delivered}", order.names, stamp(&order.at))}
                            </p>
                        }
                    })
                    .collect_view()}
            </div>
            {(!buyer.banned)
                .then(|| {
                    view! {
                        <Button
                            variant=Variant::Ghost
                            size=Size::Xs
                            on_click=Callback::new(move |()| {
                                on_ban.run((target.clone(), reason.clone()))
                            })
                            class="shrink-0 self-start"
                        >
                            "Ban…"
                        </Button>
                    }
                })}
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tallies_read_as_words() {
        assert_eq!(tally(0, 0), "No refunds");
        assert_eq!(tally(1, 0), "1 refund");
        assert_eq!(tally(0, 2), "2 chargebacks");
        assert_eq!(tally(3, 1), "3 refunds, 1 chargeback");
    }
}
