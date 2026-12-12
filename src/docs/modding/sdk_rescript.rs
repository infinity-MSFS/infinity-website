use infinity_ui::prelude::*;

use crate::docs::prose::Term;

use super::{CATEGORY, EXAMPLE_RESCRIPT_PAGE, EXAMPLES, SCOPE, doc_link, ext_link, rich, table};

pub fn doc() -> Doc {
    Doc::new(
        "mod-sdk-rescript",
        "ReScript SDK",
        "SDK · @infinity-msfs/rescript-mod-sdk",
        CATEGORY,
    )
    .scope(SCOPE)
    .tagline(
        "`@infinity-msfs/rescript-mod-sdk`: typed bindings over the JavaScript SDK. The JS package does the work; this module types it, and adds an immutable changeset builder whose `build` returns a `result` instead of throwing.",
    )
    .tags(["ReScript", "Coherent GT", "Bindings", "ModSdk"])
    .section(install())
    .section(page())
    .section(shape())
    .section(api())
    .section(examples())
}

fn install() -> DocSection {
    DocSection::new("install", "Install", || {
        view! {
            <CommandLine command="pnpm add @infinity-msfs/rescript-mod-sdk @infinity-msfs/mod-sdk @rescript/core" />
            <CodeBlock
                language="json"
                title="rescript.json"
                code=r#"{
  "bs-dependencies": ["@rescript/core", "@infinity-msfs/rescript-mod-sdk"],
  "bsc-flags": ["-open RescriptCore"]
}"#
            />
            <P>
                {rich(
                    "Needs ReScript 11.1 or later. Everything is in one module, `ModSdk`. As with the JS SDK, bundle the compiled output for the sim (a Coherent page cannot resolve a bare package name) and load `/JS/Services/CommBus.js` first.",
                )}
            </P>
        }
    })
    .numbered("1.0")
    .summary("The bindings, the JS SDK they bind, and @rescript/core.")
}

fn page() -> DocSection {
    DocSection::new("page", "A mod as a Coherent page", || {
        view! {
            <CodeBlock
                language="rescript"
                title="examples/rescript-coherent-page/src/Main.res"
                code=r#"open ModSdk

@val @scope("document") @return(nullable)
external getElementById: string => option<{..}> = "getElementById"

let show = (text: string) =>
  switch getElementById("mod-status") {
  | Some(el) => el["textContent"] = text
  | None => ()
  }

let changeset =
  Changeset.make()
  ->Changeset.param("hydraulics.sys.1.edp.max_flow_gpm", Number(48.))
  ->Changeset.build

let start = async (client: Client.t) =>
  switch changeset {
  | Error(e) => show(e)
  | Ok(cs) =>
    try {
      let hello = await client->Client.hello
      if hello.host != #ready {
        // Not loaded yet, or not verified: the next mod_status says when.
        show("aircraft not ready")
      } else {
        let reply = await client->Client.apply(cs)
        if reply.accepted {
          show("applied")
        } else {
          reply.rejected
          ->Array.map(p => p.path ++ ": " ++ (p.code :> string))
          ->Array.join("\n")
          ->show
        }
      }
    } catch {
    | exn =>
      switch ModError.fromExn(exn) {
      | Some(e) => show(e->ModError.message)
      | None => show("unexpected error")
      }
    }
  }

switch CoherentTransport.make() {
| Error(e) => show(e)
| Ok(transport) =>
  switch Client.make({
    modId: "com.example.rescript-coherent-page",
    version: "1.0.0",
    transport: transport->CoherentTransport.asTransport,
  }) {
  | Error(e) => show(e->ModError.message)
  | Ok(client) =>
    let _stop = client->Client.onStatus(s =>
      // The client re-applies by itself on a new aircraft or verdict; a
      // page that never got as far as applying starts again here.
      if s.host == #ready && client->Client.wanted->Option.isNone {
        client->start->ignore
      }
    )
    client->start->ignore
  }
}"#
            />
        }
    })
    .numbered("2.0")
    .summary("Make the transport and the client, hello, apply, start again on status.")
}

fn shape() -> DocSection {
    DocSection::new("shape", "How the bindings are shaped", || {
        view! {
            <List>
                <ListItem>
                    <Term>"Wire names kept."</Term>
                    {rich(
                        " Reply records keep the wire's own field names (`api_minor`, `pending_rebuild`), so a reply is the JS object itself, with no conversion.",
                    )}
                </ListItem>
                <ListItem>
                    <Term>"Polymorphic variants."</Term>
                    {rich(
                        " Enumerated wire strings are polymorphic variants that compile to exactly those strings: `#ready`, `#not_ready`, `#locked`, `#guest`; `#adopted`, `#rebuilt`, `#verdict`, `#lease_expired`, `#share`; error codes such as `#UNENTITLED`.",
                    )}
                </ListItem>
                <ListItem>
                    <Term>"Values are unboxed."</Term>
                    {rich(
                        " `value` is `Number(float) | Bool(bool) | Table(array<(float, float)>)`, and on the wire it is the bare JSON value.",
                    )}
                </ListItem>
                <ListItem>
                    <Term>"Results, not exceptions, where it can."</Term>
                    {rich(
                        " `CoherentTransport.make` and `Client.make` return `result`; `Changeset.build` returns `result<changeset, string>` with the first `CODE: detail`. Commands are promises that reject; turn the exception back into a `ModError.t` with `ModError.fromExn`.",
                    )}
                </ListItem>
                <ListItem>
                    <Term>"Same client."</Term>
                    " Timers, heartbeat, automatic re-apply and timeouts all come from the JS SDK. See "
                    {doc_link("mod-sdk-js", "TypeScript / JavaScript")}
                    " for its behaviour."
                </ListItem>
            </List>
        }
    })
    .numbered("3.0")
    .summary("Wire names, polymorphic variants, results.")
}

const API_ROWS: &[[&str; 2]] = &[
    [
        "`CoherentTransport.make(~bindRetryMs=?, ())`",
        "`result<CoherentTransport.t, string>`; `->CoherentTransport.asTransport` for the client",
    ],
    [
        "`Client.make({modId, version?, transport, timeoutMs?, heartbeatMs?, autoReapply?})`",
        "`result<Client.t, ModError.t>`",
    ],
    [
        "`Client.hello`, `schema`, `apply`, `release`, `heartbeat`, `query`",
        "Promises of the reply records",
    ],
    [
        "`Client.subscribe(client, paths, rateHz)`, `Client.read(client, paths)`",
        "Paid",
    ],
    [
        "`Client.onStatus`, `onValues`, `onEvent`",
        "Each returns `unit => unit`, which stops listening",
    ],
    [
        "`Client.wanted`, `pendingCount`, `dispose`",
        "As in the JS client",
    ],
    [
        "`Changeset.make()->param(path, v)->input(path, v)->fault(path)->build`",
        "Immutable; `build` returns `result<changeset, string>`",
    ],
    [
        "`ModError.kind`, `code`, `message`, `retryable`, `fromExn`",
        "`code` is `option<errorCode>`",
    ],
    ["`LoopbackTransport.make`, `makeWithResponder`", "For tests"],
    [
        "`validatePath`, `validateModId`, `checkValue`, `parseErrorCode`",
        "Return `option`s",
    ],
];

fn api() -> DocSection {
    DocSection::new("api", "API summary", || {
        view! { {table(["Item", "What"], API_ROWS)} }
    })
    .numbered("4.0")
    .summary("Everything in `ModSdk`.")
}

fn examples() -> DocSection {
    DocSection::new("examples", "Examples", || {
        view! {
            <List>
                <ListItem>
                    {ext_link(EXAMPLE_RESCRIPT_PAGE, "examples/rescript-coherent-page")}
                    ": the page above."
                </ListItem>
                <ListItem>{ext_link(EXAMPLES, "All examples")} ", one folder per language."</ListItem>
            </List>
            <Callout tone=Tone::Info icon=icons::INFO title="Not yet run in the sim">
                "The page example has not yet been run inside the simulator. Treat it as a starting point."
            </Callout>
        }
    })
    .numbered("5.0")
    .summary("Where the full sources live.")
}
