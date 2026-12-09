use std::{fs, io, path::PathBuf};

use anyhow::Context;
use clap::Parser;
use toml::Value;

/// Read a value out of a TOML (or JSON) document by its dotted path.
#[derive(Parser, Debug)]
#[command(version)]
struct Cli {
    /// Dotted path to the value, such as `package.version`; `.` is the whole document
    pattern: String,

    /// File to read; standard input when omitted
    #[arg(short, long)]
    file: Option<PathBuf>,

    /// Format of the input
    #[arg(short, long, default_value = "toml")]
    input: Format,

    /// Format of the output
    #[arg(short, long, default_value = "toml")]
    output: Format,

    /// Print a string without quotes or escapes
    #[arg(short, long)]
    raw: bool,

    /// Indent JSON output
    #[arg(short, long)]
    pretty: bool,

    #[cfg(feature = "syntax-highlighting")]
    #[arg(short, long, default_value = "auto")]
    color: clap::ColorChoice,
}

#[derive(Debug, Copy, Clone, clap::ValueEnum)]
enum Format {
    Toml,
    Json,
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    let input = match &cli.file {
        Some(path) => {
            fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?
        }
        None => io::read_to_string(io::stdin())?,
    };
    let document: Value = match cli.input {
        Format::Toml => toml::from_str(&input)?,
        Format::Json => serde_json::from_str(&input)?,
    };
    let value = tq::extract_pattern(&document, &cli.pattern)?;

    if let (true, Value::String(s)) = (cli.raw, value) {
        println!("{s}");
        return Ok(());
    }

    let output = match (cli.output, value) {
        (Format::Toml, Value::Table(table)) if !table.is_empty() => toml::to_string(table)?,
        (Format::Toml, value) => value.to_string(),
        (Format::Json, value) if cli.pretty => serde_json::to_string_pretty(&to_json(value))?,
        (Format::Json, value) => serde_json::to_string(&to_json(value))?,
    };
    let output = output.trim_end();

    #[cfg(feature = "syntax-highlighting")]
    if !cli.raw {
        match cli.color {
            clap::ColorChoice::Auto => {}
            clap::ColorChoice::Never => console::set_colors_enabled(false),
            clap::ColorChoice::Always => console::set_colors_enabled(true),
        }
        let language = match cli.output {
            Format::Toml => "toml",
            Format::Json => "json",
        };
        let output = format!("{output}\n");
        bat::PrettyPrinter::new()
            .colored_output(console::colors_enabled())
            .language(language)
            .input_from_bytes(output.as_bytes())
            .print()?;
        return Ok(());
    }

    println!("{output}");
    Ok(())
}

/// JSON has no datetimes and no NaN or infinity, so those become the strings
/// TOML writes for them; serde would otherwise give toml's internal datetime
/// wrapper and `null`.
fn to_json(value: &Value) -> serde_json::Value {
    match value {
        Value::String(s) => s.clone().into(),
        Value::Integer(i) => (*i).into(),
        Value::Float(f) => {
            serde_json::Number::from_f64(*f).map_or_else(|| value.to_string().into(), Into::into)
        }
        Value::Boolean(b) => (*b).into(),
        Value::Datetime(d) => d.to_string().into(),
        Value::Array(items) => items.iter().map(to_json).collect(),
        Value::Table(table) => table.iter().map(|(k, v)| (k.clone(), to_json(v))).collect(),
    }
}
