use infinity_ui::prelude::*;

use crate::docs::prose::Term;

use super::{CATEGORY, EXAMPLE_MOD_TOML, SCOPE, doc_link, ext_link, rich, table};

pub fn doc() -> Doc {
    Doc::new("mod-quick-start", "Quick start", "Guide", CATEGORY)
        .scope(SCOPE)
        .tagline(
            "A working mod in five minutes: write a `mod.toml`, put it in a folder, enable it in the Infinity Manager. No code and nothing to build.",
        )
        .tags(["mod.toml", "Infinity Manager", "No code"])
        .section(before())
        .section(folder())
        .section(write())
        .section(enable())
        .section(check())
        .section(refused())
        .section(next())
}

fn before() -> DocSection {
    DocSection::new("before", "Before you start", || {
        view! {
            <List>
                <ListItem>"Microsoft Flight Simulator 2024 with the Infinity DC-10, MD-10 or KC-10 installed."</ListItem>
                <ListItem>
                    "The Infinity Manager. Modding needs no account: freeware users mod too."
                </ListItem>
                <ListItem>"A text editor."</ListItem>
            </List>
        }
    })
    .numbered("1")
    .summary("The sim, an Infinity trijet, and the Infinity Manager.")
}

fn folder() -> DocSection {
    DocSection::new("folder", "Make a folder", || {
        view! {
            <P>
                {rich(
                    "A mod is a folder with a file named exactly `mod.toml` at its root. Put the folder directly inside either:",
                )}
            </P>
            <List>
                <ListItem>
                    <Term>"Your MSFS Community folder"</Term>
                    ", e.g. "
                    <InlineCode>"Community\\heavy-hydraulics\\mod.toml"</InlineCode>
                    ". The mod can then ship like any other Community package."
                </ListItem>
                <ListItem>
                    <Term>"The Manager's own mods folder"</Term>
                    ". The "
                    <em>"Open mods folder"</em>
                    " button on the Mods page opens it."
                </ListItem>
            </List>
        }
    })
    .numbered("2")
    .summary("One folder per mod, with `mod.toml` at its root.")
}

fn write() -> DocSection {
    DocSection::new("write", "Write mod.toml", || {
        view! {
            <CodeBlock
                language="toml"
                title="Community\\heavy-hydraulics\\mod.toml"
                code=r#"schema = 1

[mod]
id = "com.example.heavy-hydraulics"   # reverse-DNS, lower case, unique
name = "Heavy Hydraulics"
version = "1.2.0"
authors = ["A. Modder"]
description = "Bigger engine-driven pumps."

# Free tier: anyone may apply params. These are `rebuild` params: they
# take effect at the next flight load (or once the aircraft is cold, dark
# and stopped on the ground).
[params]
"hydraulics.sys.1.edp.max_flow_gpm" = 48.0
"hydraulics.sys.2.edp.max_flow_gpm" = 48"#
            />

            <P>
                "A commented copy of this mod, with a Paid fault and a per-module override, is in the SDK repository's "
                {ext_link(EXAMPLE_MOD_TOML, "examples/mod-toml")}
                " folder."
            </P>

            <P>
                {rich(
                    "Each key under `[params]` is a registry path (quote it: it contains dots) and each value is in the entry's unit. Engine-driven pump delivery may be set anywhere from 38 to 50 gpm; the ",
                )}
                {doc_link("mod-entries", "Entry reference")}
                " lists every path and range."
            </P>
        }
    })
    .numbered("3")
    .summary("A `[mod]` table that says who the mod is, and `[params]` with the values.")
}

fn enable() -> DocSection {
    DocSection::new("enable", "Enable it in the Manager", || {
        view! {
            <List ordered=true>
                <ListItem>
                    "Open the Infinity Manager's Library and press the "
                    <em>"Mods"</em>
                    " button on the DC-10's card. It is shown once the aircraft is installed; the Mods page is not a tab in the navigation bar."
                </ListItem>
                <ListItem>
                    "Press "
                    <em>"Rescan"</em>
                    ". The mod appears in the list. "
                    <Term>"New mods start disabled."</Term>
                </ListItem>
                <ListItem>"Switch it to Enabled."</ListItem>
            </List>
        }
    })
    .numbered("4")
    .summary("Mods → Rescan → Enabled.")
}

fn check() -> DocSection {
    DocSection::new("check", "Load a flight and check", || {
        view! {
            <P>
                "Load the aircraft. The Mods page says "
                <em>"Connected to the DC-10"</em>
                " (or MD-10, KC-10) once the aircraft answers, and each mod card shows the aircraft's answer:"
            </P>
            <List>
                <ListItem>
                    <em>"Accepted by the aircraft (change N)."</em>
                    " The values are in."
                </ListItem>
                <ListItem>
                    <em>"Applies when the aircraft is next built — on the ground and stopped, or at the next flight."</em>
                    {rich(
                        " Pump delivery is a `rebuild` param: it lands at the next flight load, or as soon as the aircraft is cold, dark and stopped on the ground.",
                    )}
                </ListItem>
            </List>

            <P>
                {rich(
                    "The aircraft also publishes `L:AERO_MOD_ACTIVE`, the number of mods applied (0 when unmodded).",
                )}
            </P>
        }
    })
    .numbered("5")
    .summary("The mod card shows the aircraft's own answer.")
}

const REFUSED_ROWS: &[[&str; 2]] = &[
    [
        "`UNKNOWN_PATH`",
        "No such entry in this aircraft. Check the spelling against the Entry reference.",
    ],
    [
        "`OUT_OF_RANGE`",
        "The value is outside the entry's `[min, max]`.",
    ],
    [
        "`WRONG_KIND`",
        "A number where a boolean was expected, or the reverse.",
    ],
    [
        "`CONFLICT`",
        "Another mod already holds this entry. The card names it; reorder or disable one.",
    ],
    [
        "`INVALID`",
        "The values together break a rule, e.g. a compensator cut-in less than 50 psi under its setpoint.",
    ],
];

fn refused() -> DocSection {
    DocSection::new("refused", "If it is refused", || {
        view! {
            <P>
                "A refused mod applies nothing at all (all or nothing), and the card lists each problem by path:"
            </P>
            {table(["Problem", "What to do"], REFUSED_ROWS)}
            <P>
                "Before it is sent, the Manager also checks the mod against the loaded aircraft and warns about what it expects to be refused. The mod is sent anyway: the aircraft has the last word."
            </P>
        }
    })
    .numbered("6")
    .summary("All or nothing, with a reason per path.")
}

fn next() -> DocSection {
    DocSection::new("next", "Next", || {
        view! {
            <List>
                <ListItem>
                    {doc_link("mod-manifest", "mod.toml reference")}
                    ": targeting modules, per-module overrides, faults."
                </ListItem>
                <ListItem>
                    {doc_link("mod-sdk-js", "TypeScript / JavaScript")}
                    " or "
                    {doc_link("mod-sdk-rust", "Rust")}
                    ": inputs, live reads and interactive mods."
                </ListItem>
            </List>
        }
    })
    .numbered("7")
    .summary("Where to go after the first mod.")
}
