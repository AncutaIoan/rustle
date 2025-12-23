use std::fmt::{Display, Formatter};
use std::path::PathBuf;

struct CliArgs {
    flags: String,
    pattern: String,
    path: PathBuf,
}

impl Display for CliArgs {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "({}, {}, {})",
            self.flags,
            self.pattern,
            self.path.display()
        )
    }
}


fn main() {
    let mut args = std::env::args();

    let program = args.next().unwrap();

    let flags = args.next().unwrap_or_else(|| usage_and_exit(&program));
    let pattern = args.next().unwrap_or_else(|| usage_and_exit(&program));
    let path = args.next().unwrap_or_else(|| usage_and_exit(&program));

    let args = CliArgs {
        flags,
        pattern,
        path: PathBuf::from(path),
    };

    println!("{}", args);
}

fn usage_and_exit(program: &str) -> ! {
    eprintln!("Usage: {} <flags> <pattern> <path>", program);
    std::process::exit(1);
}