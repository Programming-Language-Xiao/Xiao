use std::{env, fs, process};

use xiao_source::SourceFile;

fn main() {
    let mut failed = false;
    for path in env::args().skip(1) {
        let source = SourceFile::new(fs::read_to_string(&path).expect("fixture UTF-8"));
        let parsed = xiao_syntax::parse(&source);
        println!("{path}: diagnostics={}", parsed.diagnostics.len());
        for diagnostic in &parsed.diagnostics {
            eprintln!("{diagnostic:?}");
        }
        failed |= !parsed.diagnostics.is_empty();
    }
    process::exit(i32::from(failed));
}
