use infinity_ui::prelude::*;

use super::{CATEGORY, EXAMPLE_MOD_TOML, SCOPE, doc_link, ext_link, rich, table};

pub fn doc() -> Doc {
    Doc::new("mod-manifest", "mod.toml reference", "Reference · mod.toml", CATEGORY)
        .scope(SCOPE)
        .tagline(
            "A `mod.toml` is a mod written as data: the params it sets and the faults it makes active, with no program to run. The Infinity Manager reads it, checks it against the loaded aircraft and sends it as a `mod_apply`. Format 1.",
        )
        .tags(["mod.toml", "Format 1", "TOML", "Infinity Manager"])
        .section(where_found())
        .section(example())
        .section(top_level())
        .section(mod_table())
        .section(params())
        .section(faults())
        .section(overrides())
        .section(no_inputs())
        .section(checks())
}

fn where_found() -> DocSection {
    DocSection::new("where", "Where the Manager looks", || {
        view! {
            <P>
                {rich(
                    "The Manager looks for a file named exactly `mod.toml` at the root of a folder directly inside one of:",
                )}
            </P>
            <List>
                <ListItem>
                    "the Community folder of every simulator install it finds, and the install folder chosen in the Manager's settings;"
                </ListItem>
                <ListItem>
                    "the Manager's own mods folder (the "
                    <em>"Open mods folder"</em>
                    " button on the Mods page opens it)."
                </ListItem>
            </List>
            <P>
                "Community folders that are junctions or links are followed. A manifest larger than 1 MB is not read."
            </P>
        }
    })
    .numbered("1.0")
    .summary("A folder with `mod.toml` at its root, in a Community folder or the Manager's mods folder.")
}

fn example() -> DocSection {
    DocSection::new("example", "Example", || {
        view! {
            <CodeBlock
                language="toml"
                title="mod.toml"
                code=r#"schema = 1

[mod]
id = "com.example.heavy-hydraulics"
name = "Heavy Hydraulics"
version = "1.2.0"
authors = ["A. Modder"]
description = "Bigger engine-driven pumps."
modules = ["dc10", "md10"]          # optional; every module when absent

[params]
"hydraulics.sys.1.edp.max_flow_gpm" = 48.0
"hydraulics.sys.2.edp.max_flow_gpm" = 48

[faults]                            # Paid
active = ["hydraulics.res.1.leak"]

[modules.md10.params]               # optional per-module overrides
"hydraulics.sys.1.edp.max_flow_gpm" = 46.0"#
            />

            {table(
                ["Module", "What it is sent"],
                &[
                    ["`dc10`", "Both pumps at 48 gpm, and the reservoir 1 leak."],
                    ["`md10`", "Pump 1 at 46 gpm, pump 2 at 48 gpm, and the leak."],
                    ["`kc10`", "Nothing: it is not in `modules`."],
                ],
            )}

            <P>
                "The same file, commented line by line, is in the SDK repository's "
                {ext_link(EXAMPLE_MOD_TOML, "examples/mod-toml")}
                " folder."
            </P>
        }
    })
    .numbered("1.1")
    .summary("One file, three modules, three different changesets.")
}

const TOP_ROWS: &[[&str; 3]] = &[
    ["`schema`", "yes", "The manifest format. Must be `1`."],
    ["`[mod]`", "yes", "Who the mod is (below)."],
    [
        "`[params]`",
        "no",
        "`\"path\" = value` for `param` entries, applied to every targeted module.",
    ],
    [
        "`[faults]`",
        "no",
        "`active = [\"fault path\", …]`: faults to make active. Needs Paid.",
    ],
    [
        "`[modules.<module>]`",
        "no",
        "Overrides for one systems module (below).",
    ],
];

fn top_level() -> DocSection {
    DocSection::new("top-level", "Top level", || {
        view! {
            {table(["Key", "Required", "Meaning"], TOP_ROWS)}
            <Callout tone=Tone::Warning icon=icons::TRIANGLE_ALERT title="Unknown keys are an error">
                {rich(
                    "At every level. A typo (`[fault]` for `[faults]`) must not silently do nothing, so the whole manifest is refused and the Manager shows why on the mod's card.",
                )}
            </Callout>
        }
    })
    .numbered("2.0")
    .summary("`schema`, `[mod]`, and the optional `[params]`, `[faults]` and `[modules.*]`.")
}

const MOD_ROWS: &[[&str; 3]] = &[
    [
        "`id`",
        "yes",
        "The mod id: `[a-z0-9]` then `[a-z0-9._-]*`, at most 64 bytes. Reverse-DNS by convention (`com.example.heavy-hydraulics`). The Manager remembers enabled state and order by id, so keep it stable across versions.",
    ],
    ["`name`", "yes", "Display name."],
    [
        "`version`",
        "yes",
        "The mod's own version, free text (`\"1.2.0\"`).",
    ],
    ["`authors`", "no", "Array of strings."],
    ["`description`", "no", "Free text."],
    ["`homepage`", "no", "A URL."],
    [
        "`modules`",
        "no",
        "The systems modules the mod is for: any of `\"dc10\"`, `\"kc10\"`, `\"md10\"`. Absent or empty: all of them.",
    ],
    [
        "`api`",
        "no",
        "The API major the mod was written for. Absent: the current one (`1`). Any other value is refused.",
    ],
];

fn mod_table() -> DocSection {
    DocSection::new("mod", "[mod]", || {
        view! { {table(["Key", "Required", "Meaning"], MOD_ROWS)} }
    })
    .numbered("2.1")
    .summary("Identity, display text, and which modules the mod targets.")
}

const VALUE_ROWS: &[[&str; 3]] = &[
    [
        "number",
        "`48.0` or `48`",
        "In the entry's declared unit (see `mod_schema`). Integers are read as numbers.",
    ],
    ["boolean", "`true`", ""],
    [
        "table",
        "`[[0.0, 1.0], [10.0, 2.5]]`",
        "`[x, y]` points, 1 to 64 of them, `x` strictly increasing, all finite. Piecewise-linear between points, held flat beyond the ends.",
    ],
];

fn params() -> DocSection {
    DocSection::new("params", "[params]", || {
        view! {
            <P>
                {rich(
                    "Each key is a registry path (quote it: it contains dots) and each value is one of:",
                )}
            </P>
            {table(["Value", "TOML", "Notes"], VALUE_ROWS)}
            <P>
                {rich(
                    "Paths must be in the registry grammar: dot-separated lower-case identifiers `[a-z][a-z0-9_]*` or one-based indices, at most 128 bytes. Whether a path exists, and whether its value is in range, is the aircraft's to say: the Manager checks the manifest against the loaded aircraft's schema, and the aircraft refuses what it does not accept. Every path is in the ",
                )}
                {doc_link("mod-entries", "Entry reference")}
                "."
            </P>
        }
    })
    .numbered("2.2")
    .summary("`\"path\" = value`, in the entry's unit.")
}

fn faults() -> DocSection {
    DocSection::new("faults", "[faults]", || {
        view! {
            <CodeBlock
                language="toml"
                title="faults"
                code=r#"[faults]
active = ["hydraulics.res.1.leak", "hydraulics.sys.3.line_leak"]"#
            />
            <P>
                {rich(
                    "`active` lists fault paths in the aircraft's own failure grammar, which is not the registry's: it can contain upper-case breaker ids such as `electrical.cb.LM_G16`. They are passed through untouched; only the aircraft can check them, and an unknown one is refused `UNKNOWN_PATH`.",
                )}
            </P>
            <P>
                {rich(
                    "Faults need Paid. Without it they are withheld (kept, and they land if Paid is verified later), not refused.",
                )}
            </P>
        }
    })
    .numbered("2.3")
    .summary("Failures to make active, in the aircraft's failure grammar. Paid.")
}

fn overrides() -> DocSection {
    DocSection::new("overrides", "[modules.<module>]", || {
        view! {
            <P>
                {rich("`<module>` is `dc10`, `kc10` or `md10`. Inside:")}
            </P>
            {table(
                ["Key", "Meaning"],
                &[
                    [
                        "`params`",
                        "Laid over the common `[params]` for that module: a path named here replaces the common value; other common params stand.",
                    ],
                    [
                        "`faults`",
                        "`active = [...]`: replaces the common fault list for that module when given.",
                    ],
                ],
            )}
            <P>
                {rich(
                    "An override for a module the mod does not target (not in `[mod].modules`) has no effect: an untargeted module gets an empty changeset.",
                )}
            </P>
        }
    })
    .numbered("2.4")
    .summary("Per-module values on top of the common ones.")
}

fn no_inputs() -> DocSection {
    DocSection::new("no-inputs", "No inputs", || {
        view! {
            <P>
                {rich(
                    "A manifest cannot carry `inputs`. An input is a hand on a crew control, leased for as long as the mod keeps heart-beating; a file has no hands. Use an SDK for inputs.",
                )}
            </P>
        }
    })
    .numbered("2.5")
    .summary("Inputs need a running client. Use an SDK.")
}

fn checks() -> DocSection {
    DocSection::new("checks", "What is checked, and when", || {
        view! {
            <P>"Without an aircraft, a manifest is refused when it:"</P>
            <List>
                <ListItem>"does not parse as TOML, or has an unknown key;"</ListItem>
                <ListItem>
                    {rich("has a `schema` other than `1`, or an `api` other than `1`;")}
                </ListItem>
                <ListItem>
                    {rich("has an `id` outside the mod id grammar;")}
                </ListItem>
                <ListItem>
                    {rich(
                        "names a module other than `dc10`, `kc10`, `md10` (in `[mod].modules` or `[modules.*]`);",
                    )}
                </ListItem>
                <ListItem>"has a param path outside the registry grammar;"</ListItem>
                <ListItem>"has a value that is not finite, or a malformed table."</ListItem>
            </List>
            <P>
                "Everything else is checked by the aircraft when the changeset is applied, all or nothing. See "
                {doc_link("mod-protocol", "Protocol")}
                " for the per-path problem codes."
            </P>
        }
    })
    .numbered("3.0")
    .summary("Shape is checked by the Manager; existence, range and rules by the aircraft.")
}
