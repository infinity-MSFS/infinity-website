use infinity_ui::prelude::*;

use crate::docs::prose::Term;

use super::{CATEGORY, SCOPE, doc_link, rich};

pub fn doc() -> Doc {
    Doc::new("mod-rules", "Rules & good citizenship", "Guide · Rules", CATEGORY)
        .scope(SCOPE)
        .tagline(
            "How the aircraft arbitrates between mods, when changes land, and what a well-behaved mod does. Most of this is enforced by the aircraft; the rest is what keeps users' bug reports useful.",
        )
        .tags(["Conflicts", "Disclosure", "Rebuild", "Leases"])
        .section(conflicts())
        .section(all_or_nothing())
        .section(when())
        .section(disclosure())
        .section(citizenship())
}

fn conflicts() -> DocSection {
    DocSection::new("conflicts", "One holder per entry", || {
        view! {
            <List>
                <ListItem>
                    <Term>"The first holder keeps an entry."</Term>
                    {rich(
                        " A second mod that writes a param or input another mod holds is refused `CONFLICT`, and the problem names the holder in `holder`. There is no last-writer-wins.",
                    )}
                </ListItem>
                <ListItem>
                    <Term>"Faults are not held."</Term>
                    " Several mods may make the same failure active; it stays active while any of them wants it."
                </ListItem>
                <ListItem>
                    <Term>"Releasing frees it."</Term>
                    {rich(
                        " When the holder releases the entry (or stops naming it in its changeset), the next mod to apply it gets it. In the Mod Manager, the order decides who goes first.",
                    )}
                </ListItem>
            </List>
        }
    })
    .numbered("1.0")
    .summary("CONFLICT names the holder; no last-writer-wins.")
}

fn all_or_nothing() -> DocSection {
    DocSection::new("all-or-nothing", "All or nothing", || {
        view! {
            <P>
                {rich(
                    "A changeset is accepted whole or not at all. If any path is rejected, nothing of it is taken and the mod's previous state stands. Cross-entry rules count too: a compensator cut-in must sit at least 50 psi under its setpoint, checked over every mod's params together, and a changeset that would break it is refused `INVALID`.",
                )}
            </P>
            <P>
                {rich(
                    "Withheld paths are not rejections: Paid entries and faults without Paid, and inputs during a Shared Cockpit session, are kept and land when the condition clears.",
                )}
            </P>
        }
    })
    .numbered("2.0")
    .summary("A rejected path refuses the whole changeset.")
}

fn when() -> DocSection {
    DocSection::new("when", "When changes land", || {
        view! {
            <List>
                <ListItem>
                    <Term>"live params"</Term>
                    " land at the next tick, and change at most once per second per entry. A faster change is accepted and lands when the window passes. Don't animate them."
                </ListItem>
                <ListItem>
                    <Term>"rebuild params"</Term>
                    {rich(
                        " land at the next flight load, or at a rebuild the aircraft makes for them once it is cold, dark and stopped on the ground: ground speed under 0.5 kt and every engine's N2 under 5 %, outside a Shared Cockpit session. The aircraft waits 2 s after the last change, so a Manager loading several mods rebuilds once. Nothing a crew set up in flight is lost to a rebuild. Until then the paths are listed in `pending_rebuild`.",
                    )}
                </ListItem>
                <ListItem>
                    <Term>"inputs"</Term>
                    " land at the next tick and are held while the lease holds: 2 s of unpaused simulation after the last heartbeat or apply."
                </ListItem>
                <ListItem>
                    <Term>"New aircraft."</Term>
                    {rich(
                        " When a new aircraft is loaded the aircraft re-applies every mod's last accepted state by itself and pushes `mod_status` with reason `adopted`.",
                    )}
                </ListItem>
            </List>
        }
    })
    .numbered("3.0")
    .summary("Live: next tick, 1 Hz max. Rebuild: next load, or cold, dark and stopped.")
}

fn disclosure() -> DocSection {
    DocSection::new("disclosure", "Disclosure", || {
        view! {
            <P>"Mods are never hidden. While any mod is applied the aircraft says so:"</P>
            <List>
                <ListItem>
                    {rich(
                        "`L:AERO_MOD_ACTIVE` is the number of mods applied (0 for an unmodded aircraft), for the EFB and for the first question of any bug report.",
                    )}
                </ListItem>
                <ListItem>
                    {rich(
                        "`mod_hello`, `mod_query` and every `mod_status` carry `modded` and the list of mod ids, whoever loaded them.",
                    )}
                </ListItem>
                <ListItem>
                    "Every Shared Cockpit seat publishes which mods are active, so the crew can see a modded aircraft."
                </ListItem>
            </List>
            <Callout tone=Tone::Accent icon=icons::INFO title="Bug reports">
                "If you report a problem with the aircraft, say which mods were applied, or reproduce it with none. A modded aircraft is not the aircraft we tested."
            </Callout>
        }
    })
    .numbered("4.0")
    .summary("`L:AERO_MOD_ACTIVE`, the mod list, and Shared Cockpit.")
}

fn citizenship() -> DocSection {
    DocSection::new("citizenship", "Good citizenship", || {
        view! {
            <List>
                <ListItem>
                    <Term>"Use your own id."</Term>
                    {rich(
                        " Reverse-DNS on a domain or handle you control (`com.example.heavy-hydraulics`), stable across versions. The id is how the aircraft, the Manager and other mods tell yours apart.",
                    )}
                </ListItem>
                <ListItem>
                    <Term>"Ask the schema."</Term>
                    {rich(
                        " Read `mod_schema` instead of hard-coding paths, ranges or defaults; they can differ per variant. Grey out entries whose `available` is false.",
                    )}
                </ListItem>
                <ListItem>
                    <Term>"Touch only what you need."</Term>
                    " Every entry you hold is one another mod cannot. Leave the rest alone."
                </ListItem>
                <ListItem>
                    <Term>"Release when you are done."</Term>
                    {rich(
                        " Call `release` when your page unloads or your module is killed. Every entry goes back to the aircraft's own value exactly.",
                    )}
                </ListItem>
                <ListItem>
                    <Term>"Keep the heartbeat on while you hold inputs."</Term>
                    " The SDKs do this by default. If you see a lease_expired status, apply again."
                </ListItem>
                <ListItem>
                    <Term>"Handle refusals by code."</Term>
                    {rich(
                        " `NOT_READY` and `LOCKED` mean wait for `mod_status`; `UNENTITLED` means grey the feature out; a code you don't know means no answer. Never parse the detail text.",
                    )}
                </ListItem>
            </List>
            <P>
                "The full contract is on the "
                {doc_link("mod-protocol", "Protocol")}
                " page."
            </P>
        }
    })
    .numbered("5.0")
    .summary("Your own id, the schema, the fewest entries, and a release on the way out.")
}
