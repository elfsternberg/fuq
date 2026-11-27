# fuq - First Unique

A variant of the Unix `uniq` command that prints unique lines from a file without needing them to be
sorted first. `fuq` can handle unicode with case-folding, and has an option to print the line number
where the first incidence of a line occurred. Sorting is a form of data loss, and often knowing
where the line was *first* encountered is extremely useful.

`fuq` uses a HashSet internally to track lines seen, so the possibility of a hash collision, and
thereby a missed unique line, is always possible.  `fuq` provides both 64-bit and 128-bit hash
comparison algorithms:

64-bit key:

|Number of Hashed Items (\(k\))|Approximate Collision Probability|Odds (1 in \(X\))|
| :---                         | :---                            | :---            |
|1,000 (\(10^{3}\))|\(2.71 \times 10^{-14}\)|1 in 36.9 trillion|
|1,000,000 (\(10^{6}\))|\(2.71 \times 10^{-8}\)|1 in 36.9 million|
|10,000,000 (\(10^{7}\))|\(2.71 \times 10^{-6}\)|1 in 369,000|
|100,000,000 (\(10^{8}\))|\(0.027\%\)|(\(2.71 \times 10^{-4}\))|1 in 3,690|

128-bit key (using `--wide` flag):

| Number of Hashed Items (\(k\))                 | Approximate Collision Probability (\(p\)) | Odds (1 in \(X\))            |
| :---                                           | :---:                                     | ---:                         |
| \(10^{9}\) (1 billion) | \(1.47 \times 10^{-21}\) | 1 in \(6.81 \times 10^{20}\) |
| \(10^{12}\) (1 trillion)                       | \(1.47 \times 10^{-15}\)                  | 1 in \(6.81 \times 10^{14}\) |
| \(8.25 \times 10^{14}\) (~825 trillion)        | \(1.00 \times 10^{-9}\)                   | 1 in 1 billion               |
| \(10^{15}\) (1 quadrillion)                    | \(1.47 \times 10^{-9}\)                   | 1 in \(6.81 \times 10^{8}\)  |
| \(2.17 \times 10^{19}\) (\(\approx 2^{64.2}\)) | \(0.50\) (50%)                            | 1 in 2                       |

