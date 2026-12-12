use infinity_ui::prelude::*;

use crate::docs::prose::Term;

use super::{CATEGORY, EXAMPLE_JS_PAGE, EXAMPLE_TS_PAGE, EXAMPLES, SCOPE, ext_link, rich, table};

pub fn doc() -> Doc {
    Doc::new(
        "mod-sdk-js",
        "TypeScript / JavaScript SDK",
        "SDK · @infinity-msfs/mod-sdk",
        CATEGORY,
    )
    .scope(SCOPE)
    .tagline(
        "`@infinity-msfs/mod-sdk`: a Promise-based client, a changeset builder and a CommBus transport for MSFS HTML/JS (Coherent GT) pages: EFB apps, instruments, toolbar panels. TypeScript types included; plain JavaScript imports the same ES modules.",
    )
    .tags(["TypeScript", "JavaScript", "Coherent GT", "Promises", "EFB"])
    .section(install())
    .section(page())
    .section(plain_js())
    .section(events())
    .section(api())
    .section(errors())
    .section(examples())
}

fn install() -> DocSection {
    DocSection::new("install", "Install", || {
        view! {
            <CommandLine command="pnpm add @infinity-msfs/mod-sdk" />
            <P>
                {rich(
                    "The package is ES modules, compiled to `dist/` with type declarations. A Coherent page cannot resolve a bare package name such as `@infinity-msfs/mod-sdk`, so either bundle your page (esbuild, rollup, vite, …) or copy the package's `dist/` folder beside your page and import it by path.",
                )}
            </P>
            <Callout tone=Tone::Warning icon=icons::TRIANGLE_ALERT title="Load CommBus.js first">
                {rich(
                    "`CoherentTransport` uses `RegisterCommBusListener` from the sim's CommBus service. Load `/JS/Services/CommBus.js` before your script (a `<script>` tag, or `Include.addScript(\"/JS/Services/CommBus.js\")`). Without it the transport falls back to `RegisterViewListener(\"JS_LISTENER_COMM_BUS\")`, and throws `COMMBUS_UNAVAILABLE` on a page that has neither.",
                )}
            </Callout>
        }
    })
    .numbered("1.0")
    .summary("One npm package. Bundle it, or ship its dist/ beside your page.")
}

fn page() -> DocSection {
    DocSection::new("page", "A mod as a Coherent page", || {
        view! {
            <CodeBlock
                language="ts"
                title="examples/ts-coherent-page/src/main.ts"
                code=r#"import {
  ChangesetBuilder,
  CoherentTransport,
  ModClient,
  ModError,
  type HelloReply,
} from "@infinity-msfs/mod-sdk";

const client = new ModClient({
  modId: "com.example.ts-coherent-page",
  version: "1.0.0",
  transport: new CoherentTransport(),
});

const changeset = new ChangesetBuilder()
  .param("hydraulics.sys.1.edp.max_flow_gpm", 48)
  // An input is HELD while the client heartbeats (it does, by default)
  // and let go 2 s after the page goes away.
  .input("controls.lighting.dome", true)
  .build();

function show(text: string): void {
  const el = document.getElementById("mod-status");
  if (el) el.textContent = text;
}

async function start(): Promise<void> {
  let hello: HelloReply;
  try {
    hello = await client.hello();
  } catch (e) {
    show(`no aircraft answered: ${(e as Error).message}`);
    return;
  }
  if (hello.host !== "ready") {
    // Not loaded yet, or not verified: the next mod_status says when.
    show(`aircraft ${hello.host}`);
    return;
  }
  const reply = await client.apply(changeset);
  if (!reply.accepted) {
    show(reply.rejected.map((p) => `${p.path}: ${p.code} ${p.detail}`).join("\n"));
    return;
  }
  show(
    reply.pending_rebuild.length > 0
      ? `applied; ${reply.pending_rebuild.length} param(s) at the next rebuild`
      : "applied",
  );

  // Paid: live values. Without Paid this is refused UNENTITLED.
  try {
    await client.subscribe(["hydraulics.sys.1.pressure_psi", "hydraulics.sys.2.pressure_psi"], 2);
  } catch (e) {
    if (e instanceof ModError && e.code === "UNENTITLED") show("readout needs the Paid features");
  }
}

client.on("values", (v) => {
  show(Object.entries(v.values).map(([path, value]) => `${path} = ${value}`).join("\n"));
});
client.on("status", (s) => {
  // The client re-applies by itself on a new aircraft or verdict; a page
  // that never got as far as applying starts again here.
  if (s.host === "ready" && client.wanted === null) void start();
});

window.addEventListener("unload", () => {
  void client.release().finally(() => client.dispose());
});

void start();"#
            />
        }
    })
    .numbered("2.0")
    .summary("hello → apply → subscribe, start again on status, release on unload.")
}

fn plain_js() -> DocSection {
    DocSection::new("plain-js", "Plain JavaScript, no build step", || {
        view! {
            <CodeBlock
                language="html"
                title="examples/js-coherent-page/index.html"
                code=r#"<!DOCTYPE html>
<html>
  <head>
    <meta charset="utf-8" />
    <script src="/JS/Services/CommBus.js"></script>
    <script type="module" src="./mod.js"></script>
  </head>
  <body>
    <pre id="mod-status">waiting for the aircraft…</pre>
  </body>
</html>"#
            />
            <CodeBlock
                language="js"
                title="examples/js-coherent-page/mod.js"
                code=r#"// The SDK's built dist/ folder, copied beside this file as mod-sdk/.
import { ChangesetBuilder, CoherentTransport, ModClient, ModError } from "./mod-sdk/index.js";

const client = new ModClient({
  modId: "com.example.js-coherent-page",
  version: "1.0.0",
  transport: new CoherentTransport(),
});

const changeset = new ChangesetBuilder()
  .param("hydraulics.sys.1.edp.max_flow_gpm", 48)
  .build();

function show(text) {
  const el = document.getElementById("mod-status");
  if (el) el.textContent = text;
}

async function start() {
  try {
    const hello = await client.hello();
    if (hello.host !== "ready") return show(`aircraft ${hello.host}`);
    const reply = await client.apply(changeset);
    show(reply.accepted ? "applied" : reply.rejected.map((p) => `${p.path}: ${p.code}`).join("\n"));
  } catch (e) {
    // ModError: e.kind ("refused", "timeout", …) and e.code ("LOCKED", …).
    show(e instanceof ModError ? `${e.kind} ${e.code ?? ""}: ${e.message}` : String(e));
  }
}

client.on("status", (s) => {
  if (s.host === "ready" && client.wanted === null) start();
});
window.addEventListener("unload", () => {
  client.release().finally(() => client.dispose());
});

start();"#
            />
        }
    })
    .numbered("2.1")
    .summary("The same page in plain JS, importing the SDK by path.")
}

fn events() -> DocSection {
    DocSection::new("events", "The event loop", || {
        view! {
            <List>
                <ListItem>
                    <Term>"No tick to call."</Term>
                    {rich(
                        " The JS client runs on the page's own timers: each request has a 3 s `setTimeout`, and while a changeset is held a `setInterval` heartbeats every 1 s.",
                    )}
                </ListItem>
                <ListItem>
                    <Term>"Events."</Term>
                    {rich(
                        " `client.on(\"status\", …)` for `mod_status`, `client.on(\"values\", …)` for this mod's subscription (other mods' values are dropped), `client.on(\"event\", …)` for every pushed event raw. `on` returns a function that stops listening; `off` does the same.",
                    )}
                </ListItem>
                <ListItem>
                    <Term>"Automatic re-apply."</Term>
                    {rich(
                        " On `mod_status` with reason `adopted`, `rebuilt` or `verdict`, or a heartbeat answered `known: false`, the client re-sends its last changeset. A page that never got as far as applying should call its start function again on `status`.",
                    )}
                </ListItem>
                <ListItem>
                    <Term>"Leaving."</Term>
                    {rich(
                        " `dispose()` rejects pending requests, stops the heartbeat and detaches from the transport, but releases nothing on the aircraft: `await client.release()` first. Inputs let go by themselves 2 s after the last heartbeat.",
                    )}
                </ListItem>
            </List>
        }
    })
    .numbered("3.0")
    .summary("Timers, `on`/`off`, automatic re-apply, release then dispose.")
}

const API_ROWS: &[[&str; 2]] = &[
    [
        "`new ModClient({modId, version?, transport, timeoutMs?, heartbeatMs?, autoReapply?})`",
        "Throws `ModError` (`kind: \"bad_mod_id\"`) outside the grammar. Defaults: 3000 ms, 1000 ms (`0` or `null` turns it off), `true`",
    ],
    ["`hello()`", "`Promise<HelloReply>`"],
    [
        "`schema(request?)`",
        "`Promise<SchemaReply>`; `{offset?, limit?, prefix?, class?}`",
    ],
    [
        "`apply(changeset)`",
        "`Promise<ApplyReply>`; remembered, heartbeated, re-sent",
    ],
    [
        "`release()`",
        "`Promise<ReleaseReply>`; stops the heartbeat and re-apply",
    ],
    [
        "`heartbeat()`",
        "`Promise<HeartbeatReply>` (automatic by default)",
    ],
    [
        "`subscribe(paths, rateHz = 1)`",
        "Paid. `Promise<SubscribeReply>`; values as `values` events",
    ],
    ["`read(paths)`", "Paid. `Promise<ReadReply>`"],
    ["`query()`", "`Promise<QueryReply>`"],
    [
        "`on(name, handler)`, `off(name, handler)`",
        "`status`, `values`, `event`",
    ],
    [
        "`wanted`, `pendingCount`, `dispose()`",
        "Last changeset applied; requests in flight; stop",
    ],
    [
        "`new ChangesetBuilder().param(p, v).input(p, v).fault(p).build()`",
        "Throws `ChangesetError` (`code`: `BAD_PATH`, `BAD_VALUE`, `TOO_MANY`). `ChangesetBuilder.from(changeset)` starts from one",
    ],
    ["`Value`", "`number | boolean | Array<[number, number]>`"],
    [
        "`new CoherentTransport({listener?, bindRetryMs?})`",
        "CommBus from a Coherent page; `isBound`, `dispose()`",
    ],
    [
        "`LoopbackTransport`",
        "For tests: a responder function plays the aircraft; `sent`, `deliver`, `takeSent`",
    ],
    [
        "Protocol exports",
        "`CALL_EVENT`, `RESPONSE_EVENT`, `LIMITS`, `validatePath`, `validateModId`, `parseErrorCode`, every wire type",
    ],
];

fn api() -> DocSection {
    DocSection::new("api", "API summary", || {
        view! { {table(["Item", "What"], API_ROWS)} }
    })
    .numbered("4.0")
    .summary("`ModClient`, `ChangesetBuilder`, two transports, the wire types.")
}

fn errors() -> DocSection {
    DocSection::new("errors", "Errors", || {
        view! {
            <P>
                {rich(
                    "Every command resolves with its reply or rejects with a `ModError`. `kind` is `refused`, `timeout`, `decode`, `transport`, `disposed` or `bad_mod_id`. For `refused`, `code` is the API's error code, or `null` for a relay's own code, which means \"no answer\". `retryable` is true for a timeout, a transport failure, `BUSY`, or a code that is not the API's. `message` is always `CODE: detail`: match on `code`.",
                )}
            </P>
            <CodeBlock
                language="ts"
                title="refusals"
                code=r#"try {
  await client.read(["hydraulics.sys.1.pressure_psi"]);
} catch (e) {
  if (e instanceof ModError && e.code === "UNENTITLED") {
    // needs the Paid features: grey the readout out
  } else if (e instanceof ModError && e.retryable) {
    // try again
  }
}"#
            />
        }
    })
    .numbered("5.0")
    .summary("`ModError` with a `kind` and a `code`.")
}

fn examples() -> DocSection {
    DocSection::new("examples", "Examples", || {
        view! {
            <List>
                <ListItem>
                    {ext_link(EXAMPLE_TS_PAGE, "examples/ts-coherent-page")}
                    ": the TypeScript page above."
                </ListItem>
                <ListItem>
                    {ext_link(EXAMPLE_JS_PAGE, "examples/js-coherent-page")}
                    ": the plain JavaScript page, no build step."
                </ListItem>
                <ListItem>{ext_link(EXAMPLES, "All examples")} ", one folder per language."</ListItem>
            </List>
            <Callout tone=Tone::Info icon=icons::INFO title="Not yet run in the sim">
                "The page examples have not yet been run inside the simulator. Treat them as a starting point."
            </Callout>
        }
    })
    .numbered("6.0")
    .summary("Where the full sources live.")
}
