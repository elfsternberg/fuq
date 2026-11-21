pub mod args;
pub mod first;
use args::Args;
use first::First;

use std::error::Error;
use std::fs::File;
use std::io::{self, BufRead, BufReader};

use unicase::UniCase;

type FunqResult<T> = Result<T, Box<dyn Error>>;

#[derive(Clone, Copy)]
pub struct Flags {
    case_insensitive: bool,
    lines: bool,
}

pub fn open(filename: &str) -> FunqResult<Box<dyn BufRead>> {
    Ok(match filename {
        "-" => Box::new(BufReader::new(io::stdin())),
        _ => Box::new(BufReader::new(File::open(filename)?)),
    })
}

struct FirstUnique {
    record: First,
    flags: Flags,
}

impl FirstUnique {
    pub fn new(flags: &Flags, record: First) -> Self {
        FirstUnique {
            record,
            flags: flags.to_owned(),
        }
    }

    pub fn run(&mut self, mut reader: impl BufRead) -> FunqResult<()> {
        let mut lines = 0;
        let mut line = String::new();

        let printer = if self.flags.lines {
            |s: &str, c: i32| {
                print!("{:>4} {}", c, s);
            }
        } else {
            |s: &str, _c: i32| print!("{}", s)
        };

        while reader.read_line(&mut line)? != 0 {
            lines += 1;
            let unique = if self.flags.case_insensitive {
                self.record
                    .first(UniCase::new(&line).to_folded_case().as_bytes())
            } else {
                self.record.first(line.as_bytes())
            };

            if unique {
                printer(&line, lines);
            }
            line.clear();
        }
        Ok(())
    }
}

pub fn run(args: Args) -> FunqResult<()> {
    let flags = Flags {
        case_insensitive: args.ignorecase,
        lines: args.lines,
    };

    let hasher = First::new(args.use128);
    let mut first_unique = FirstUnique::new(&flags, hasher);

    if args.files.is_empty() {
        let mut filehandle = Box::new(BufReader::new(io::stdin()));
        first_unique.run(&mut filehandle)?;
    } else {
        for filename in args.files {
            let filehandle = open(&filename)?;
            first_unique.run(filehandle)?;
        }
    }
    Ok(())
}
