use infinity_ui::prelude::*;

use super::{CATEGORY, SCOPE, doc_link, rich, table};

pub fn doc() -> Doc {
    Doc::new("mod-entries", "Entry reference", "Reference · Registry v1", CATEGORY)
        .scope(SCOPE)
        .tagline(
            "Every entry a v1 mod can touch: 61 of them, the same in the dc10, kc10 and md10 modules. `{1-3}` stands for one path per hydraulic system or per engine; the ids in each row follow the same index.",
        )
        .tags(["Registry", "Params", "Inputs", "Reads", "Ranges"])
        .section(reading())
        .section(hydraulics())
        .section(engines())
        .section(inputs())
        .section(reads())
        .section(faults())
}

/// Path, Id, Kind, Unit, Range, Apply, Tier, Description.
const COLUMNS: [&str; 8] = [
    "Path",
    "Id",
    "Kind",
    "Unit",
    "Range",
    "Apply",
    "Tier",
    "Description",
];

fn reading() -> DocSection {
    DocSection::new("reading", "Reading this page", || {
        view! {
            <List>
                <ListItem>
                    {rich(
                        "Ranges are inclusive and are the serviceable envelope: no value inside them is a failure. The aircraft refuses anything outside with `OUT_OF_RANGE`.",
                    )}
                </ListItem>
                <ListItem>
                    {rich(
                        "`live` params land at the next tick, at most once a second per entry. `rebuild` params land at the next flight load, or at a rebuild the aircraft makes once it is cold, dark (every engine's N2 under 5 %) and stopped (ground speed under 0.5 kt) on the ground.",
                    )}
                </ListItem>
                <ListItem>
                    {rich(
                        "Defaults are the loaded variant's own values and can differ per variant: read `default` from `mod_schema`.",
                    )}
                </ListItem>
                <ListItem>
                    {rich(
                        "This page is API 1.0 as shipped. `mod_schema` is always the authority for the aircraft in front of you.",
                    )}
                </ListItem>
            </List>
        }
    })
    .numbered("0.0")
    .summary("Ranges, apply modes, defaults.")
}

const HYDRAULIC_ROWS: &[[&str; 8]] = &[
    [
        "`hydraulics.sys.{1-3}.edp.max_flow_gpm`",
        "1001–1003",
        "number",
        "gpm",
        "38 – 50",
        "rebuild",
        "free",
        "Engine-driven pumps' maximum delivery (both pumps of the system), at full displacement and rated speed.",
    ],
    [
        "`hydraulics.sys.{1-3}.edp.cut_in_psi`",
        "1011–1013",
        "number",
        "psi",
        "2800 – 2975",
        "rebuild",
        "free",
        "Engine-driven pump compensator cut-in: below it the pump commands full displacement. Must sit at least 50 psi under the setpoint, or the changeset is refused `INVALID`.",
    ],
    [
        "`hydraulics.sys.{1-3}.edp.setpoint_psi`",
        "1021–1023",
        "number",
        "psi",
        "2950 – 3100",
        "rebuild",
        "free",
        "Engine-driven pump compensator setpoint: the pressure the system regulates to.",
    ],
    [
        "`hydraulics.sys.{1-3}.accumulator.precharge_psi`",
        "1031–1033",
        "number",
        "psi",
        "900 – 1100",
        "rebuild",
        "free",
        "Main accumulator nitrogen precharge at 15 °C.",
    ],
    [
        "`hydraulics.sys.{1-3}.internal_leakage_gpm`",
        "1041–1043",
        "number",
        "gpm",
        "0 – 2",
        "live",
        "free",
        "Total internal leakage at 3000 psi: what bleeds the system down with no pump running.",
    ],
];

fn hydraulics() -> DocSection {
    DocSection::new("hydraulics", "Hydraulic params", || {
        view! {
            {table(COLUMNS, HYDRAULIC_ROWS)}
            <P>
                {rich(
                    "Class `param`. One path per hydraulic system: `hydraulics.sys.2.edp.setpoint_psi` is id 1022. The cut-in/setpoint rule is checked across every mod's params together, on the values the aircraft would be built with.",
                )}
            </P>
        }
    })
    .numbered("1.0")
    .summary("15 params: pump delivery, compensator, accumulator precharge, leakage.")
}

const ENGINE_ROWS: &[[&str; 8]] = &[
    [
        "`engines.eng.{1-3}.n1_indication_gain`",
        "2001–2003",
        "number",
        "ratio",
        "−0.01 – 0.01",
        "live",
        "free",
        "N1 indicator gain error, a fraction of the reading. Changes the gauge, not the engine.",
    ],
    [
        "`engines.eng.{1-3}.n2_indication_gain`",
        "2011–2013",
        "number",
        "ratio",
        "−0.01 – 0.01",
        "live",
        "free",
        "N2 indicator gain error, a fraction of the reading. Changes the gauge, not the engine.",
    ],
    [
        "`engines.eng.{1-3}.egt_indication_bias_c`",
        "2021–2023",
        "number",
        "degC",
        "−15 – 15",
        "live",
        "free",
        "EGT indication zero error. Changes the gauge, not the engine.",
    ],
    [
        "`engines.eng.{1-3}.fuel_flow_indication_gain`",
        "2031–2033",
        "number",
        "ratio",
        "−0.03 – 0.03",
        "live",
        "free",
        "Fuel-flow indicator gain error, a fraction of the reading. Changes the gauge, not the burn.",
    ],
];

fn engines() -> DocSection {
    DocSection::new("engines", "Engine indication params", || {
        view! {
            {table(COLUMNS, ENGINE_ROWS)}
            <P>
                {rich(
                    "Class `param`. One path per engine. These calibrate what the indicators show; the engine itself, its thrust and its fuel burn are untouched. A gain of `0.01` reads 1 % high.",
                )}
            </P>
        }
    })
    .numbered("2.0")
    .summary("12 params: indicator calibration only.")
}

const INPUT_ROWS: &[[&str; 8]] = &[
    [
        "`controls.hydraulics.sys.{1-3}.edp_pump1`",
        "5001–5003",
        "bool",
        "—",
        "—",
        "lease",
        "free",
        "ENG 1/2/3 HYD PUMP 1 (the system's left engine-driven pump) ON.",
    ],
    [
        "`controls.hydraulics.aux_pump.1`",
        "5010",
        "bool",
        "—",
        "—",
        "lease",
        "free",
        "AUX PUMP 1 ON (latched level).",
    ],
    [
        "`controls.hydraulics.aux_pump.2`",
        "5011",
        "bool",
        "—",
        "—",
        "lease",
        "free",
        "AUX PUMP 2 ON (latched level).",
    ],
    [
        "`controls.hydraulics.rudder_standby_armed`",
        "5012",
        "bool",
        "—",
        "—",
        "lease",
        "free",
        "RUDDER STBY PWR at ARM.",
    ],
    [
        "`controls.ice_rain.engine_anti_ice.{1-3}`",
        "5101–5103",
        "bool",
        "—",
        "—",
        "lease",
        "free",
        "Engine 1/2/3 anti-ice ON.",
    ],
    [
        "`controls.ice_rain.wing_anti_ice`",
        "5110",
        "bool",
        "—",
        "—",
        "lease",
        "free",
        "Wing anti-ice ON.",
    ],
    [
        "`controls.lighting.dome`",
        "5201",
        "bool",
        "—",
        "—",
        "lease",
        "free",
        "Cockpit dome light ON.",
    ],
    [
        "`controls.lighting.overhead_flood`",
        "5202",
        "number",
        "ratio",
        "0 – 1",
        "lease",
        "free",
        "Overhead flood knob, 0 off to 1 full.",
    ],
    [
        "`controls.lighting.glareshield_flood`",
        "5203",
        "number",
        "ratio",
        "0 – 1",
        "lease",
        "free",
        "Flight guidance / MCP flood knob, 0 off to 1 full.",
    ],
];

fn inputs() -> DocSection {
    DocSection::new("inputs", "Inputs", || {
        view! {
            {table(COLUMNS, INPUT_ROWS)}
            <P>
                {rich(
                    "Class `input`: a crew control held as if a hand were on it, for as long as the mod's lease holds (2 s after its last heartbeat or apply). Send them under `inputs` in a changeset, never under `params`. A `mod.toml` cannot carry inputs: use an SDK. In a Shared Cockpit session inputs are withheld in API 1.0.",
                )}
            </P>
        }
    })
    .numbered("3.0")
    .summary("13 cockpit controls, leased.")
}

const READ_ROWS: &[[&str; 8]] = &[
    [
        "`hydraulics.sys.{1-3}.pressure_psi`",
        "8001–8003",
        "number",
        "psi",
        "—",
        "never",
        "paid",
        "System manifold pressure.",
    ],
    [
        "`hydraulics.sys.{1-3}.reservoir_qt`",
        "8011–8013",
        "number",
        "qt",
        "—",
        "never",
        "paid",
        "Reservoir quantity.",
    ],
    [
        "`hydraulics.sys.{1-3}.fluid_temp_c`",
        "8021–8023",
        "number",
        "degC",
        "—",
        "never",
        "paid",
        "Reservoir fluid temperature.",
    ],
    [
        "`engines.eng.{1-3}.n1_pct`",
        "8101–8103",
        "number",
        "pct",
        "—",
        "never",
        "paid",
        "N1 as the indicator reads it.",
    ],
    [
        "`engines.eng.{1-3}.n2_pct`",
        "8111–8113",
        "number",
        "pct",
        "—",
        "never",
        "paid",
        "N2 as the indicator reads it.",
    ],
    [
        "`engines.eng.{1-3}.egt_c`",
        "8121–8123",
        "number",
        "degC",
        "—",
        "never",
        "paid",
        "EGT as the indicator reads it.",
    ],
    [
        "`engines.eng.{1-3}.fuel_flow_pph`",
        "8131–8133",
        "number",
        "pph",
        "—",
        "never",
        "paid",
        "Fuel flow as the indicator reads it.",
    ],
];

fn reads() -> DocSection {
    DocSection::new("reads", "Reads", || {
        view! {
            {table(COLUMNS, READ_ROWS)}
            <P>
                {rich(
                    "Class `read`, Paid: through `mod_read` or `mod_subscribe` (up to 4 Hz). Engine reads are what the indicators show, so the indication params above move them. A value that is not finite is left out of the reply rather than sent.",
                )}
            </P>
        }
    })
    .numbered("4.0")
    .summary("21 live values, Paid.")
}

fn faults() -> DocSection {
    DocSection::new("faults", "Faults", || {
        view! {
            <P>
                {rich(
                    "Faults are not registry entries and are not listed by `mod_schema`. They use the aircraft's own failure paths, the ones its failures system uses, for example:",
                )}
            </P>
            {table(
                ["Fault path", "Failure"],
                &[
                    ["`hydraulics.res.{1-3}.leak`", "Reservoir leak"],
                    ["`hydraulics.res.{1-3}.low`", "Reservoir low"],
                    ["`hydraulics.edp.{1-3}.left.failed`", "Left engine-driven pump of the system failed (`right` for the other)"],
                    ["`hydraulics.sys.{1-3}.line_leak`", "Pressure line leak"],
                    ["`hydraulics.accum.{1-3}.failed`", "Accumulator failed"],
                ],
            )}
            <P>
                {rich(
                    "An unknown fault path is refused `UNKNOWN_PATH`. Every fault needs Paid; without it a fault is withheld, not refused. See the ",
                )}
                {doc_link("mod-protocol", "Protocol")}
                " page."
            </P>
        }
    })
    .numbered("5.0")
    .summary("Faults use the aircraft's failure paths, not the registry. Paid.")
}
