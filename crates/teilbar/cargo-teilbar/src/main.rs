#![forbid(unsafe_code)]

fn main() {
    if let Err(error) = cargo_teilbar::run() {
        eprintln!("cargo teilbar: {error}");
        std::process::exit(1);
    }
}
