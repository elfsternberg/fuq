pub mod args;
use args::Args;

use std::collections::HashSet;
use std::error::Error;
use std::fs::File;
use std::hash::{Hash, Hasher};
use std::io::{self, BufRead, BufReader, Write};

use fasthash::MetroHasher;
use unicase::UniCase;

fn hash<T: Hash>(t: &T) -> u64 {
    let mut s = MetroHasher::default();
    t.hash(&mut s);
    s.finish()
}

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
    record: HashSet<u64>,
    flags: Flags,
}

impl FirstUnique {
    pub fn new(flags: &Flags) -> Self {
        FirstUnique {
            record: HashSet::<u64>::new(),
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

        let comparable = if self.flags.case_insensitive {
            |s: &str| hash(&UniCase::new(s).to_folded_case())
        } else {
            |s: &str| hash(&s)
        };

        while reader.read_line(&mut line)? != 0 {
            lines += 1;
            let compared = comparable(&line);
            if self.record.contains(&compared) {
                line.clear();
                continue;
            }
            self.record.insert(compared);
            printer(&line, lines);
            line.clear();
        }
        Ok(())
    }

    fn read_line(
        reader: &mut impl BufRead,
        buffer: &mut Vec<u8>,
        line_terminator: u8,
    ) -> FunqResult<bool> {
        buffer.clear();
        let bytes_read = reader.read_until(b'\n', buffer)?;
        if bytes_read == 0 {
            Ok(false)
        } else {
            let _ = buffer.pop_if(|last| *last == line_terminator);
            Ok(true)
        }
    }

    fn write_line(
        &self,
        writer: &mut impl Write,
        line_out: &mut Vec<u8>,
        line: &[u8],
        count: usize,
    ) -> FunqResult<()> {
        line_out.clear();
        line_out.extend_from_slice(line);
        line_out.push(b'\n');
        writer.write_all(line_out)?;
        Ok(())
    }
}

pub fn run(args: Args) -> FunqResult<()> {
    let flags = Flags {
        case_insensitive: args.ignorecase,
        lines: args.lines,
    };

    let mut first_unique = FirstUnique::new(&flags);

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
