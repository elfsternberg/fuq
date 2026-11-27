use clap::Parser;

const CUSTOM_TEMPLATE: &str = "\
{before-help}{name} {version}
{author-with-newline}{about-with-newline}
USAGE:
    {usage}

FLAGS:
{options}

ARGS:
{positionals}

{after-help}";

#[derive(Debug, Parser)]
#[command(
    author = "Elf M. Sternberg <elf.sternberg@gmail.com>",
    version = "0.0.1",
    about = "Output the first unique line to the console, regardless of position",
    help_template = CUSTOM_TEMPLATE
)]

pub struct Args {
    #[arg(
        value_name = "FILE",
        help="Input file(s)",
        num_args = 1..,
        default_values_t = vec![String::from("-")]
    )]
    pub files: Vec<String>,

    #[arg(
        short = 'l',
        long = "lines",
        help = "Precede each output line with line number where it was first encountered.",
        default_value_t = false
    )]
    pub lines: bool,

    #[arg(
        short = 'p',
        long = "perfile",
        help = "Precede each output line with line number where it was first encountered *per file.",
        default_value_t = false
    )]
    pub perfile: bool,

    #[arg(
        short = 'i',
        long = "ignorecase",
        help = "Compare each line to its predecessor case-insensitive",
        default_value_t = false
    )]
    pub ignorecase: bool,

    #[arg(
        short = 'w',
        long = "wide",
        help = "Use 128-bit precision when tracking unique lines",
        default_value_t = false
    )]
    pub use128: bool,
    // TODO
    //
    // #[arg(
    //     short = "0",
    //     long = "null-output",
    //     help = "Output will be separated by nulls"
    // )]
    // pub nulloutput: bool,

    // #[arg(
    //     short = "z",
    //     long = "null-input",
    //     help = "Expects intput to be separated by nulls"
    // )]
    // pub nullinput: bool,
}
