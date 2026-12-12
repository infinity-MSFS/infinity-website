use infinity_ui::prelude::*;

use crate::docs::prose::Term;

use super::{CATEGORY, REPO_SDK, SCOPE, doc_link, ext_link, rich, table};

pub fn doc() -> Doc {
    Doc::new("mod-protocol", "Protocol", "Reference · API 1.0", CATEGORY)
        .scope(SCOPE)
        .tagline(
            "The wire contract between a mod and the aircraft: two CommBus events, a JSON envelope, eight commands and two pushed events. Every SDK implements exactly this, and is checked against the same conformance vectors.",
        )
        .tags(["CommBus", "JSON", "API 1.0", "Leases", "Errors"])
        .section(transport())
        .section(envelope())
        .section(names())
        .section(values())
        .section(entries())
        .section(commands())
        .section(hello())
        .section(schema())
        .section(apply())
        .section(release())
        .section(leases())
        .section(reads())
        .section(query())
        .section(errors())
        .section(events())
        .section(limits())
        .section(shared_cockpit())
        .section(versioning())
}

fn transport() -> DocSection {
    DocSection::new("transport", "Transport", || {
        view! {
            {table(
                ["Event", "Direction", "Carries"],
                &[
                    ["`infinity.mod/mod_call`", "mod → aircraft", "requests"],
                    [
                        "`infinity.mod/mod_response`",
                        "aircraft → every listener",
                        "replies and pushed events",
                    ],
                ],
            )}
            <P>
                {rich(
                    "From a WASM module, call with the WASM broadcast flag. From a Coherent (HTML/JS) page, `RegisterCommBusListener` then `callWasm` (load `/JS/Services/CommBus.js` first). The aircraft broadcasts replies and events to both JS and WASM listeners.",
                )}
            </P>
            <P>
                {rich(
                    "Text is UTF-8 JSON. A WASM sender may append a NUL; receivers stop at the first NUL. Exactly one systems module (`dc10`, `kc10` or `md10`) runs per aircraft and all three answer on these events, so there is no discovery step.",
                )}
            </P>
        }
    })
    .numbered("1.0")
    .summary("CommBus, two events, UTF-8 JSON.")
}

fn envelope() -> DocSection {
    DocSection::new("envelope", "Envelope", || {
        view! {
            <CodeBlock
                language="json"
                title="the four shapes"
                code=r#"// request (mod_call)
{"requestId":"com.example.a#7","payload":{"t":"cmd","id":"com.example.a#7","name":"mod_apply","payload":{}}}

// reply
{"requestId":"com.example.a#7","ok":true,"response":{}}

// refusal
{"requestId":"com.example.a#7","ok":false,"error":"NOT_READY: no aircraft is loaded yet"}

// pushed event
{"t":"event","name":"mod_status","data":{}}"#
            />
            <List>
                <ListItem>
                    <Term>"Every listener sees every reply."</Term>
                    " "
                    {rich(
                        "A client must ignore a `requestId` it did not send, and must make its ids unique. The convention is `<mod_id>#<counter>`.",
                    )}
                </ListItem>
                <ListItem>
                    <Term>"No delivery guarantee."</Term>
                    " A client times a request out after 3 s and may retry it: every command is idempotent."
                </ListItem>
            </List>
        }
    })
    .numbered("1.1")
    .summary("Requests carry a `requestId`; replies echo it; events have none.")
}

fn names() -> DocSection {
    DocSection::new("names", "Names", || {
        view! {
            {table(
                ["Name", "Grammar", "Example"],
                &[
                    [
                        "Registry path",
                        "Dot-separated segments, each a lower-case identifier `[a-z][a-z0-9_]*` or a one-based index `[1-9][0-9]*`; at most 128 bytes",
                        "`hydraulics.sys.1.edp.max_flow_gpm`",
                    ],
                    [
                        "Fault path",
                        "The aircraft's own failure grammar (it can contain upper-case breaker ids). Pass it through untouched; only the aircraft can check it",
                        "`hydraulics.res.1.leak`, `electrical.cb.LM_G16`",
                    ],
                    [
                        "Mod id",
                        "`[a-z0-9]` then `[a-z0-9._-]*`, at most 64 bytes. Reverse-DNS by convention",
                        "`com.example.heavy-hydraulics`",
                    ],
                ],
            )}
        }
    })
    .numbered("1.2")
    .summary("Registry paths, fault paths and mod ids.")
}

fn values() -> DocSection {
    DocSection::new("values", "Values", || {
        view! {
            <P>
                {rich(
                    "A JSON `number`, a `boolean`, or a table `[[x, y], …]`: 1 to 64 points, `x` strictly increasing, piecewise-linear between them and held flat beyond the ends. Numbers are in the entry's declared `unit`. JSON cannot carry NaN or infinity, and anything non-finite is refused.",
                )}
            </P>
        }
    })
    .numbered("1.3")
    .summary("Number, boolean or breakpoint table, in the entry's unit.")
}

const CLASS_ROWS: &[[&str; 4]] = &[
    [
        "`param`",
        "Configuration: gains, thresholds, time constants, schedules",
        "`live` or `rebuild`",
        "Until released",
    ],
    [
        "`input`",
        "A crew control, as if a hand moved it",
        "`lease`",
        "While the lease holds",
    ],
    [
        "`fault`",
        "A failure (not listed in the schema)",
        "—",
        "Until released",
    ],
    ["`read`", "A value the aircraft computes", "`never`", "—"],
    [
        "`signal`, `state`",
        "Reserved; no module offers them in 1.0",
        "",
        "",
    ],
];

fn entries() -> DocSection {
    DocSection::new("entries", "Entries", || {
        view! {
            <CodeBlock
                language="json"
                title="an entry, as mod_schema lists it"
                code=r#"{
  "id": 1001,
  "path": "hydraulics.sys.1.edp.max_flow_gpm",
  "class": "param",
  "kind": "number",
  "unit": "gpm",
  "min": 38.0, "max": 50.0,
  "default": 44.0,
  "apply": "rebuild",
  "tier": "free",
  "available": true,
  "description": "Engine-driven pumps' maximum delivery (both pumps of the system), at full displacement and rated speed."
}"#
            />
            {table(["class", "What", "apply", "Lifetime"], CLASS_ROWS)}
            <List>
                <ListItem>
                    <Term>"kind"</Term>
                    {rich(" is `number`, `bool` or `table`.")}
                </ListItem>
                <ListItem>
                    <Term>"live"</Term>
                    " "
                    {rich(
                        "lands at the next tick. A value may change at most once a second per entry; a faster change is accepted and lands when the window passes.",
                    )}
                </ListItem>
                <ListItem>
                    <Term>"rebuild"</Term>
                    " "
                    {rich(
                        "is structural: it lands when the aircraft is next built, at the next flight load, or at a rebuild the aircraft makes for it while it is cold, dark and stopped on the ground. Until then the entry is listed in `pending_rebuild`.",
                    )}
                </ListItem>
                <ListItem>
                    <Term>"default"</Term>
                    " "
                    {rich(
                        "is the loaded variant's own value for a param. It can differ per variant: read it, don't assume it.",
                    )}
                </ListItem>
                <ListItem>
                    <Term>"available"</Term>
                    " "
                    {rich(
                        "is whether THIS user may use the entry right now. Grey unavailable entries out instead of discovering them by refusal.",
                    )}
                </ListItem>
                <ListItem>
                    <Term>"id"</Term>
                    " is stable across releases; a renamed path keeps its id."
                </ListItem>
            </List>
        }
    })
    .numbered("2.0")
    .summary("What `mod_schema` says about each entry.")
}

const COMMAND_ROWS: &[[&str; 3]] = &[
    [
        "`mod_hello`",
        "`{api, mod_id, version?, client?}`",
        "`HelloReply`",
    ],
    [
        "`mod_schema`",
        "`{offset?, limit?, prefix?, class?}`",
        "`SchemaReply`",
    ],
    [
        "`mod_apply`",
        "`{mod_id, version?, changeset}`",
        "`ApplyReply`",
    ],
    ["`mod_release`", "`{mod_id}`", "`{released, restored}`"],
    ["`mod_heartbeat`", "`{mod_id}`", "`{lease_s, known}`"],
    [
        "`mod_subscribe` (Paid)",
        "`{mod_id, paths, rate_hz?}`",
        "`{rate_hz, rejected}`",
    ],
    ["`mod_read` (Paid)", "`{paths}`", "`{values, rejected}`"],
    ["`mod_query`", "`{}`", "`QueryReply`"],
];

fn commands() -> DocSection {
    DocSection::new("commands", "Commands", || {
        view! { {table(["Command", "Payload", "Reply"], COMMAND_ROWS)} }
    })
    .numbered("3.0")
    .summary("Eight commands. Every one is idempotent.")
}

fn hello() -> DocSection {
    DocSection::new("mod-hello", "mod_hello", || {
        view! {
            <CodeBlock
                language="json"
                title="mod_hello"
                code=r#"→ {"api":1,"mod_id":"com.example.a","version":"1.0.0","client":"infinity-mod-sdk-ts/0.1.0"}
← {"api":1,"api_minor":0,"module":"dc10","variant":"DC-10-30","host":"ready","paid":false,
   "schema_rev":3,"entries":61,"modded":false}"#
            />
            <P>
                {rich(
                    "Answered even before an aircraft is loaded. Not required before other commands, but send it first to check the API. `host` is `ready`, `not_ready` (no aircraft loaded), `locked` (the aircraft is not verified for this user; nothing is applied) or `guest` (a Shared Cockpit guest seat). `schema_rev` moves whenever the registry changes (a new variant was loaded): re-read `mod_schema` when it does.",
                )}
            </P>
        }
    })
    .numbered("3.1")
    .summary("Which module answered, its API, and the host's state.")
}

fn schema() -> DocSection {
    DocSection::new("mod-schema", "mod_schema", || {
        view! {
            <P>
                {rich(
                    "Pages of at most 200 entries; `limit: 0` means the most. Filter by `prefix` and/or `class`. Reply: `{schema_rev, total, offset, entries: [Entry]}`. Fault paths are not enumerated in the schema.",
                )}
            </P>
            <CodeBlock
                language="json"
                title="every hydraulic param"
                code=r#"→ {"offset":0,"limit":0,"prefix":"hydraulics.","class":"param"}
← {"schema_rev":3,"total":15,"offset":0,"entries":[ … ]}"#
            />
        }
    })
    .numbered("3.2")
    .summary("The registry, a page at a time.")
}

const PROBLEM_ROWS: &[[&str; 2]] = &[
    [
        "`UNKNOWN_PATH`",
        "No such entry in this module (or an unknown fault)",
    ],
    ["`OUT_OF_RANGE`", "Outside `[min, max]`"],
    ["`NOT_FINITE`", "NaN or infinite"],
    ["`WRONG_KIND`", "A number for a boolean, …"],
    ["`BAD_TABLE`", "Empty, too long, or `x` not increasing"],
    [
        "`READ_ONLY`",
        "Not writable, or under the wrong section (a param under `inputs`)",
    ],
    [
        "`CONFLICT`",
        "Another mod (`holder`) holds this entry. Never last-writer-wins",
    ],
    ["`CLASS_UNAVAILABLE`", "A class this module does not offer"],
    [
        "`INVALID`",
        "The values together break an invariant (a pump's compensator cut-in less than 50 psi under its setpoint)",
    ],
    [
        "`UNENTITLED`",
        "Reserved in the SDKs' problem codes for a path that needs Paid",
    ],
];

fn apply() -> DocSection {
    DocSection::new("mod-apply", "mod_apply", || {
        view! {
            <P>
                {rich(
                    "A mod's COMPLETE wanted state, never a delta. Anything the mod held and does not name now is released.",
                )}
            </P>
            <CodeBlock
                language="json"
                title="mod_apply"
                code=r#"→ {"mod_id":"com.example.a","version":"1.0.0","changeset":{
     "params":{"hydraulics.sys.1.edp.max_flow_gpm":48.0},
     "inputs":{"controls.lighting.dome":true},
     "faults":["hydraulics.res.1.leak"]}}
← {"accepted":true,"seq":4,"rejected":[],"withheld":["hydraulics.res.1.leak"],
   "pending_rebuild":["hydraulics.sys.1.edp.max_flow_gpm"]}"#
            />
            <List>
                <ListItem>
                    <Term>"Accepted, not done."</Term>
                    " An accepted changeset lands at the next tick boundary."
                </ListItem>
                <ListItem>
                    <Term>"All or nothing."</Term>
                    " "
                    {rich(
                        "If any path is `rejected`, `accepted` is `false` and nothing of the changeset is taken; the mod's previous state stands. Each rejection is `{path, code, detail, holder?}`.",
                    )}
                </ListItem>
                <ListItem>
                    <Term>"withheld"</Term>
                    " "
                    {rich(
                        "paths need Paid and it is not verified, or are inputs during a Shared Cockpit session. They do not refuse the changeset: they are kept, and land when the condition clears. A withheld fault that is already active stays active; removing faults is always allowed.",
                    )}
                </ListItem>
                <ListItem>
                    <Term>"Idempotent."</Term>
                    " "
                    {rich(
                        "Re-sending an unchanged changeset is a no-op that also renews the lease. Send it again whenever a `mod_status` arrives.",
                    )}
                </ListItem>
            </List>
            {table(["Problem code", "Meaning"], PROBLEM_ROWS)}
        }
    })
    .numbered("3.3")
    .summary("The mod's whole wanted state: all accepted, or none of it.")
}

fn release() -> DocSection {
    DocSection::new("mod-release", "mod_release", || {
        view! {
            <P>
                {rich(
                    "Drops everything the mod holds and puts each entry back to the aircraft's own value exactly. Releasing an unknown mod is not an error (`released: false`). `restored` counts the params and inputs given back.",
                )}
            </P>
        }
    })
    .numbered("3.4")
    .summary("Everything back to the aircraft's own values.")
}

fn leases() -> DocSection {
    DocSection::new("leases", "Leases: mod_heartbeat", || {
        view! {
            <P>
                {rich(
                    "Inputs are leased: they last 2 s of unpaused simulation after the mod's last `mod_heartbeat` or `mod_apply`, then the controls go back to the cockpit. A crashed mod therefore stops affecting the aircraft by itself, and pausing the sim does not strip a mod. Params and faults are not leased.",
                )}
            </P>
            <P>
                {rich(
                    "`known: false` means the aircraft holds nothing for this mod: re-send `mod_apply`. The SDKs heartbeat once a second while they hold a changeset, and do that re-send for you.",
                )}
            </P>
            <Callout tone=Tone::Warning icon=icons::TRIANGLE_ALERT title="After a lease expires">
                {rich(
                    "When a lease runs out the aircraft drops that mod's inputs and pushes `mod_status` with reason `lease_expired`, but it still knows the mod (its params stand), so a later heartbeat answers `known: true`. A mod that holds inputs should apply its changeset again when it sees `lease_expired`.",
                )}
            </Callout>
        }
    })
    .numbered("3.5")
    .summary("Inputs let go 2 s after the last heartbeat.")
}

fn reads() -> DocSection {
    DocSection::new("reads", "mod_subscribe, mod_read (Paid)", || {
        view! {
            <P>
                {rich(
                    "Read `read`-class entries. `mod_read` answers once. `mod_subscribe` replaces this mod's subscription (an empty `paths` unsubscribes) and pushes `mod_values` at `rate_hz`, at most 4 Hz; the reply says the rate actually served. Paths that are unknown or not reads come back in `rejected`.",
                )}
            </P>
            <P>
                {rich(
                    "Without Paid both are refused `UNENTITLED`, and a live subscription stops when Paid is lost.",
                )}
            </P>
        }
    })
    .numbered("3.6")
    .summary("Live values, once or pushed up to 4 Hz.")
}

fn query() -> DocSection {
    DocSection::new("mod-query", "mod_query", || {
        view! {
            <CodeBlock
                language="json"
                title="QueryReply"
                code=r#"{"host":"ready","paid":false,"modded":true,"pending_rebuild":true,
 "mods":[{"mod_id":"com.example.a","version":"1.0.0","seq":4,
          "params":1,"inputs":1,"faults":0,"subscribed":0,"lease_s":1.6}]}"#
            />
            <P>
                {rich(
                    "Every mod the aircraft holds, including mods loaded by other clients. Here `pending_rebuild` is a boolean (whether any `rebuild` param is waiting); `lease_s` is present for mods holding inputs.",
                )}
            </P>
        }
    })
    .numbered("3.7")
    .summary("Every mod the aircraft holds, from any client.")
}

const ERROR_ROWS: &[[&str; 3]] = &[
    ["`BUSY`", "The aircraft was mid-frame", "Retry now"],
    [
        "`BAD_REQUEST`",
        "The payload is not the command's shape",
        "Fix the client",
    ],
    [
        "`UNKNOWN_COMMAND`",
        "No such command (an older aircraft)",
        "Check `api_minor`",
    ],
    [
        "`API_MISMATCH`",
        "`mod_hello.api` is another major",
        "Upgrade the SDK",
    ],
    [
        "`BAD_MOD_ID`",
        "The mod id is outside the grammar",
        "Fix the id",
    ],
    [
        "`TOO_MANY`",
        "More mods than the aircraft holds, or more paths than one command may carry",
        "Split",
    ],
    [
        "`NOT_READY`",
        "No aircraft loaded yet",
        "Retry after `mod_status`",
    ],
    [
        "`LOCKED`",
        "The aircraft is not verified for this user; nothing is applied",
        "Wait for `mod_status` (`verdict`)",
    ],
    [
        "`UNENTITLED`",
        "The command needs Paid (reads, subscriptions)",
        "Grey it out",
    ],
    [
        "`GUEST`",
        "A Shared Cockpit guest; the session's mods are the host seat's",
        "Nothing",
    ],
    ["`INTERNAL`", "Anything else", "Report it"],
];

fn errors() -> DocSection {
    DocSection::new("errors", "Errors", || {
        view! {
            <P>
                {rich(
                    "A refused command carries `error` = `CODE: detail`. The code is the contract; the detail is prose and may change.",
                )}
            </P>
            {table(["Code", "Meaning", "Client action"], ERROR_ROWS)}
            <P>
                {rich(
                    "A relay between you and the aircraft may add its own codes (`WASM_TIMEOUT`, `COMMBUS_NOT_BOUND`). Treat any code you do not know as \"no answer\". Per-path problems are listed under `mod_apply` (3.3).",
                )}
            </P>
        }
    })
    .numbered("4.0")
    .summary("`CODE: detail`. Match on the code.")
}

fn events() -> DocSection {
    DocSection::new("events", "Events", || {
        view! {
            {table(
                ["Event", "Data"],
                &[
                    [
                        "`mod_values`",
                        "`{mod_id, seq, values: {path: value}}`: one subscription's tick",
                    ],
                    [
                        "`mod_status`",
                        "`{reason, host, paid, schema_rev, modded, mods: [mod_id]}`",
                    ],
                ],
            )}
            {table(
                ["reason", "When"],
                &[
                    [
                        "`adopted`",
                        "A new aircraft was loaded. The aircraft re-applies every mod's last accepted state by itself",
                    ],
                    ["`rebuilt`", "The aircraft was rebuilt for pending `rebuild` params"],
                    ["`verdict`", "Paid, or the aircraft's verification, changed"],
                    ["`lease_expired`", "A mod's input lease ran out and its inputs were dropped"],
                    ["`share`", "A Shared Cockpit session started, ended or changed seat"],
                ],
            )}
            <P>
                {rich(
                    "Every listener sees every mod's `mod_values`; keep only your own `mod_id`. The SDKs re-send the last changeset by themselves on `adopted`, `rebuilt` and `verdict`.",
                )}
            </P>
        }
    })
    .numbered("5.0")
    .summary("`mod_values` for subscriptions, `mod_status` when the host changes.")
}

const LIMIT_ROWS: &[[&str; 2]] = &[
    ["Mods held at once", "32"],
    ["Entries in one changeset", "512"],
    ["Paths in one subscribe / read", "64"],
    ["Entries in one schema page", "200"],
    ["Points in one table", "64"],
    ["Registry path length", "128 bytes"],
    ["Mod id length", "64 bytes"],
    ["Subscription rate", "4 Hz"],
    ["Input lease", "2 s"],
    ["Live param change", "Once per second per entry"],
    ["Request timeout (client side)", "3 s"],
];

fn limits() -> DocSection {
    DocSection::new("limits", "Limits", || {
        view! { {table(["Limit", "Value"], LIMIT_ROWS)} }
    })
    .numbered("6.0")
    .summary("What one aircraft and one command will carry.")
}

fn shared_cockpit() -> DocSection {
    DocSection::new("shared-cockpit", "Shared Cockpit", || {
        view! {
            <List>
                <ListItem>
                    <Term>"The host seat's mods are the session's mods."</Term>
                    " Every seat applies the host's applied params and faults under its own permissions."
                </ListItem>
                <ListItem>
                    <Term>"Guests are answered GUEST."</Term>
                    {rich(
                        " A guest seat's own `mod_apply` is refused `GUEST` for the length of the session; nothing is taken.",
                    )}
                </ListItem>
                <ListItem>
                    <Term>"Inputs are held during a session."</Term>
                    {rich(
                        " In API 1.0 a mod's inputs are `withheld` while a session is running, and `rebuild` params wait for the next flight load rather than an in-session rebuild.",
                    )}
                </ListItem>
                <ListItem>
                    <Term>"Disclosed."</Term>
                    " Every seat publishes which mods are active, so the crew can see a modded aircraft."
                </ListItem>
            </List>
        }
    })
    .numbered("7.0")
    .summary("One mod set per session: the host seat's.")
}

fn versioning() -> DocSection {
    DocSection::new("versioning", "Versioning", || {
        view! {
            <P>
                {rich(
                    "`api` (major) changes only for a break; `api_minor` is additive (a command, an optional field, a code). Clients ignore fields they do not know. Entry ids are stable across releases.",
                )}
            </P>
            <P>
                "The normative text of this protocol, and the conformance vectors every SDK runs, are in the "
                {ext_link(REPO_SDK, "infinity-mod-sdk")}
                " repository. See also "
                {doc_link("mod-rules", "Rules & good citizenship")}
                "."
            </P>
        }
    })
    .numbered("8.0")
    .summary("Additive minors, breaking majors, stable ids.")
}
