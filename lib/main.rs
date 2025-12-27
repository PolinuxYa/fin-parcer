// src/main.rs
use std::fs::File;
use transaction_parser::*;

fn main() -> Result<()> {
    // Пример 1: Чтение CSV файла
    let mut csv_file = File::open("sample.csv")?;
    let csv_records = CsvParser::parse(&mut csv_file)?;
    println!("Прочитано {} записей из CSV", csv_records.len());

    // Пример 2: Запись в бинарный формат
    let mut bin_file = File::create("22.bin")?;
    BinSerializer::write(&csv_records, &mut bin_file)?;
    println!("Записано в бинарный формат");

    // Пример 3: Конвертация с использованием функций из lib.rs
    //convert_format("input.txt", "output.csv", Format::Text, Format::Csv)?;

    // Пример 4: Использование утилитарных методов
    let records = read_from_file("sample.bin", Format::Binary)?;
    write_to_file(&records, "output.txt", Format::Text)?;

    Ok(())
}

// Перепишите функцию без использования трейта Parser
fn convert_format(
    input_path: &str,
    output_path: &str,
    input_format: Format,
    output_format: Format,
) -> Result<()> {
    let mut input = File::open(input_path)?;
    let records = parse_from_reader(&mut input, input_format)?;

    let mut output = File::create(output_path)?;
    write_to_writer(&records, &mut output, output_format)?;

    println!("Конвертация завершена: {} -> {}", input_path, output_path);
    Ok(())
}

// Дополнительные утилитарные функции
fn read_from_file<P: AsRef<std::path::Path>>(
    path: P,
    format: Format,
) -> Result<Vec<TransactionRecord>> {
    let mut file = File::open(path)?;
    parse_from_reader(&mut file, format)
}

fn write_to_file<P: AsRef<std::path::Path>>(
    records: &[TransactionRecord],
    path: P,
    format: Format,
) -> Result<()> {
    let mut file = File::create(path)?;
    write_to_writer(records, &mut file, format)
}
