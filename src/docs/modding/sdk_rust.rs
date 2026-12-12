use infinity_ui::prelude::*;

use crate::docs::prose::Term;

use super::{
    CATEGORY, EXAMPLE_RUST_NATIVE, EXAMPLE_RUST_WASM, EXAMPLES, SCOPE, ext_link, rich, table,
};

pub fn doc() -> Doc {
    Doc::new("mod-sdk-rust", "Rust SDK", "SDK · infinity-mod-sdk", CATEGORY)
        .scope(SCOPE)
        .tagline(
            "`infinity-mod-sdk`: a sans-IO request/reply client, a changeset builder, and an MSFS CommBus transport for a mod's own WASM module, built on infinity-rs.",
        )
        .tags(["Rust", "WASM", "infinity-rs", "Sans-IO"])
        .section(install())
        .section(module())
        .section(tick())
        .section(api())
        .section(errors())
        .section(native())
        .section(examples())
}

fn install() -> DocSection {
    DocSection::new("install", "Install", || {
        view! {
            <CodeBlock
                language="toml"
                title="Cargo.toml"
                code=r#"[lib]
crate-type = ["cdylib"]

[dependencies]
infinity-mod-sdk = { version = "0.1", features = ["msfs"] }
infinity-rs = { version = "0.2.9", default-features = false, features = ["wasm"] }"#
            />
            {table(
                ["Feature", "What it adds"],
                &[
                    [
                        "`msfs`",
                        "`msfs::MsfsTransport`: CommBus through infinity-rs. wasm32 only; on a native target it compiles to nothing.",
                    ],
                    [
                        "`manifest`",
                        "Re-exports the `mod.toml` reader as `infinity_mod_sdk::protocol::manifest`.",
                    ],
                ],
            )}
            <P>
                {rich(
                    "Build for `wasm32-wasip1` with the MSFS 2024 SDK, as for any infinity-rs module. The example's `.cargo/config.toml` passes the linker flags an MSFS module needs (`--import-undefined`, `--export-table`, `--export=malloc`, `--export=free`).",
                )}
            </P>
        }
    })
    .numbered("1.0")
    .summary("One crate, one feature for the sim's transport.")
}

fn module() -> DocSection {
    DocSection::new("module", "A mod as a WASM system", || {
        view! {
            <CodeBlock
                language="rust"
                title="examples/rust-wasm-mod/src/lib.rs"
                code=r#"use infinity_mod_sdk::msfs::MsfsTransport;
use infinity_mod_sdk::{
    ApplyReply, ChangesetBuilder, ClientError, Event, HelloReply, HostState, ModClient,
};
use infinity_rs::prelude::*;

const MOD_ID: &str = "com.example.rust-wasm-mod";

pub struct ExampleMod {
    /// `None` until `init` (the CommBus listener must be registered from a
    /// host callback, not at load) and after `kill`.
    client: Option<ModClient>,
}

impl ExampleMod {
    fn new() -> Self {
        Self { client: None }
    }
}

impl System for ExampleMod {
    fn init(&mut self, _ctx: &Context, _install: &SystemInstall) -> bool {
        let client = MsfsTransport::new()
            .map_err(ClientError::from)
            .and_then(|t| ModClient::new(MOD_ID, env!("CARGO_PKG_VERSION"), t));
        match client {
            Ok(mut client) => {
                client.hello(on_hello);
                self.client = Some(client);
            }
            Err(e) => println!("[{MOD_ID}] no client: {e}"),
        }
        true
    }

    fn update(&mut self, _ctx: &Context, dt: f32) -> bool {
        if let Some(client) = &mut self.client {
            for event in client.tick(f64::from(dt)) {
                match event {
                    Event::Status(s) => println!("[{MOD_ID}] status {:?}, paid {}", s.reason, s.paid),
                    Event::Values(v) => println!("[{MOD_ID}] values {:?}", v.values),
                    Event::Other { name, .. } => println!("[{MOD_ID}] unknown event {name}"),
                }
            }
        }
        true
    }

    fn kill(&mut self, _ctx: &Context) -> bool {
        if let Some(client) = &mut self.client {
            // Fire and forget: if the release is lost, the lease drops inputs within 2 s.
            client.release(|_, _| {});
        }
        self.client = None;
        true
    }
}

fn on_hello(client: &mut ModClient, reply: Result<HelloReply, ClientError>) {
    match reply {
        Ok(hello) if hello.host == HostState::Ready => {
            let changeset = ChangesetBuilder::new()
                .param("hydraulics.sys.1.edp.max_flow_gpm", 48.0)
                .build();
            match changeset {
                Ok(cs) => client.apply(cs, on_apply),
                Err(e) => println!("[{MOD_ID}] {e}"),
            }
        }
        // Not ready yet: the `mod_status` that follows a change is the cue to try again.
        Ok(hello) => println!("[{MOD_ID}] host {:?}", hello.host),
        Err(e) => println!("[{MOD_ID}] hello: {e}"),
    }
}

fn on_apply(_client: &mut ModClient, reply: Result<ApplyReply, ClientError>) {
    match reply {
        Ok(r) if r.accepted => println!("[{MOD_ID}] applied; waiting for rebuild: {:?}", r.pending_rebuild),
        Ok(r) => {
            for p in r.rejected {
                println!("[{MOD_ID}] rejected {} {:?} {}", p.path, p.code, p.detail);
            }
        }
        Err(e) => println!("[{MOD_ID}] apply: {e}"),
    }
}

infinity_rs::export_system!(name = example_mod, state = ExampleMod, ctor = ExampleMod::new());"#
            />
            <P>
                {rich(
                    "A system module runs when an aircraft's `systems.cfg` lists it; how your module is loaded alongside the aircraft is your package's decision. Whatever loads it, the client only needs `tick` to be called regularly.",
                )}
            </P>
        }
    })
    .numbered("2.0")
    .summary("init: transport, client, hello. update: tick. kill: release.")
}

fn tick() -> DocSection {
    DocSection::new("tick", "The tick pattern", || {
        view! {
            <List>
                <ListItem>
                    <Term>"Own the client by value."</Term>
                    {rich(
                        " `MsfsTransport`'s CommBus callback never touches the client: it only queues the text, and `tick` drains the queue on your own update. A reply can arrive while the client is still inside the `send` that made the request, so a callback that borrowed the client would panic (trapping the whole module) or drop the reply. Your module needs no `Rc<RefCell<…>>`.",
                    )}
                </ListItem>
                <ListItem>
                    <Term>"Call tick once a frame"</Term>
                    {rich(
                        " with the frame's `dt` in seconds. It delivers replies to their callbacks, times out requests after 3 s, sends the heartbeat every 1 s while a changeset is held, and returns the pushed events. A NaN, infinite or negative `dt` counts as zero.",
                    )}
                </ListItem>
                <ListItem>
                    <Term>"Callbacks get the client."</Term>
                    {rich(
                        " Each command takes a completion callback that runs exactly once (typed reply, refusal, or `Timeout`) and receives `&mut ModClient`, so `hello` → `schema` → `apply` chains without holding the client elsewhere.",
                    )}
                </ListItem>
                <ListItem>
                    <Term>"Re-apply is automatic."</Term>
                    {rich(
                        " On `mod_status` with reason `adopted`, `rebuilt` or `verdict`, or a heartbeat answered `known: false`, the client re-sends its last changeset (`set_auto_reapply(false)` turns that off). A mod that never got as far as applying should `hello` again on the next `Event::Status`.",
                    )}
                </ListItem>
            </List>
            <Callout tone=Tone::Warning icon=icons::TRIANGLE_ALERT title="One callback signature">
                {rich(
                    "MSFS traps any WASM `call_indirect` whose function type index is 256 or more, and every distinct `dyn` signature adds function types. The client stores exactly one callback signature internally whatever the command. If your mod adds its own `dyn` callbacks, keep the same discipline.",
                )}
            </Callout>
        }
    })
    .numbered("3.0")
    .summary("The transport queues, `tick` drains. Nothing re-enters the client.")
}

const API_ROWS: &[[&str; 2]] = &[
    [
        "`ModClient::new(mod_id, version, transport)`",
        "`Result<ModClient, ClientError>`; `InvalidModId` outside the grammar",
    ],
    ["`hello(cb)`", "`mod_hello` → `HelloReply`"],
    [
        "`schema(SchemaRequest, cb)`",
        "`mod_schema` → `SchemaReply` (one page)",
    ],
    [
        "`apply(Changeset, cb)`",
        "`mod_apply` → `ApplyReply`; remembered, heartbeated, re-sent",
    ],
    [
        "`release(cb)`",
        "`mod_release` → `ReleaseReply`; stops heartbeat and re-apply",
    ],
    [
        "`heartbeat(cb)`",
        "`mod_heartbeat` → `HeartbeatReply` (automatic by default)",
    ],
    [
        "`subscribe(paths, rate_hz, cb)`",
        "`mod_subscribe` (Paid) → `SubscribeReply`; values arrive as `Event::Values`",
    ],
    ["`read(paths, cb)`", "`mod_read` (Paid) → `ReadReply`"],
    ["`query(cb)`", "`mod_query` → `QueryReply`"],
    [
        "`tick(dt_s) -> Vec<Event>`",
        "Drain the transport, time out, heartbeat; returns `Values`, `Status` or `Other`",
    ],
    [
        "`on_message(text) -> Option<Event>`",
        "Feed one response-event message yourself (transports that do not queue)",
    ],
    [
        "`set_timeout`, `set_auto_heartbeat`, `set_auto_reapply`",
        "Defaults: 3 s, `Some(1.0)`, on",
    ],
    [
        "`wanted()`, `pending_count()`, `mod_id()`, `version()`",
        "The last changeset applied (until release), requests in flight",
    ],
    [
        "`ChangesetBuilder::new().param(p, v).input(p, v).fault(p).build()`",
        "`Result<Changeset, ChangesetError>`: `BadPath`, `BadValue` or `TooMany`; the first problem wins",
    ],
    [
        "`ChangesetBuilder::from_changeset(cs)`",
        "Start from an existing changeset",
    ],
    [
        "`Value::Number`, `Value::Bool`, `Value::Table`",
        "`f64` and `bool` convert with `Into`; a table is `Vec<[f64; 2]>`",
    ],
    [
        "`Transport` trait",
        "`send(event, text)`, optional `receive()`. `MemoryTransport` for tests",
    ],
    [
        "`protocol`",
        "The wire types and constants, re-exported (`CALL_EVENT`, `RESPONSE_EVENT`, `validate_path`, …)",
    ],
];

fn api() -> DocSection {
    DocSection::new("api", "API summary", || {
        view! {
            {table(["Item", "What"], API_ROWS)}
            <CodeBlock
                language="rust"
                title="a changeset with every section"
                code=r#"use infinity_mod_sdk::{ChangesetBuilder, Value};

let changeset = ChangesetBuilder::new()
    .param("hydraulics.sys.1.edp.max_flow_gpm", 48.0)
    .param("hydraulics.sys.1.internal_leakage_gpm", 0.5)
    .input("controls.lighting.dome", true)       // leased: keep the heartbeat on
    .fault("hydraulics.res.1.leak")              // Paid: withheld without it
    .build()?;"#
            />
        }
    })
    .numbered("4.0")
    .summary("`ModClient`, `ChangesetBuilder`, `Transport`, and the wire types.")
}

fn errors() -> DocSection {
    DocSection::new("errors", "Errors", || {
        view! {
            {table(
                ["ClientError", "Meaning"],
                &[
                    [
                        "`Refused { code, message }`",
                        "The aircraft (or a relay) answered `ok: false`. `code` is `Some(ErrorCode)` for the API's codes, `None` for a relay's own, which means \"no answer\"",
                    ],
                    ["`Timeout`", "No reply within the timeout; retrying is always safe"],
                    ["`Decode(String)`", "The reply is not the command's shape"],
                    ["`Transport(TransportError)`", "The transport could not send"],
                    ["`InvalidModId(PathError)`", "From `ModClient::new`"],
                ],
            )}
            <P>
                {rich(
                    "`e.code()` gives the `ErrorCode`; `e.is_retryable()` is true for a timeout, a transport failure, `BUSY`, or a code that is not the API's. Every variant displays as `CODE: detail`, like the wire.",
                )}
            </P>
        }
    })
    .numbered("5.0")
    .summary("Match on `code()`, never on the message.")
}

fn native() -> DocSection {
    DocSection::new("native", "Native and tests", || {
        view! {
            <P>
                {rich(
                    "Without the `msfs` feature the crate builds anywhere. `MemoryTransport` records what the client sends and queues replies, and the `rust-native` example runs the whole conversation against a fake aircraft that answers every request, printing each message:",
                )}
            </P>
            <CommandLine command="cargo run -p rust-native-example" />
        }
    })
    .numbered("6.0")
    .summary("Run the protocol on a desktop with a fake aircraft.")
}

fn examples() -> DocSection {
    DocSection::new("examples", "Examples", || {
        view! {
            <List>
                <ListItem>
                    {ext_link(EXAMPLE_RUST_WASM, "examples/rust-wasm-mod")}
                    ": the WASM system above, with its Cargo and linker configuration."
                </ListItem>
                <ListItem>
                    {ext_link(EXAMPLE_RUST_NATIVE, "examples/rust-native")}
                    ": hello → schema → apply, a refused read and a release, against a fake aircraft."
                </ListItem>
                <ListItem>
                    {ext_link(EXAMPLES, "All examples")}
                    ", one folder per language."
                </ListItem>
            </List>
            <Callout tone=Tone::Info icon=icons::INFO title="Not yet run in the sim">
                "The WASM example compiles and links for wasm32-wasip1, but has not yet been run inside the simulator. Treat it as a starting point."
            </Callout>
        }
    })
    .numbered("7.0")
    .summary("Where the full sources live.")
}
