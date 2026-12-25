use std::hint::black_box;
use std::time::{Duration, Instant};

const ROUNDS: usize = 9;
const SAMPLE: Duration = Duration::from_millis(4);
const WINDOW: usize = 512;

const LINES: [&str; 16] = [
    "",
    "    }",
    "}",
    "    let mut @ = @.@();",
    "    for (@, @) in @.iter().zip(&@) {",
    "        if @ == @ && !@.is_empty() {",
    "            return Some(@ + 1);",
    "        self.@.push(@);",
    "pub fn @(@: &[u8], @: usize) -> Option<usize> {",
    "    #[inline]",
    "    assert_eq!(@(b\"@\", @), Ok(@));",
    "impl @ for @ {",
    "use crate::@::{@, @};",
    "    match @.@(@)? {",
    "        @ => @.@(|@| @ * 2),",
    "const @: u32 = 0x@;",
];

const WORDS: [&str; 24] = [
    "at", "block", "buffer", "count", "end", "error", "first", "found", "hay", "index", "key",
    "last", "len", "line", "name", "needle", "next", "offset", "place", "rest", "start", "text",
    "value", "word",
];

struct Random(u64);

impl Random {
    fn pick<T: Copy>(&mut self, from: &[T]) -> T {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        from[(self.0 >> 32) as usize % from.len()]
    }
}

fn source(len: usize) -> Vec<u8> {
    let mut random = Random(0x9e37_79b9_7f4a_7c15);
    let mut text = String::with_capacity(len + 256);
    while text.len() < len {
        for (i, part) in random.pick(&LINES).split('@').enumerate() {
            if i > 0 {
                text.push_str(random.pick(&WORDS));
            }
            text.push_str(part);
        }
        text.push('\n');
    }
    text.truncate(len);
    text.into_bytes()
}

fn sample(run: &impl Fn() -> usize, count: u32) -> Duration {
    let start = Instant::now();
    for _ in 0..count {
        black_box(run());
    }
    start.elapsed()
}

fn repeats(run: &impl Fn() -> usize) -> u32 {
    let mut count = 1;
    while sample(run, count) < SAMPLE && count < 1 << 24 {
        count *= 2;
    }
    count
}

fn time(nanos: f64) -> String {
    if nanos < 1e3 {
        format!("{nanos:.1} ns")
    } else if nanos < 1e6 {
        format!("{:.2} us", nanos / 1e3)
    } else {
        format!("{:.3} ms", nanos / 1e6)
    }
}

fn row(name: &str, ours: impl Fn() -> usize, theirs: impl Fn() -> usize) {
    assert_eq!(ours(), theirs(), "{name}");
    let (count, other) = (repeats(&ours), repeats(&theirs));
    let mut best = [f64::MAX; 2];
    for round in 0..ROUNDS {
        for side in [round % 2, 1 - round % 2] {
            let (time, count) = if side == 0 {
                (sample(&ours, count), count)
            } else {
                (sample(&theirs, other), other)
            };
            best[side] = best[side].min(time.as_secs_f64() * 1e9 / f64::from(count));
        }
    }
    let [ours, theirs] = best;
    println!(
        "| {name} | {} | {} | {:.2} |",
        time(ours),
        time(theirs),
        theirs / ours
    );
}

macro_rules! compare {
    ($name:expr, $library:ident, $run:expr) => {{
        let ours = {
            use haymdall as $library;
            $run
        };
        let theirs = {
            use memchr as $library;
            $run
        };
        row(&$name, ours, theirs);
    }};
}

fn forward(hay: &[u8], find: impl Fn(&[u8]) -> Option<usize>) -> usize {
    let (mut at, mut sum) = (0, 0);
    while let Some(i) = find(&hay[at..]) {
        at += i + 1;
        sum += at;
    }
    sum
}

fn backward(hay: &[u8], find: impl Fn(&[u8]) -> Option<usize>) -> usize {
    let (mut end, mut sum) = (hay.len(), 0);
    while let Some(i) = find(&hay[..end]) {
        end = i;
        sum += i + 1;
    }
    sum
}

fn many(hay: &[u8], finder: &haymdall::memmem::Finder) -> usize {
    let mut places = [0; 256];
    let (mut at, mut sum) = (0, 0);
    loop {
        let (found, next) = finder.find_many(hay, at, &mut places);
        if found == 0 {
            return sum;
        }
        sum += places[..found].iter().map(|place| place + 1).sum::<usize>();
        at = next;
    }
}

fn short() {
    for len in [8, 16, 32, 64, 128, 256, 1024] {
        let mut hay = vec![b'x'; len];
        hay[len - 1] = b'\n';
        let hay = &hay[..];
        compare!(format!("memchr, last of {len} bytes"), library, || {
            library::memchr(b'\n', black_box(hay)).unwrap()
        });
    }
    for len in [16, 32, 64, 128, 256, 1024] {
        let mut hay = vec![b'x'; len];
        hay[len - 6..].copy_from_slice(b"needle");
        let hay = &hay[..];
        compare!(format!("Finder, end of {len} bytes"), library, {
            let finder = library::memmem::Finder::new(b"needle");
            move || finder.find(black_box(hay)).unwrap()
        });
    }
}

fn bytes(size: &str, hay: &[u8]) {
    for (name, n) in [("newline", b'\n'), ("Q", b'Q')] {
        compare!(format!("memchr, {name}, {size}"), library, || {
            forward(black_box(hay), |rest| library::memchr(n, rest))
        });
    }
    compare!(format!("memchr2, braces, {size}"), library, || {
        forward(black_box(hay), |rest| library::memchr2(b'{', b'}', rest))
    });
    compare!(format!("memchr3, X Y Z, {size}"), library, || {
        forward(black_box(hay), |rest| {
            library::memchr3(b'X', b'Y', b'Z', rest)
        })
    });
    for (name, n) in [("newline", b'\n'), ("Q", b'Q')] {
        compare!(format!("memrchr, {name}, {size}"), library, || {
            backward(black_box(hay), |rest| library::memrchr(n, rest))
        });
    }
    row(
        &format!("count, newline, {size}"),
        || haymdall::count(b'\n', black_box(hay)),
        || memchr::memchr_iter(b'\n', black_box(hay)).count(),
    );
}

fn substrings(size: &str, hay: &[u8]) {
    for needle in [
        "impl",
        "needle",
        "return Some",
        "flag{absent}",
        "for (value, line) in rest.iter()",
    ] {
        compare!(format!("Finder, `{needle}`, {size}"), library, {
            let finder = library::memmem::Finder::new(needle.as_bytes());
            move || forward(black_box(hay), |rest| finder.find(rest))
        });
    }
    compare!(
        format!("Finder, `impl`, {size} in windows of {WINDOW}"),
        library,
        {
            let finder = library::memmem::Finder::new(b"impl");
            move || {
                black_box(hay)
                    .chunks(WINDOW)
                    .filter_map(|window| finder.find(window))
                    .sum()
            }
        }
    );
    for needle in ["impl", "needle"] {
        let ours = haymdall::memmem::Finder::new(needle.as_bytes());
        let theirs = memchr::memmem::Finder::new(needle.as_bytes());
        row(
            &format!("find_many, `{needle}`, {size}"),
            || many(black_box(hay), &ours),
            || {
                theirs
                    .find_iter(black_box(hay))
                    .map(|place| place + 1)
                    .sum()
            },
        );
    }
}

fn main() {
    println!("| Search | haymdall | memchr | Speed |");
    println!("| --- | ---: | ---: | ---: |");
    short();
    let text = source(32 << 20);
    for (size, len) in [
        ("16 KiB", 16 << 10),
        ("1 MiB", 1 << 20),
        ("32 MiB", 32 << 20),
    ] {
        bytes(size, &text[..len]);
        substrings(size, &text[..len]);
    }
}
