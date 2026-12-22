use openflash_core::version::{RUNTIME_NAME, VERSION};

fn main() {
    println!("{RUNTIME_NAME} {VERSION}");
    if let Err(err) = openflash_runtime::run() {
        eprintln!("openflash: {err}");
        std::process::exit(1);
    }
}
