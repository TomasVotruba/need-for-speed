use std::path::Path;
use std::path::PathBuf;

use php_parser::visitor::dumper::Dumper;
use php_parser::{Arena, Config, parse, version::Version};
use rayon::prelude::*;
use walkdir::WalkDir;

const USAGE: &str = "usage: rector-php-parser-in-rust <parallel|single|dump> <dir|file>";

fn main() {
    let mut args = std::env::args().skip(1);
    let mode = args.next().expect(USAGE);
    let root = args.next().expect(USAGE);

    if mode == "dump" {
        dump_one(&root);
        return;
    }

    let files = collect_php_files(&root);

    let (parsed, with_errors) = match mode.as_str() {
        "parallel" => files
            .into_par_iter()
            .map_init(Arena::new, |arena, path| {
                (1usize, usize::from(parse_one(arena, &path)))
            })
            .reduce(|| (0, 0), |a, b| (a.0 + b.0, a.1 + b.1)),
        "single" => {
            let mut arena = Arena::new();
            files.iter().fold((0, 0), |(n, e), path| {
                (n + 1, e + usize::from(parse_one(&mut arena, path)))
            })
        }
        other => panic!("unknown mode {other:?}; {USAGE}"),
    };

    println!("[{mode}] parsed {parsed} files ({with_errors} with parse errors)");
}

fn config() -> Config {
    Config {
        version: Some(Version::new(8, 3)),
    }
}

fn collect_php_files(root: &str) -> Vec<PathBuf> {
    WalkDir::new(root)
        .into_iter()
        .filter_map(Result::ok)
        .filter(|entry| entry.file_type().is_file())
        .map(walkdir::DirEntry::into_path)
        .filter(|path| path.extension().is_some_and(|ext| ext == "php"))
        .collect()
}

fn dump_one(path: &str) {
    let contents = std::fs::read(path).unwrap_or_default();
    let arena = Arena::new();
    let result = parse(&arena, &contents, config()).expect("supported version");
    if let Some(root) = &result.root {
        print!("{}", Dumper::new().dump(root));
    }
}

fn parse_one(arena: &mut Arena, path: &Path) -> bool {
    let contents = std::fs::read(path).unwrap_or_default();
    let has_errors = {
        let result = parse(&*arena, &contents, config()).expect("supported version");
        !result.errors.is_empty()
    };
    arena.reset();
    has_errors
}
