use ara1879::{analyze_str, demo_text, grafico_svg, web, AGENT};
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(|s| s.as_str()) {
        None | Some("demo") => print!("{}", demo_text()),
        Some("--version") => println!("{} 1.0.0", AGENT),
        Some("plan") => {
            let text = std::fs::read_to_string(&args[1]).expect("read example json");
            println!("{}", analyze_str(&text).expect("parse json").to_json());
        }
        Some("grafico") => {
            if let Some(path) = args.get(1) {
                std::fs::write(path, grafico_svg()).expect("write grafico");
            } else { print!("{}", grafico_svg()); }
        }
        Some("serve") => web::serve(),
        _ => { eprintln!("usage: demo | plan <file.json> | grafico [file.svg] | serve | --version");
               std::process::exit(2); }
    }
}
