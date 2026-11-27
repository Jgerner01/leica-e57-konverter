//! Zweck: Unveränderte Float32-Rohdistanzen zum unabhängigen Decodervergleich ausgeben.
//! Hardware: RTC360 / Windows-PC. Autor: Codex für Johann Gerner.
use std::{
    fs::OpenOptions,
    io::{BufWriter, Write},
    path::PathBuf,
};

fn main() -> Result<(), String> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if args.len() != 2 {
        return Err("Aufruf: range_decoder_probe <Slice.scan> <neue Rohdatei>".into());
    }
    let slice = rtc360_core::scv6::decode_scan_slice(&PathBuf::from(&args[0]))?;
    let file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&args[1])
        .map_err(|e| e.to_string())?;
    let mut output = BufWriter::new(file);
    for value in slice.ranges {
        output
            .write_all(&value.to_le_bytes())
            .map_err(|e| e.to_string())?;
    }
    output.flush().map_err(|e| e.to_string())
}
