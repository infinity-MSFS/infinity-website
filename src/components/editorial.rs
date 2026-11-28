//! Shared pieces of the editorial page style: mono eyebrows, numbered section
//! labels, and the accent hairline that draws across a row on hover.

use infinity_ui::prelude::*;

pub const EYEBROW: &str = "font-mono text-[11px] tracking-[0.25em] text-white/50 uppercase";

/// Mono label followed by a hairline that runs to the edge of the column.
#[component]
pub fn SectionLabel(num: &'static str, label: &'static str) -> impl IntoView {
    view! {
        <div class=cn!("mb-8 flex items-center gap-4", EYEBROW)>
            <span class="text-accent-400/80">{num}</span>
            <span>{label}</span>
            <span class="h-px flex-1 bg-white/10"></span>
        </div>
    }
}

/// Shown in place of products to an account the worker has suspended.
#[component]
pub fn SuspendedNotice() -> impl IntoView {
    view! {
        <div class="border-t border-white/10 py-10">
            <p class="mb-3 font-mono text-[11px] tracking-[0.2em] text-red-300 uppercase">
                "Account suspended"
            </p>
            <p class="max-w-xl border-l border-red-400/50 pl-5 font-light text-white/65">
                "This account has been suspended, so the store and your products aren't available. If you think this is a mistake, contact us on Discord and we'll look into it."
            </p>
        </div>
    }
}

/// Accent line along the top edge that grows on hover. The parent needs
/// `group relative`.
#[component]
pub fn HoverRule() -> impl IntoView {
    view! {
        <span class="absolute -top-px left-0 h-px w-0 bg-accent-400 transition-all duration-300 group-hover:w-full"></span>
    }
}
