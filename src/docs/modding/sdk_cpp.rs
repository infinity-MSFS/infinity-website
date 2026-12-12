use infinity_ui::prelude::*;

use crate::docs::prose::Term;

use super::{
    CATEGORY, EXAMPLE_CPP_NATIVE, EXAMPLE_CPP_WASM, EXAMPLES, SCOPE, ext_link, rich, table,
};

pub fn doc() -> Doc {
    Doc::new("mod-sdk-cpp", "C++ SDK", "SDK · mod_sdk.hpp", CATEGORY)
        .scope(SCOPE)
        .tagline(
            "One header, C++17, no third-party dependencies and no exceptions (the MSFS WASM toolchain compiles with `-fno-exceptions`). The same client as the Rust SDK, for a mod's own MSFS WASM module.",
        )
        .tags(["C++17", "Header-only", "WASM", "MSFS SDK"])
        .section(install())
        .section(module())
        .section(tick())
        .section(api())
        .section(native())
        .section(examples())
}

fn install() -> DocSection {
    DocSection::new("install", "Install", || {
        view! {
            <P>
                {rich(
                    "Add the SDK's `cpp/include` folder to your include path and include `<infinity/mod_sdk.hpp>`. Define `INFINITY_MOD_MSFS` before the include to get `MsfsTransport`, which uses `<MSFS/MSFS_CommBus.h>` from the MSFS 2024 SDK (`fsCommBusRegister`, `fsCommBusCall` with `FsCommBusBroadcast_Wasm`, `fsCommBusUnregisterOneEvent`). Those three are the only host functions it imports.",
                )}
            </P>
            <CodeBlock
                language="bash"
                title="build with the MSFS SDK's clang-cl (Git Bash)"
                code=r#"S="C:/MSFS 2024 SDK/WASM"
MSYS_NO_PATHCONV=1 "$S/llvm/bin/clang-cl.exe" --target=wasm32-unknown-wasi \
  "/clang:--sysroot=$S/wasi-sysroot" /clang:-std=c++17 /W4 \
  -D_MSFS_WASM -D_LIBCPP_NO_EXCEPTIONS -D_LIBCPP_HAS_NO_THREADS \
  -D_STRING_H_CPLUSPLUS_98_CONFORMANCE_ -D_WCHAR_H_CPLUSPLUS_98_CONFORMANCE_ \
  -I "$S/wasi-sysroot/include/c++/v1" -I "$S/wasi-sysroot/include" -I "$S/include" \
  -I ../../cpp/include /c example_mod.cpp /Fobuild/example_mod.o"#
            />
            <P>
                {rich(
                    "Or build it like the MSFS SDK's `WasmModules` samples (Visual Studio with the MSFS WASM platform), adding `cpp/include` to the include path. Link the object with the SDK's `wasm-ld` the way the samples' projects do.",
                )}
            </P>
        }
    })
    .numbered("1.0")
    .summary("Header-only. Define `INFINITY_MOD_MSFS` for the sim's transport.")
}

fn module() -> DocSection {
    DocSection::new("module", "A mod as a WASM system", || {
        view! {
            <CodeBlock
                language="cpp"
                title="examples/cpp-wasm-mod/example_mod.cpp"
                code=r#"#define INFINITY_MOD_MSFS  // MsfsTransport
#include <infinity/mod_sdk.hpp>

#include <MSFS/MSFS.h>
#include <MSFS/MSFS_Core.h>
#include <MSFS/MSFS_SystemContext.h>

#include <cstdio>
#include <memory>
#include <optional>

using namespace infinity::mod;

namespace {

constexpr const char* MOD_ID = "com.example.cpp-wasm-mod";

// Created in init (CommBus must be registered from a host callback, not at
// load) and dropped in kill.
std::optional<ModClient> g_client;

void on_apply(ModClient&, const Result<ApplyReply>& r) {
    if (!r.ok()) {
        std::printf("[%s] apply: %s\n", MOD_ID, r.error->message.c_str());
    } else if (!r.value.accepted) {
        for (const Problem& p : r.value.rejected) {
            std::printf("[%s] rejected %s %s %s\n", MOD_ID, p.path.c_str(), p.code.c_str(),
                        p.detail.c_str());
        }
    } else {
        std::printf("[%s] applied\n", MOD_ID);
    }
}

void on_hello(ModClient& client, const Result<HelloReply>& r) {
    if (!r.ok()) {
        std::printf("[%s] hello: %s\n", MOD_ID, r.error->message.c_str());
        return;
    }
    if (r.value.host != "ready") return;  // the next mod_status is the cue
    Changeset cs;
    std::string error;
    if (ChangesetBuilder().param("hydraulics.sys.1.edp.max_flow_gpm", 48.0).build(cs, &error)) {
        client.apply(cs, on_apply);
    } else {
        std::printf("[%s] %s\n", MOD_ID, error.c_str());
    }
}

}  // namespace

extern "C" {

MSFS_CALLBACK bool example_mod_system_init(FsContext, sSystemInstallData*) {
    auto transport = std::make_shared<MsfsTransport>();
    if (!transport->registered()) std::printf("[%s] CommBus registration refused\n", MOD_ID);
    g_client = ModClient::create(MOD_ID, "1.0.0", transport);
    if (g_client) g_client->hello(on_hello);
    return true;
}

MSFS_CALLBACK bool example_mod_system_update(FsContext, float dTime) {
    if (!g_client) return true;
    for (const Event& e : g_client->tick(static_cast<double>(dTime))) {
        if (e.kind == Event::Kind::Status) {
            // The client re-applies a changeset it already holds by itself;
            // one never applied needs a new hello.
            if (!g_client->wanted()) g_client->hello(on_hello);
        }
    }
    return true;
}

MSFS_CALLBACK bool example_mod_system_kill(FsContext) {
    // Fire and forget: if the release is lost, the lease lets go of inputs within 2 s.
    if (g_client) g_client->release([](ModClient&, const Result<ReleaseReply>&) {});
    g_client.reset();
    return true;
}

}  // extern "C""#
            />
            <P>
                {rich(
                    "Rename the `example_mod` prefix of the three exports to your system's name. A system module is loaded from an aircraft's `systems.cfg`.",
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
                    <Term>"Sans-IO."</Term>
                    {rich(
                        " `ModClient` sends through a `Transport` and keeps time only through `tick(dt_seconds)`, which drains the transport's queue, times requests out after 3 s, sends the lease heartbeat every 1 s while a changeset is held, and re-applies the last changeset when the aircraft says it may have lost it.",
                    )}
                </ListItem>
                <ListItem>
                    <Term>"The bus callback only queues."</Term>
                    {rich(
                        " The aircraft can answer while the client is still inside the `send` that made the request; re-entering the client there would change its pending list mid-call. `MsfsTransport` appends to a queue and `tick` drains it on your update.",
                    )}
                </ListItem>
                <ListItem>
                    <Term>"Hold the transport in a shared_ptr."</Term>
                    {rich(
                        " `MsfsTransport` registers `this` as the CommBus callback context, so it is neither copyable nor movable: create it with `std::make_shared<MsfsTransport>()`. `registered()` says whether registration succeeded; without it every request times out.",
                    )}
                </ListItem>
                <ListItem>
                    <Term>"Callbacks run exactly once"</Term>
                    {rich(
                        " (typed reply, refusal or timeout) and receive the client, so a reply can send the next command. Passing `nullptr` as a callback is allowed.",
                    )}
                </ListItem>
            </List>
        }
    })
    .numbered("3.0")
    .summary("Queue in the bus callback, drain in `tick`.")
}

const API_ROWS: &[[&str; 2]] = &[
    [
        "`ModClient::create(mod_id, version, shared_ptr<Transport>)`",
        "`std::optional<ModClient>`; `nullopt` for a bad mod id or a null transport",
    ],
    ["`hello(cb)`", "`Callback<HelloReply>`"],
    [
        "`schema(SchemaRequest, cb)`",
        "`{offset, limit, prefix, klass}`; one page",
    ],
    ["`apply(Changeset, cb)`", "Remembered, heartbeated, re-sent"],
    ["`release(cb)`", "Stops the heartbeat and re-apply"],
    ["`heartbeat(cb)`", "Automatic by default"],
    [
        "`subscribe(paths, rate_hz, cb)`",
        "Paid; values arrive as `Event::Kind::Values`",
    ],
    ["`read(paths, cb)`", "Paid"],
    ["`query(cb)`", "Every mod the aircraft holds"],
    [
        "`tick(dt_s) -> std::vector<Event>`",
        "`Event::Kind::Values`, `Status` or `Other`, with `values`, `status`, `name`, `data`",
    ],
    [
        "`on_message(text) -> std::optional<Event>`",
        "Feed a message yourself",
    ],
    [
        "`set_timeout`, `set_auto_heartbeat`, `set_auto_reapply`",
        "Defaults: 3 s, 1 s (0 turns it off), on",
    ],
    [
        "`wanted()`, `pending_count()`",
        "Last changeset applied; requests in flight",
    ],
    [
        "`ChangesetBuilder().param(p, v).input(p, v).fault(p).build(out, &error)`",
        "Returns `bool`; on failure writes `CODE: detail` (`BAD_PATH`, `BAD_VALUE`, `TOO_MANY`)",
    ],
    [
        "`Value`",
        "Built from `double`, an integer, `bool`, or `std::vector<std::array<double, 2>>` (a table)",
    ],
    [
        "`Result<T>`",
        "`ok()`, `value`, `error` (`Error{kind, code, message}`, `retryable()`)",
    ],
    [
        "Enumerated wire values",
        "Kept as their wire strings (`host == \"ready\"`, `reason == \"adopted\"`) so a newer aircraft's values survive",
    ],
    [
        "`MemoryTransport`",
        "For tests: `sent`, `incoming`, `failing`",
    ],
];

fn api() -> DocSection {
    DocSection::new("api", "API summary", || {
        view! {
            {table(["Item", "What"], API_ROWS)}
            <P>
                {rich(
                    "Everything lives in `namespace infinity::mod`. `Error::Kind` is `Refused`, `Timeout`, `Decode` or `Transport`; for `Refused`, `code` is the API's `ErrorCode`, or `nullopt` for a relay's own code, which means \"no answer\". Match on the code, not the message.",
                )}
            </P>
        }
    })
    .numbered("4.0")
    .summary("The same client as the Rust SDK, in C++17.")
}

fn native() -> DocSection {
    DocSection::new("native", "Native and tests", || {
        view! {
            <P>
                "Without INFINITY_MOD_MSFS the header builds with any C++17 compiler. The cpp-native example runs the client against a fake aircraft and prints every command it sends:"
            </P>
            <CommandLine command="clang++ -std=c++17 -I../../cpp/include main.cpp -o example && ./example" />
        }
    })
    .numbered("5.0")
    .summary("Any C++17 compiler; a fake aircraft for the desktop.")
}

fn examples() -> DocSection {
    DocSection::new("examples", "Examples", || {
        view! {
            <List>
                <ListItem>
                    {ext_link(EXAMPLE_CPP_WASM, "examples/cpp-wasm-mod")}
                    ": the WASM system above, with the compile line."
                </ListItem>
                <ListItem>
                    {ext_link(EXAMPLE_CPP_NATIVE, "examples/cpp-native")}
                    ": the whole conversation against a fake aircraft."
                </ListItem>
                <ListItem>{ext_link(EXAMPLES, "All examples")} ", one folder per language."</ListItem>
            </List>
            <Callout tone=Tone::Info icon=icons::INFO title="Not yet run in the sim">
                "The WASM example compiles warning-free with the MSFS SDK's own compiler, but has not yet been run inside the simulator."
            </Callout>
        }
    })
    .numbered("6.0")
    .summary("Where the full sources live.")
}
