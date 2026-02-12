use crate::cli::OutputFormat;
use serde::Serialize;

pub trait TableRender {
    fn print_table(&self);
}

pub fn display<T: Serialize + TableRender>(data: &T, format: &OutputFormat) {
    match format {
        OutputFormat::Text => data.print_table(),
        OutputFormat::Json => print_json(data),
    }
}

pub fn print_json<T: Serialize>(data: &T) {
    match serde_json::to_string_pretty(data) {
        Ok(json) => println!("{json}"),
        Err(e) => eprintln!("failed to serialize output: {e}"),
    }
}
