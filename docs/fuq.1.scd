FUQ(1)

# NAME

fuq - print the first unique encounter of a line in a text file

# SYNOPSIS

*fuq* [OPTIONS] <file>...

# DESCRIPTION

The fuq utility takes standard Unix text files and records the incidence of each unique
line in the file.  It can handle Unicode, does case-folding reasonably well, and will
print the line number where that first line is encountered.

## OPTIONS

*-l*, *--lines*
	Precede each unique line with the line number where it was first encountered

*-i*, *--ignorecase*
	Record the line's signature after downcasing and normalization

*-w*, *--wide*
	Use 128-bit hash keys to record uniqueness

# LICENSE

Copyright 2026 Elf M. Sternberg

Permission is hereby granted, free of charge, to any person obtaining a copy of this software and
associated documentation files (the “Software”), to deal in the Software without restriction,
including without limitation the rights to use, copy, modify, merge, publish, distribute,
sublicense, and/or sell copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all copies or substantial
portions of the Software.

THE SOFTWARE IS PROVIDED “AS IS”, WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT
NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND
NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES
OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN
CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.

# AUTHORS

Written by Elf M. Sternberg <elf.sternberg@gmail.com>
