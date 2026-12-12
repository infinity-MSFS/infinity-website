use infinity_ui::prelude::*;

use super::{CATEGORY, SCOPE, doc_link, rich, table};
use crate::docs::prose::{DocCard, Grid2, Term};

pub fn doc() -> Doc {
    Doc::new("mod-overview", "Modding API", "Overview", CATEGORY)
        .scope(SCOPE)
        .tagline(
            "Change how the Infinity DC-10, MD-10 and KC-10 behave (a pump's delivery, an accumulator's precharge, a gauge's calibration, a switch held) without touching the aircraft's code. A mod sends data; the aircraft checks every value against its own registry and applies it at a simulation tick boundary.",
        )
        .tags(["mod.toml", "CommBus", "Rust", "C++", "TypeScript", "ReScript"])
        .section(why())
        .section(model())
        .section(what_v1_does())
        .section(ways_to_ship())
        .section(aircraft())
        .section(tiers())
        .section(next())
}

fn why() -> DocSection {
    DocSection::new("why", "Why there is a modding API", || {
        view! {
            <Lead>
                "Every system in these aircraft runs in our own WASM modules. None of them uses the simulator's built-in systems."
            </Lead>
            <P>
                "That has a cost for you. The usual ways of tweaking an aircraft, like editing the simulator's cfg files, don't reach our systems, so building them this way took away the easy tweaking that most aircraft allow."
            </P>
            <P>
                "The modding API gives some of that back, in a simple and supported form. It is meant for small changes: a pump that delivers a little more, a gauge calibrated a little differently, a value you want to set to taste or for a fictional variant. If you are not happy with a performance figure, or you want to try system values the real aircraft never had, this is the place to do it."
            </P>
            <Callout tone=Tone::Info icon=icons::INFO title="What it is not">
                {rich(
                    "It is not a full systems editor. A mod can only change the entries the aircraft exposes, and only within each entry's documented range. That set is deliberately small today (see the ",
                )}
                {doc_link("mod-entries", "Entry reference")}
                ") and grows from release to release."
            </Callout>
        }
    })
    .numbered("0.0")
    .summary("Our systems don't use the simulator's, so its cfg files can't tweak them. This API gives users a supported way to make small changes.")
}

fn model() -> DocSection {
    DocSection::new("model", "How a mod works", || {
        view! {
            <Lead>
                "A mod never runs code inside the aircraft. It sends declarative data: "
                <em>"this parameter at this value, this switch held, this failure active"</em>
                ". The aircraft checks it against its own registry and applies it at the next tick boundary, or refuses it and says why."
            </Lead>

            <List>
                <ListItem>
                    <Term>"Ask, don't hard-code."</Term>
                    " "
                    {rich(
                        "The registry can differ per systems module and per variant. `mod_schema` lists every entry with its unit, range, default, tier and whether you may use it right now.",
                    )}
                </ListItem>
                <ListItem>
                    <Term>"Ranges are the serviceable envelope."</Term>
                    " "
                    {rich(
                        "No value inside an entry's `[min, max]` is a failure. Nothing a mod sends as a param can take the aircraft outside what a serviceable aircraft could be; breaking things on purpose is what the `fault` class is for.",
                    )}
                </ListItem>
                <ListItem>
                    <Term>"Full state, every time."</Term>
                    " "
                    {rich(
                        "`mod_apply` carries a mod's complete wanted state, never a delta. Sending it again is harmless, so a lost message heals on the next send.",
                    )}
                </ListItem>
                <ListItem>
                    <Term>"Policy is on what is touched."</Term>
                    " The aircraft checks every value against the entry's kind, range and tier, whoever sends it."
                </ListItem>
                <ListItem>
                    <Term>"Mods are disclosed."</Term>
                    " While any mod is applied the aircraft says so to the Infinity Manager, the EFB and Shared Cockpit seats."
                </ListItem>
            </List>
        }
    })
    .numbered("1.0")
    .summary("Declarative data in, checked against the aircraft's registry, applied at a tick boundary.")
}

const V1_ROWS: &[[&str; 4]] = &[
    [
        "Hydraulics",
        "Engine-driven pump delivery, compensator cut-in and setpoint, accumulator precharge, internal leakage, per system",
        "`param`",
        "Free",
    ],
    [
        "Engine indication",
        "N1, N2 and fuel-flow indicator gain, EGT indicator zero, per engine. Changes the gauge, not the engine",
        "`param`",
        "Free",
    ],
    [
        "Cockpit switches",
        "Engine-driven pump 1 switches, aux pumps, rudder standby power, engine and wing anti-ice, dome light, flood knobs",
        "`input` (leased)",
        "Free",
    ],
    [
        "Live values",
        "Hydraulic pressure, quantity and fluid temperature; N1, N2, EGT and fuel flow as the indicators read them",
        "`read`",
        "Paid",
    ],
    [
        "Failures",
        "The failures the aircraft itself knows, by their failure path",
        "`fault`",
        "Paid",
    ],
];

fn what_v1_does() -> DocSection {
    DocSection::new("what-v1-does", "What a mod can do in v1", || {
        view! {
            <P>
                "API 1.0 opens these surfaces. Every entry, with its range and unit, is in the "
                {doc_link("mod-entries", "Entry reference")}
                "."
            </P>

            {table(["Area", "What", "Class", "Tier"], V1_ROWS)}

            <Callout tone=Tone::Info icon=icons::INFO title="Not moddable">
                {rich(
                    "Anything that is not in the registry is out of reach, by design. That includes what the aircraft IS: its variant, its equipment fit and its product tier. The registry grows release by release; `mod_schema` is always the current answer.",
                )}
            </Callout>
        }
    })
    .numbered("1.1")
    .summary("Hydraulic and engine-indication params, a set of cockpit switches, live reads and failures.")
}

fn ways_to_ship() -> DocSection {
    DocSection::new("ways-to-ship", "Ways to ship a mod", || {
        view! {
            <Grid2>
                <DocCard eyebrow="no code" title="A mod.toml">
                    {rich(
                        "A file that lists params and faults. The Infinity Manager finds it, checks it against the loaded aircraft and applies it. Nothing to build. See ",
                    )}
                    {doc_link("mod-quick-start", "Quick start")}
                    " and "
                    {doc_link("mod-manifest", "mod.toml reference")}
                    "."
                </DocCard>
                <DocCard eyebrow="HTML / JS" title="A Coherent page">
                    {rich(
                        "An MSFS HTML/JS instrument or EFB app using `@infinity-msfs/mod-sdk` (TypeScript or plain JavaScript) or its ReScript bindings. Needed for inputs, reads and anything interactive.",
                    )}
                </DocCard>
                <DocCard eyebrow="WASM" title="Your own WASM module">
                    {rich(
                        "An MSFS WASM module written in Rust (`infinity-mod-sdk`) or C++ (the header-only `mod_sdk.hpp`). The client is ticked from your module's own update.",
                    )}
                </DocCard>
                <DocCard eyebrow="outside the sim" title="Through the Manager">
                    {rich(
                        "The Infinity Manager is itself a client of the API: it applies `mod.toml` mods over the same protocol and shows what the aircraft answered. The Rust client is sans-IO, so tools can drive it over any transport that reaches the two CommBus events.",
                    )}
                </DocCard>
            </Grid2>

            <P>
                "Every SDK has the same shape: a client that numbers requests, matches replies, times them out after 3 s, renews the input lease while it holds a changeset, and re-sends its changeset when the aircraft says it may have lost it."
            </P>
        }
    })
    .numbered("1.2")
    .summary("A mod.toml for the Manager, a Coherent page, a WASM module in Rust or C++, or a tool outside the sim.")
}

fn aircraft() -> DocSection {
    DocSection::new("aircraft", "Supported aircraft", || {
        view! {
            {table(
                ["Module", "Aircraft"],
                &[
                    ["`dc10`", "The DC-10 family"],
                    ["`kc10`", "The KC-10"],
                    ["`md10`", "The MD-10 family"],
                ],
            )}

            <P>
                {rich(
                    "Exactly one systems module runs per aircraft, and all three answer on the same two CommBus events, so a client needs no discovery: `mod_hello` says which module answered and which variant is loaded. A `mod.toml` can target some modules and override values per module.",
                )}
            </P>
        }
    })
    .numbered("1.3")
    .summary("`dc10`, `kc10` and `md10`, all on the same events.")
}

const TIER_ROWS: &[[&str; 3]] = &[
    [
        "Free",
        "Everyone, signed in or not",
        "`free` params and inputs (every param and input in v1), `mod_hello`, `mod_schema`, `mod_apply`, `mod_release`, `mod_query`",
    ],
    [
        "Paid",
        "Users the aircraft has verified for its Paid features",
        "Reads (`mod_read`, `mod_subscribe`), faults, and any entry whose tier is `paid`",
    ],
];

fn tiers() -> DocSection {
    DocSection::new("tiers", "Free and Paid", || {
        view! {
            {table(["Tier", "Who", "What"], TIER_ROWS)}

            <P>
                "Paid is the aircraft's own "
                <em>"Paid features"</em>
                " permission, the same one the EFB Systems viewer and the Failures app need, and the aircraft verifies it itself. A mod cannot claim it."
            </P>

            <Callout tone=Tone::Accent icon=icons::INFO title="Held, not refused">
                {rich(
                    "A Paid fault or entry sent without Paid does not refuse the changeset. It is listed as `withheld`, kept, and lands by itself once Paid is verified. Reads and subscriptions are the exception: without Paid they are refused `UNENTITLED`. Each entry's `available` flag says what this user can use right now, so a mod can grey out the rest instead of discovering it by refusal.",
                )}
            </Callout>
        }
    })
    .numbered("1.4")
    .summary("Free works for everyone. Paid surfaces are held until the aircraft verifies them.")
}

fn next() -> DocSection {
    DocSection::new("next", "Where next", || {
        view! {
            <List>
                <ListItem>
                    {doc_link("mod-quick-start", "Quick start")}
                    ": a working mod.toml in five minutes."
                </ListItem>
                <ListItem>
                    {doc_link("mod-protocol", "Protocol")}
                    ": the wire contract every SDK implements."
                </ListItem>
                <ListItem>
                    {doc_link("mod-entries", "Entry reference")}
                    ": every path a v1 mod can touch."
                </ListItem>
                <ListItem>
                    "SDKs: " {doc_link("mod-sdk-rust", "Rust")} ", "
                    {doc_link("mod-sdk-cpp", "C++")} ", "
                    {doc_link("mod-sdk-js", "TypeScript / JavaScript")} ", "
                    {doc_link("mod-sdk-rescript", "ReScript")} "."
                </ListItem>
                <ListItem>
                    {doc_link("mod-manager", "Mod Manager")} ": installing and ordering mods as a user."
                </ListItem>
                <ListItem>
                    {doc_link("mod-rules", "Rules & good citizenship")}
                    ": conflicts, disclosure, and when changes land."
                </ListItem>
            </List>
        }
    })
    .numbered("1.5")
    .summary("The rest of the category.")
}
