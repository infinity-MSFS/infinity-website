//! The "Modding API" category: the public modding API of the Infinity
//! DC-10 / MD-10 / KC-10, its `mod.toml` format, its SDKs and the Mod
//! Manager. One file per page; the helpers below are shared by all of them.

use infinity_ui::prelude::*;

use crate::nav;

mod entries;
mod manager;
mod manifest;
mod overview;
mod protocol;
mod quick_start;
mod rules;
mod sdk_cpp;
mod sdk_js;
mod sdk_rescript;
mod sdk_rust;

/// The category these pages are listed under in the docs picker.
pub const CATEGORY: &str = "Modding API";

/// The label beside each page's eyebrow.
const SCOPE: &str = "Modding API";

/// The SDK repository: the protocol spec, the SDKs and their examples.
const REPO_SDK: &str = "https://github.com/infinity-MSFS/infinity-mod-sdk";

/// Every example, one folder per language and kind of mod.
const EXAMPLES: &str = "https://github.com/infinity-MSFS/infinity-mod-sdk/tree/master/examples";
const EXAMPLE_MOD_TOML: &str =
    "https://github.com/infinity-MSFS/infinity-mod-sdk/tree/master/examples/mod-toml";
const EXAMPLE_RUST_NATIVE: &str =
    "https://github.com/infinity-MSFS/infinity-mod-sdk/tree/master/examples/rust-native";
const EXAMPLE_RUST_WASM: &str =
    "https://github.com/infinity-MSFS/infinity-mod-sdk/tree/master/examples/rust-wasm-mod";
const EXAMPLE_CPP_NATIVE: &str =
    "https://github.com/infinity-MSFS/infinity-mod-sdk/tree/master/examples/cpp-native";
const EXAMPLE_CPP_WASM: &str =
    "https://github.com/infinity-MSFS/infinity-mod-sdk/tree/master/examples/cpp-wasm-mod";
const EXAMPLE_TS_PAGE: &str =
    "https://github.com/infinity-MSFS/infinity-mod-sdk/tree/master/examples/ts-coherent-page";
const EXAMPLE_JS_PAGE: &str =
    "https://github.com/infinity-MSFS/infinity-mod-sdk/tree/master/examples/js-coherent-page";
const EXAMPLE_RESCRIPT_PAGE: &str =
    "https://github.com/infinity-MSFS/infinity-mod-sdk/tree/master/examples/rescript-coherent-page";

/// The style the other docs pages give a link.
const LINK: &str = "text-accent-300/80 underline-offset-4 hover:underline";

/// Every page of the category, in reading order.
pub fn docs() -> Vec<Doc> {
    vec![
        overview::doc(),
        quick_start::doc(),
        manifest::doc(),
        protocol::doc(),
        entries::doc(),
        sdk_rust::doc(),
        sdk_cpp::doc(),
        sdk_js::doc(),
        sdk_rescript::doc(),
        manager::doc(),
        rules::doc(),
    ]
}

/// Prose with `code` spans: every backtick-quoted run becomes inline code.
fn rich(text: &'static str) -> impl IntoView {
    text.split('`')
        .enumerate()
        .map(|(i, part)| {
            if i % 2 == 1 {
                view! { <InlineCode>{part}</InlineCode> }.into_any()
            } else {
                part.into_any()
            }
        })
        .collect_view()
}

/// A plain reference table. Cells are [`rich`] text.
fn table<const N: usize>(
    columns: [&'static str; N],
    rows: &'static [[&'static str; N]],
) -> impl IntoView {
    let columns: Vec<Column> = columns.into_iter().map(Column::new).collect();
    view! {
        <Table columns=columns>
            {rows
                .iter()
                .map(|row| {
                    view! {
                        <Row>
                            {row
                                .iter()
                                .enumerate()
                                .map(|(i, cell)| view! { <Cell index=i>{rich(cell)}</Cell> })
                                .collect_view()}
                        </Row>
                    }
                })
                .collect_view()}
        </Table>
    }
}

/// A link to another page of the developer docs.
fn doc_link(slug: &'static str, label: &'static str) -> impl IntoView {
    let href = format!("{}/{slug}", nav::DEVELOPER_DOCS);
    view! {
        <a href=href class=LINK>
            {label}
        </a>
    }
}

/// A link that leaves the site.
fn ext_link(href: &'static str, label: &'static str) -> impl IntoView {
    view! {
        <a href=href target="_blank" rel="noreferrer" class=LINK>
            {label}
        </a>
    }
}
