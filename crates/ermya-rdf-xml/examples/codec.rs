use ermya_rdf_xml::{Limits, parse, serialize};
use std::io::Read;
fn main() {
    let args: Vec<_> = std::env::args().collect();
    let mut input = String::new();
    let limits = Limits::default();
    std::io::stdin()
        .lock()
        .take(limits.max_bytes as u64 + 1)
        .read_to_string(&mut input)
        .unwrap();
    let result = parse(&input, args.get(2).map(String::as_str), limits).and_then(|triples| {
        if args.get(1).is_some_and(|mode| mode == "serialize") {
            serialize(&triples, limits)
        } else {
            Ok(triples
                .iter()
                .map(|triple| format!("{triple} .\n"))
                .collect())
        }
    });
    match result {
        Ok(output) => print!("{output}"),
        Err(error) => {
            eprintln!("{error}");
            std::process::exit(1);
        }
    }
}
