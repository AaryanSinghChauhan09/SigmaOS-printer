use std::env;
use std::fs;
use std::path::PathBuf;

fn state_path() -> PathBuf {
    dirs::state_dir()
        .map(|p| p.join("sigmaos/printer.json"))
        .unwrap_or_else(|| PathBuf::from("/var/lib/sigmaos/printer.json"))
}

fn load() -> sigmaos_printer::PrinterConfig {
    let path = state_path();
    if path.exists() {
        let raw = fs::read_to_string(&path).unwrap_or_default();
        sigmaos_printer::PrinterConfig::from_json(&raw)
            .unwrap_or_else(|_| sigmaos_printer::PrinterConfig::new())
    } else {
        sigmaos_printer::PrinterConfig::new()
    }
}

fn save(cfg: &sigmaos_printer::PrinterConfig) -> Result<(), Box<dyn std::error::Error>> {
    let path = state_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(&path, cfg.to_json()?)?;
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        eprintln!("usage: sigmaos-printer <command>");
        eprintln!("commands: add list path");
        return Ok(());
    }
    match args[0].as_str() {
        "add" => {
            if args.len() < 5 {
                return Err("usage: sigmaos-printer add <id> <name> <uri> <default>".into());
            }
            let printer = sigmaos_printer::Printer {
                id: args[1].clone(),
                name: args[2].clone(),
                uri: args[3].clone(),
                default: args[4] == "true",
            };
            let mut cfg = load();
            cfg.add_printer(printer)?;
            save(&cfg)?;
            println!("printer '{}' added", args[1]);
        }
        "list" => {
            for printer in load().list_printers() {
                println!("{}: {} ({})", printer.id, printer.name, printer.uri);
            }
        }
        "path" => println!("{}", state_path().display()),
        _ => return Err(format!("unknown command: {}", args[0]).into()),
    }
    Ok(())
}
