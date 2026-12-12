use infinity_ui::prelude::*;

use crate::docs::prose::Term;

use super::{CATEGORY, SCOPE, doc_link, rich, table};

pub fn doc() -> Doc {
    Doc::new("mod-manager", "Mod Manager", "Guide · Infinity Manager", CATEGORY)
        .scope(SCOPE)
        .tagline(
            "The Infinity Manager's Mods page finds `mod.toml` mods, lets you switch them on and put them in order, and keeps them applied on the aircraft. No account is needed.",
        )
        .tags(["Infinity Manager", "mod.toml", "Enable", "Order"])
        .section(open())
        .section(install())
        .section(enable())
        .section(order())
        .section(status())
        .section(answers())
        .section(others())
        .section(lifetime())
}

fn open() -> DocSection {
    DocSection::new("open", "Opening the Mods page", || {
        view! {
            <P>
                "Mods belong to an aircraft, so the Mods page is not a tab in the Manager's navigation bar. Open the Manager's "
                <em>"Library"</em>
                " and press the "
                <em>"Mods"</em>
                " button on the DC-10's card. The button is shown once the aircraft is installed."
            </P>
        }
    })
    .numbered("1.0")
    .summary("Library → the DC-10's card → Mods.")
}

fn install() -> DocSection {
    DocSection::new("install", "Installing a mod", || {
        view! {
            <P>
                {rich(
                    "A mod is a folder with a `mod.toml` at its root. Put the folder directly inside one of the folders the Manager searches, then press Rescan:",
                )}
            </P>
            <List>
                <ListItem>
                    <Term>"Community folders."</Term>
                    " The Community folder of every simulator install the Manager finds, and the install folder chosen in its settings. Links and junctions are followed."
                </ListItem>
                <ListItem>
                    <Term>"The Manager's own mods folder."</Term>
                    " The "
                    <em>"Open mods folder"</em>
                    " button opens it."
                </ListItem>
            </List>
            <P>
                "The page lists the folders it searched under "
                <em>"Folders searched"</em>
                ". A manifest that cannot be used is still listed, with the reason on its card ("
                <em>"Cannot be used"</em>
                "); nothing else is affected."
            </P>
        }
    })
    .numbered("2.0")
    .summary("A Community folder or the Manager's mods folder, then Rescan.")
}

fn enable() -> DocSection {
    DocSection::new("enable", "Enabling", || {
        view! {
            <List>
                <ListItem>
                    <Term>"New mods start disabled."</Term>
                    " Switch a mod to Enabled and it is applied whenever the aircraft is loaded."
                </ListItem>
                <ListItem>
                    <Term>"One copy per id."</Term>
                    {rich(
                        " When two folders carry the same mod id, only one copy can be enabled; enabling the other switches to it. The Manager remembers enabled state and order by mod id, so a mod updated into a new folder keeps its place.",
                    )}
                </ListItem>
                <ListItem>
                    <Term>"Targeted modules."</Term>
                    " A mod not written for the aircraft that is loaded says so on its card, and nothing of it is sent."
                </ListItem>
            </List>
        }
    })
    .numbered("3.0")
    .summary("Off by default. One enabled copy per mod id.")
}

fn order() -> DocSection {
    DocSection::new("order", "Ordering", || {
        view! {
            <P>
                {rich(
                    "Mods are applied in the order shown; use Apply earlier / Apply later to move one. Order matters because two mods cannot hold the same entry: the aircraft refuses the second with `CONFLICT`, never last-writer-wins.",
                )}
            </P>
            <List>
                <ListItem>
                    <Term>"Earlier wins."</Term>
                    " The mod earlier in the order holds a contested entry."
                </ListItem>
                <ListItem>
                    <Term>"Reordering re-applies."</Term>
                    " If a mod is refused because a mod later in the order holds its entry, the Manager releases that later mod and applies the earlier one again. The later mod is then refused for the conflict, and its card says so."
                </ListItem>
                <ListItem>
                    <Term>"Releases first."</Term>
                    " A mod you switch off is released before the rest are applied, so whatever it held is free for the next one."
                </ListItem>
            </List>
        }
    })
    .numbered("4.0")
    .summary("Earlier in the order holds a contested entry.")
}

const STATUS_ROWS: &[[&str; 2]] = &[
    [
        "Waiting for the aircraft",
        "Load the DC-10, MD-10 or KC-10. Enabled mods are applied as soon as it answers.",
    ],
    [
        "The module is up but no aircraft is loaded yet",
        "Wait for the flight to load.",
    ],
    [
        "The aircraft's product is not verified for this user yet",
        "Nothing is applied until it is; mods are sent as soon as it is verified.",
    ],
    [
        "You are a guest in a Shared Cockpit session",
        "The host seat's mods apply to the whole session, so yours are not sent. They apply again when you fly on your own.",
    ],
    [
        "Connected to the DC-10 (MD-10, KC-10)",
        "Mods are being applied.",
    ],
];

fn status() -> DocSection {
    DocSection::new("status", "The aircraft panel", || {
        view! {
            {table(["The page says", "Meaning"], STATUS_ROWS)}
            <P>
                "Once connected the page also shows "
                <em>"Paid features verified"</em>
                " or "
                <em>"Free features only"</em>
                ", "
                <em>"Changes wait for the next build"</em>
                " when a rebuild param is pending, and the last news from the aircraft (a new aircraft was loaded, a rebuild, a permission change)."
            </P>
        }
    })
    .numbered("5.0")
    .summary("What the connection line means.")
}

const ANSWER_ROWS: &[[&str; 2]] = &[
    [
        "Accepted by the aircraft (change N)",
        "Applied. `N` moves each time the mod's applied state changes.",
    ],
    [
        "Applies when the aircraft is next built",
        "A `rebuild` param: it lands at the next flight, or once the aircraft is on the ground and stopped, cold and dark.",
    ],
    [
        "Needs Paid, held until it is verified",
        "A fault or Paid entry, kept and applied by itself once the Paid features are verified.",
    ],
    [
        "Refused by the aircraft",
        "Nothing of this mod is applied (its previous state, if any, stands). Each problem is listed by path and code.",
    ],
    [
        "Checked against the loaded aircraft",
        "The Manager's own advisory check before sending. The mod is sent anyway; the aircraft has the last word.",
    ],
];

fn answers() -> DocSection {
    DocSection::new("answers", "Each mod's answer", || {
        view! {
            {table(["The card says", "Meaning"], ANSWER_ROWS)}
            <P>
                "Problem codes are explained on the "
                {doc_link("mod-protocol", "Protocol")}
                " page."
            </P>
        }
    })
    .numbered("6.0")
    .summary("The aircraft's own answer, per mod.")
}

fn others() -> DocSection {
    DocSection::new("others", "Other active mods", || {
        view! {
            <P>
                "Mods the aircraft holds that this Manager did not load (programs using the modding API, or another Manager) are listed separately, so a modded aircraft is never a surprise. Manage them where they came from."
            </P>
        }
    })
    .numbered("7.0")
    .summary("Mods applied by something else are shown, not managed.")
}

fn lifetime() -> DocSection {
    DocSection::new("lifetime", "How long mods stay applied", || {
        view! {
            <List>
                <ListItem>
                    <Term>"The Manager holds the wanted set."</Term>
                    {rich(
                        " It sends every enabled mod whole when the aircraft comes up, whenever the aircraft pushes `mod_status`, whenever you change something, and every 10 s. Choices are saved in `state.json` in the Manager's mods folder.",
                    )}
                </ListItem>
                <ListItem>
                    <Term>"Closing the Manager releases nothing."</Term>
                    " The aircraft keeps the mods it was given until the flight ends or they are released. To remove a mod, switch it off while the aircraft is connected."
                </ListItem>
                <ListItem>
                    <Term>"A disabled mod is released next time."</Term>
                    " A mod switched off while the Manager was closed is still released the next time the Manager connects."
                </ListItem>
            </List>
        }
    })
    .numbered("8.0")
    .summary("Re-sent every 10 s; closing the Manager releases nothing.")
}
