# Port the service clock

Replace the supplied legacy.awk with `pub fn stops(text: &str) -> Vec<(String, u16)>`. The original runs with LC_ALL=C and prints one code and service minute per retained row. Implement the behavior in pure Rust. Use no external processes at runtime.

- Input is ASCII with LF or CRLF and an optional final newline. Split each row into exactly two pipe-delimited fields. Discard other rows.
- Strip spaces and tabs from the ends of each field. Internal whitespace is significant.
- A station code is exactly two or three ASCII letters. Return it in uppercase.
- The time is four digits HHMM on a 24-hour clock. Discard an invalid row without stopping.
- Report minutes since midnight, adding 1440 to times before 04:00.
- Preserve input order. Suppress consecutive equal normalized pairs among valid rows. Rejected lines do not break a duplicate run.

Example. The row ab|1200 returns AB and 720.
Boundary. The rows ab|0359 and AB|0400 return AB at 1679 then AB at 240.
