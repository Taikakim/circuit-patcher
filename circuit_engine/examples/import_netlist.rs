//! cargo run --release --example import_netlist -- board.net --in IN_L=audio --in CTRL=cv --out LP_L [--supply VCC=9] [--join J1=J2] [--like SSI2131=CEM3320] [--wire SSI2131=3-6] [--chip my_chip.json] [-o my_filter.json] [--what "..."]
//! A netlist of KiCad or SPICE as a parts list, with a report of what was understood. The plugin does the same in its window: + block > Import a circuit.
//! The result goes into the other examples: circuit_run, matter, render.
use circuit_engine::netlist::{chips::{set_own, Chip}, read, stand_ins::{likes, Stand}, Ask, Import, Signal};

fn main() {
    if let Err(e) = run() {
        eprintln!("{e}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let (mut file, mut to, mut what, mut ask, mut own) = (None, None, None, Ask::default(), vec![]);
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        if !a.starts_with('-') {
            file = Some(std::path::PathBuf::from(a));
            continue;
        }
        let v = args.next().ok_or_else(|| format!("{a} needs something after it"))?;
        let pair = v.split_once('=').map(|(a, b)| (a.to_string(), b.to_string()));
        match a.as_str() {
            "--in" => {
                let (net, s) = pair.unwrap_or((v, "audio".into()));
                let s = [Signal::Audio, Signal::Cv, Signal::Gate].into_iter().find(|x| x.name() == s).ok_or_else(|| format!("a jack is audio, cv or gate, not '{s}'"))?;
                ask.inputs.push((net, s));
            }
            "--out" => ask.outputs.push(v),
            "--join" => ask.joins.push(pair.ok_or("--join J1=J2")?),
            "--supply" => {
                let (net, volts) = pair.ok_or("--supply NET=volts")?;
                ask.supplies.insert(net, volts.parse().map_err(|_| format!("'{volts}' is not a voltage"))?);
            }
            "--like" => {
                let (part, like) = pair.ok_or("--like UNKNOWN=KNOWN")?;
                if !likes().iter().any(|l| l.0 == like) {
                    return Err(format!("nothing called '{like}'. There are: {}", likes().into_iter().map(|l| l.0).collect::<Vec<_>>().join(", ")));
                }
                ask.stands.insert(part.to_uppercase(), Stand::Like(like));
            }
            "--wire" => {
                let (part, pins) = pair.ok_or("--wire UNKNOWN=pin-pin")?;
                let (a, b) = pins.split_once('-').ok_or("--wire UNKNOWN=pin-pin")?;
                match ask.stands.entry(part.to_uppercase()).or_insert_with(|| Stand::Wires(vec![])) {
                    Stand::Wires(w) => w.push((a.into(), b.into())),
                    Stand::Like(_) => return Err(format!("{part}: either --like or --wire")),
                }
            }
            "--chip" => own.push(std::sync::Arc::new(Chip::read(&std::fs::read_to_string(&v).map_err(|e| format!("{v}: {e}"))?).map_err(|e| format!("{v}: {e}"))?)),
            "-o" => to = Some(std::path::PathBuf::from(v)),
            "--what" => what = Some(v),
            _ => return Err(format!("what is {a}?")),
        }
    }
    set_own(own);
    let file = file.ok_or("which netlist?")?;
    let parts = read(&String::from_utf8_lossy(&std::fs::read(&file).map_err(|e| format!("{}: {e}", file.display()))?))?;
    if ask.outputs.is_empty() {
        return Err("--out: which net is the output?".into());
    }
    ask.called = circuit_engine::netlist::at_connectors(&parts).into_iter().map(|a| (a.0, a.2)).collect();
    let got = Import::new(&parts, &ask)?;
    let name = file.file_stem().unwrap_or_default().to_string_lossy().to_lowercase();
    let to = to.unwrap_or_else(|| format!("{name}.json").into());
    let what = what.unwrap_or_else(|| format!("Imported from {}, not checked.", file.file_name().unwrap_or_default().to_string_lossy()));
    std::fs::write(&to, serde_json::to_string_pretty(&got.json(&name, &what)).unwrap()).map_err(|e| format!("{}: {e}", to.display()))?;
    for (title, lines) in got.report() {
        println!("{title}{}", if lines.is_empty() { "" } else { ":" });
        lines.iter().for_each(|l| println!("  {l}"));
    }
    println!("-> {}", to.display());
    Ok(())
}
