//! `pycheck MODULE`: runs one of the translated checks.

fn main() {
    let name = std::env::args().nth(1).unwrap_or_default();
    let run = move || {
        pystd::register();
        np::register();
        pydantic::register();
        let r = match &*name {
            "arrays" => pycheck::arrays::run(),
            "language" => pycheck::language::run(),
            "library" => pycheck::library::run(),
            "models" => pycheck::models::run(),
            "regex" => pycheck::regex::run(),
            "values" => pycheck::values::run(),
            _ => panic!("no such check: {name}"),
        };
        if let Err(e) = r {
            eprintln!("{e}");
            std::process::exit(1);
        }
    };
    let worker = std::thread::Builder::new().stack_size(1 << 28).spawn(run).expect("a thread");
    if worker.join().is_err() {
        std::process::exit(2);
    }
}
