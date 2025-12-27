use clap::{Parser, ValueEnum};
use parser::{parse_from_reader, write_to_writer, Format};
use std::fs::File;
use std::io::{self};
use std::path::PathBuf;

/// CLI tool for converting between financial transaction formats
#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// Input file path (use - for stdin)
    #[arg(short, long)]
    input: PathBuf,

    /// Output file path (use - for stdout)
    #[arg(short, long)]
    output: PathBuf,

    /// Input format
    #[arg(short = 'f', long = "from", value_enum)]
    from_format: FormatArg,

    /// Output format
    #[arg(short = 't', long = "to", value_enum)]
    to_format: FormatArg,
}

#[derive(Debug, Clone, ValueEnum)]
enum FormatArg {
    Csv,
    Text,
    Binary,
}

impl From<FormatArg> for Format {
    fn from(val: FormatArg) -> Self {
        match val {
            FormatArg::Csv => Format::Csv,
            FormatArg::Text => Format::Text,
            FormatArg::Binary => Format::Binary,
        }
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();

    // Чтение входных данных
    let input_format: Format = args.from_format.into();
    let mut reader: Box<dyn io::Read> = if args.input.to_string_lossy() == "-" {
        Box::new(io::stdin())
    } else {
        Box::new(File::open(&args.input)?)
    };

    let records = parse_from_reader(&mut reader, input_format)?;

    println!("Successfully parsed {} records", records.len());

    // Запись выходных данных
    let output_format: Format = args.to_format.into();
    let mut writer: Box<dyn io::Write> = if args.output.to_string_lossy() == "-" {
        Box::new(io::stdout())
    } else {
        Box::new(File::create(&args.output)?)
    };

    write_to_writer(&records, &mut writer, output_format)?;

    println!("Successfully converted to {} format", output_format);

    Ok(())
}
