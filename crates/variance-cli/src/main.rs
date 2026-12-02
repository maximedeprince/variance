//! `variance-cli` — batch operations without the graphical interface.

use std::path::{Path, PathBuf};
use std::process::ExitCode;
use variance_engine::core::{SheetContent, SheetId, SheetKind};
use variance_engine::render::{ExportFormat, ExportSettings};
use variance_engine::{Session, run_script};

/// Command-line usage summary printed by `help` and on unknown commands.
const USAGE: &str = "\
Variance command-line tool

USAGE:
    variance-cli <COMMAND> [ARGS]

COMMANDS:
    info <project>                         List the sheets of a project
    recalc <project> [--save]              Recalculate every analysis (optionally save)
    run <script.vrs> [--project <file>] [--save <file>]
                                           Run an automation script
    export <project> <sheet|all> <output> [--format <fmt>] [--dpi <n>]
                                           Export graphs/layouts (pdf, svg, eps, png, tif, jpg, bmp)
    table <project> <sheet> <output>       Export a data table or results (csv, txt, xml, html)
    convert <input> <output.var>          Convert a project or data file (.prism/.prismt/.pzfx/.xml)
    demo <folder> [--format <fmt>] [--dpi <n>]
                                           Create a demonstration project and export its graphs
    analyses                               List the available analyses
    equations                              List the equation library
    help                                   Show this message
";

/// Returns the argument immediately following `name`, if present.
fn flag(args: &[String], name: &str) -> Option<String> {
    args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned()
}

/// Opens a project file into a new [`Session`].
fn open(path: &str) -> Result<Session, String> {
    let mut s = Session::default();
    if let Some(notice) = s.open_with_report(Path::new(path)).map_err(|e| format!("{path}: {e}"))? {
        eprintln!("{notice}");
    }
    Ok(s)
}

/// Looks up a sheet by case-insensitive name.
fn find_sheet(s: &Session, name: &str) -> Option<SheetId> {
    s.project.sheets.iter().find(|sh| sh.name.eq_ignore_ascii_case(name)).map(|sh| sh.id)
}

/// Lists all sheets in a project grouped by section.
fn cmd_info(args: &[String]) -> Result<(), String> {
    let s = open(args.get(1).ok_or("missing project file")?)?;
    for kind in SheetKind::ALL {
        let ids = s.sheets(kind);
        if ids.is_empty() {
            continue;
        }
        println!("{}:", kind.section());
        for id in ids {
            let sh = s.project.sheet(id).ok_or("sheet")?;
            let extra = match &sh.content {
                SheetContent::Data(t) => format!(
                    " [{} table, {} rows × {} data sets]",
                    t.kind.label(),
                    t.used_rows(),
                    t.datasets.len()
                ),
                SheetContent::Results(r) => format!(
                    " [{}{}]",
                    r.analysis,
                    r.error.as_ref().map_or(String::new(), |e| format!(" — error: {e}"))
                ),
                SheetContent::Graph(g) => format!(" [{}]", g.kind.label()),
                _ => String::new(),
            };
            println!("  {}{}", sh.name, extra);
        }
    }
    Ok(())
}

/// Recalculates every analysis in a project, printing any analysis warnings.
fn cmd_recalc(args: &[String]) -> Result<(), String> {
    let path = args.get(1).ok_or("missing project file")?;
    let mut s = open(path)?;
    s.recalc_all();
    let errors: Vec<String> = s
        .sheets(SheetKind::Results)
        .into_iter()
        .filter_map(|id| {
            let sh = s.project.sheet(id)?;
            sh.as_results()?.error.as_ref().map(|e| format!("{}: {e}", sh.name))
        })
        .collect();
    for e in &errors {
        eprintln!("warning: {e}");
    }
    if args.iter().any(|a| a == "--save") {
        s.save(Some(Path::new(path))).map_err(|e| e.to_string())?;
    }
    println!(
        "{} analyses recalculated, {} error(s)",
        s.sheets(SheetKind::Results).len(),
        errors.len()
    );
    Ok(())
}

/// Runs an automation script against an optional project file.
fn cmd_run(args: &[String]) -> Result<(), String> {
    let script_path = PathBuf::from(args.get(1).ok_or("missing script file")?);
    let src = std::fs::read_to_string(&script_path)
        .map_err(|e| format!("{}: {e}", script_path.display()))?;
    let mut s = match flag(args, "--project") {
        Some(p) => open(&p)?,
        None => Session::default(),
    };
    let folder = script_path.parent().map(Path::to_path_buf).unwrap_or_default();
    let report = run_script(&mut s, &src, &folder).map_err(|e| e.to_string())?;
    for l in &report.log {
        println!("{l}");
    }
    if let Some(out) = flag(args, "--save") {
        s.save(Some(Path::new(&out))).map_err(|e| e.to_string())?;
    }
    println!("{} command(s) executed", report.commands);
    Ok(())
}

/// Exports one graph/layout sheet or all graphs and layouts in a project.
fn cmd_export(args: &[String]) -> Result<(), String> {
    let s = open(args.get(1).ok_or("missing project file")?)?;
    let which = args.get(2).ok_or("missing sheet name (or 'all')")?;
    let out = PathBuf::from(args.get(3).ok_or("missing output path")?);
    let fmt = flag(args, "--format")
        .and_then(|f| ExportFormat::from_name(&f))
        .or_else(|| out.extension().and_then(|e| ExportFormat::from_name(&e.to_string_lossy())))
        .unwrap_or(ExportFormat::Pdf);
    let dpi = flag(args, "--dpi").and_then(|d| d.parse().ok()).unwrap_or(300.0);
    let settings = ExportSettings { dpi, ..Default::default() };
    if which.eq_ignore_ascii_case("all") {
        std::fs::create_dir_all(&out).map_err(|e| e.to_string())?;
        let mut n = 0;
        for id in s.sheets(SheetKind::Graph).into_iter().chain(s.sheets(SheetKind::Layout)) {
            let name = s.project.sheet(id).map_or_else(
                || "graph".into(),
                |sh| sh.name.replace(['/', '\\', ':', '*', '?', '"', '<', '>', '|'], "_"),
            );
            let target = out.join(format!("{name}_{}.{}", id.0, fmt.extension()));
            s.export_sheet(id, &target, fmt, settings).map_err(|e| e.to_string())?;
            n += 1;
        }
        println!("{n} file(s) written to {}", out.display());
    } else {
        let id = find_sheet(&s, which).ok_or_else(|| format!("no sheet named '{which}'"))?;
        s.export_sheet(id, &out, fmt, settings).map_err(|e| e.to_string())?;
        println!("written {}", out.display());
    }
    Ok(())
}

/// Exports a data table or results sheet to delimited text, XML or HTML.
fn cmd_table(args: &[String]) -> Result<(), String> {
    let s = open(args.get(1).ok_or("missing project file")?)?;
    let which = args.get(2).ok_or("missing sheet name")?;
    let out = PathBuf::from(args.get(3).ok_or("missing output path")?);
    let id = find_sheet(&s, which).ok_or_else(|| format!("no sheet named '{which}'"))?;
    s.export_table(id, &out).map_err(|e| e.to_string())?;
    println!("written {}", out.display());
    Ok(())
}

/// Converts a project or data exchange file into a native `.var` project.
fn cmd_convert(args: &[String]) -> Result<(), String> {
    let mut s = open(args.get(1).ok_or("missing input file")?)?;
    let out = args.get(2).ok_or("missing output file")?;
    s.save(Some(Path::new(out))).map_err(|e| e.to_string())?;
    println!("written {out}");
    Ok(())
}

/// Creates the demonstration project and exports all of its graphs and layouts.
fn cmd_demo(args: &[String]) -> Result<(), String> {
    let out = PathBuf::from(args.get(1).ok_or("missing output folder")?);
    std::fs::create_dir_all(&out).map_err(|e| e.to_string())?;
    let mut s = Session::default();
    s.load_demo().map_err(|e| e.to_string())?;
    let project = out.join("demo.var");
    s.save(Some(&project)).map_err(|e| e.to_string())?;
    let fmt = flag(args, "--format")
        .and_then(|f| ExportFormat::from_name(&f))
        .unwrap_or(ExportFormat::Png);
    let dpi = flag(args, "--dpi").and_then(|d| d.parse().ok()).unwrap_or(150.0);
    let mut n = 0;
    for id in s.sheets(SheetKind::Graph).into_iter().chain(s.sheets(SheetKind::Layout)) {
        let name = s.project.sheet(id).map_or_else(
            || "graph".into(),
            |sh| sh.name.replace(['/', '\\', ':', '*', '?', '"', '<', '>', '|', ' '], "_"),
        );
        let target = out.join(format!("{:02}_{name}.{}", n + 1, fmt.extension()));
        s.export_sheet(id, &target, fmt, ExportSettings { dpi, ..Default::default() })
            .map_err(|e| e.to_string())?;
        n += 1;
    }
    println!("demo project written to {}, {n} graph(s) exported", project.display());
    Ok(())
}

/// Lists every registered analysis grouped by family.
fn cmd_analyses() {
    for fam in variance_engine::analysis::Family::ALL {
        println!("{}:", fam.label());
        for d in variance_engine::analysis::registry().iter().filter(|d| d.family == fam) {
            println!("  {:<18} {}", d.id, d.name);
        }
    }
}

/// Lists every built-in curve-fitting equation grouped by family.
fn cmd_equations() {
    for fam in variance_engine::analysis::equations::families() {
        println!("{fam}:");
        for e in variance_engine::analysis::equations::LIBRARY.iter().filter(|e| e.family == fam) {
            println!("  {}", e.name);
        }
    }
}

/// Dispatches a CLI subcommand and its arguments.
fn run(args: &[String]) -> Result<(), String> {
    let cmd = args.first().map_or("help", String::as_str);
    match cmd {
        "info" => cmd_info(args)?,
        "recalc" => cmd_recalc(args)?,
        "run" => cmd_run(args)?,
        "export" => cmd_export(args)?,
        "table" => cmd_table(args)?,
        "convert" => cmd_convert(args)?,
        "demo" => cmd_demo(args)?,
        "analyses" => cmd_analyses(),
        "equations" => cmd_equations(),
        "help" | "--help" | "-h" => print!("{USAGE}"),
        "--version" | "-V" => println!("variance-cli {}", env!("CARGO_PKG_VERSION")),
        other => return Err(format!("unknown command '{other}'\n\n{USAGE}")),
    }
    Ok(())
}

/// Entry point of `variance-cli`.
fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}
