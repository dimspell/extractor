use dispel_core::Extractor;
use dispel_core::references::save_file::SaveFile;
use std::{env, fs, process};

fn check(path: &str) -> bool {
    let original = fs::read(path).unwrap();
    println!("File: {}, size: {}", path, original.len());

    let save = SaveFile::parse(&original).unwrap();
    println!("  Journal entries: {}", save.journal.main.len());

    let mut output = Vec::new();
    SaveFile::to_writer(&[save], &mut output).unwrap();

    if original.len() != output.len() {
        println!(
            "  Size mismatch: original={} output={}",
            original.len(),
            output.len()
        );
        return false;
    }

    let mismatches: Vec<usize> = (0..original.len())
        .filter(|&index| original[index] != output[index])
        .collect();
    if mismatches.is_empty() {
        println!("  All {} bytes match", original.len());
        return true;
    }

    println!("  {} mismatches (showing first 10):", mismatches.len());
    for &index in mismatches.iter().take(10) {
        println!(
            "    byte {}: orig={:02x} out={:02x}",
            index, original[index], output[index]
        );
    }
    false
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let paths: Vec<String> = if args.len() > 1 {
        args[1..].to_vec()
    } else {
        vec!["0.sav".to_string()]
    };

    let mut all_match = true;
    for path in &paths {
        all_match &= check(path);
        println!();
    }
    if !all_match {
        process::exit(1);
    }
}
