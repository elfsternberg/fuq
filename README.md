# fuq - First Unique

![Language: Rust](https://img.shields.io/badge/language-Rust-green)
![Topic: Study](https://img.shields.io/badge/topic-Study-red)
#[Topic: Command-Line Tools](https://img.shields.io/badge/topic-CLI-green)

`fuq` is a variant of the Unix `uniq` command that prints unique lines from a file without needing
them to be sorted first. `fuq` can compare lines with or without case-sensitivy, handles unicode
with case-folding, and has an option to print the line number where the first incidence of a line
occurred. 

I've needed this utility for a long time, especially for data-cleaning tasks where you're looking at
an archive with a lot of someone else's AI spew. Sorting is a form of data loss, and often knowing
where the line was *first* encountered is extremely useful, so I wrote this after finishing the
`uniq` chapter of Ken Youens-Clark [Command-Line
Rust](https://www.goodreads.com/en/book/show/60167043-command-line-rust).

## Collision likelihoods:

`fuq` uses a HashSet internally to track lines seen, so the possibility of a hash collision, and
thereby a missed unique line, is always possible. `fuq` provides both 64-bit and 128-bit hash
comparison algorithms. The odds of a collision are pretty low even for the 64-bit variant, but if
you need collisions to be almost impossible, the `--wide` flag will give you those odds, but at the
cost of double the amount of memory. The hash set only grows when it encounters unique lines, and
ten million unique lines would need ~90MB of RAM, double that in `--wide` mode.  Ten *billion* lines
would need 90GB, so there... you might need to choose a different tools.  The datasets I'm working
in are in the "less than a million lines" range, so your mileage may vary.


### 64-bit key:

| Number of Hashed Items (\(k\)) | Approximate Collision Probability| Odds (1 in X)      | 
| :---                           | :---                             | :---               | 
| 1,000 (10^3)                   | 2.71 × 10^-14                    | 1 in 36.9 trillion | 
| 1,000,000 (10^6)               | 2.71 × 10^-8                     | 1 in 36.9 million  | 
| 10,000,000 (10^7)              | 2.71 × 10^-6                     | 1 in 369,000       | 
| 100,000,000 (10^8)             | 0.027% (2.71 × 10^-4)            | 1 in 3,690         | 

### 128-bit key (using `--wide` flag):

| Number of Hashed Items (k)   | Approximate Collision Probability (p) | Odds (1 in X)     | 
| :---                         | :---                                  | :---              | 
| 10^9 (1 billion)             | 1.47 × 10^-21                         | 1 in 6.81 × 10^20 | 
| 10^12 (1 trillion)           | 1.47 × 10^-15                         | 1 in 6.81 × 10^14 | 
| 8.25 × 10^14 (~825 trillion) | 1.00 × 10^-9                          | 1 in 1 billion    | 
| 10^15 (1 quadrillion)        | 1.47 × 10^-9                          | 1 in 6.81 × 10^8  | 
| 2^64 (~2.17 × 10^19)         | 0.50 (50%)                            | 1 in 2            | 

## Disclaimer

No AI was used to write this code, although wherever Github's Copilot gave out useful advice, I have
taken it.

## License

## LICENSE 

The Rust code here came out of my fingers. It's my implementation of `uniq` from Ken Youens-Clark's
book combined with some insights from the Rust coreutils, but that's just what learning is about.
This implementation is licensed under the [MIT license](./docs/LICENSE-MIT.md), a copy of which is
included in the docs folder.

Contributing to this code requires that you also read and honor a [Code of
Conduct](./docs/CODE_OF_CONDUCT.md), the summary of which is "Don't be a jerk."
  
