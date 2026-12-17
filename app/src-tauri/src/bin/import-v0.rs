//! Imports the Chronox v0 history into a Chronox database.
//! Usage: `import-v0 <v0.db> <chronox.db>`; work on copies.

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    std::process::exit(chronox_lib::import_v0_cli(&args));
}
