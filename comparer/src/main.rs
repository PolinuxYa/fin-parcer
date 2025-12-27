use clap::{Parser, ValueEnum};
use parser::{parse_from_reader, Format, TransactionRecord};
use std::fs::File;
use std::io::{self};
use std::path::PathBuf;

/// CLI tool for comparing transaction files in different formats
#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// First file to compare
    file1: PathBuf,

    /// Format of first file
    #[arg(value_enum)]
    format1: FormatArg,

    /// Second file to compare
    file2: PathBuf,

    /// Format of second file
    #[arg(value_enum)]
    format2: FormatArg,

    /// Show detailed differences
    #[arg(short, long)]
    verbose: bool,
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

fn load_records(
    path: &PathBuf,
    format: Format,
) -> Result<Vec<TransactionRecord>, Box<dyn std::error::Error>> {
    let mut reader: Box<dyn io::Read> = Box::new(File::open(path)?);
    let records = parse_from_reader(&mut reader, format)?;
    Ok(records)
}

fn compare_records(records1: &[TransactionRecord], records2: &[TransactionRecord], verbose: bool) {
    // Простой алгоритм сравнения без HashSet
    let mut only_in_file1 = Vec::new();
    let mut only_in_file2 = Vec::new();
    let mut common_count = 0;

    // Проверяем каждую запись из первого файла
    for record1 in records1 {
        if records2
            .iter()
            .any(|record2| records_equal(record1, record2))
        {
            common_count += 1;
        } else {
            only_in_file1.push(record1);
        }
    }

    // Проверяем каждую запись из второго файла
    for record2 in records2 {
        if !records1
            .iter()
            .any(|record1| records_equal(record1, record2))
        {
            only_in_file2.push(record2);
        }
    }

    println!("Comparison Results:");
    println!("===================");
    println!("Total records in file 1: {}", records1.len());
    println!("Total records in file 2: {}", records2.len());
    println!("Common records: {}", common_count);
    println!("Records only in file 1: {}", only_in_file1.len());
    println!("Records only in file 2: {}", only_in_file2.len());

    if only_in_file1.is_empty() && only_in_file2.is_empty() {
        println!("\nFiles are identical!");
    } else {
        println!("\n❌ Files are different!");

        if verbose && !only_in_file1.is_empty() {
            println!("\nRecords only in file 1:");
            for record in only_in_file1.iter().take(10) {
                println!(
                    "  TX_ID: {}, Description: {}",
                    record.tx_id, record.description
                );
            }
            if only_in_file1.len() > 10 {
                println!("  ... and {} more", only_in_file1.len() - 10);
            }
        }

        if verbose && !only_in_file2.is_empty() {
            println!("\nRecords only in file 2:");
            for record in only_in_file2.iter().take(10) {
                println!(
                    "  TX_ID: {}, Description: {}",
                    record.tx_id, record.description
                );
            }
            if only_in_file2.len() > 10 {
                println!("  ... and {} more", only_in_file2.len() - 10);
            }
        }
    }
}

/// Функция для сравнения двух записей
fn records_equal(r1: &TransactionRecord, r2: &TransactionRecord) -> bool {
    r1.tx_id == r2.tx_id
        && r1.tx_type == r2.tx_type
        && r1.from_user_id == r2.from_user_id
        && r1.to_user_id == r2.to_user_id
        && r1.amount == r2.amount
        && r1.timestamp == r2.timestamp
        && r1.status == r2.status
        && r1.description == r2.description
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();

    // Загружаем записи из обоих файлов
    let records1 = load_records(&args.file1, args.format1.into())?;
    let records2 = load_records(&args.file2, args.format2.into())?;

    // Сравниваем записи
    compare_records(&records1, &records2, args.verbose);

    Ok(())
}
