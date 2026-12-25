# haymdall

Byte and substring search written in Rust with no dependencies. It finds the first or the last place of one, two, or three bytes, counts the places of a byte, and finds a substring. It reads short haystacks as 64-bit words and longer ones as blocks of bytes. On x86_64 it compares the blocks with AVX2 instructions when the processor has them and with SSE2 instructions otherwise, and the choice at run time is the only `unsafe` code of the crate. On other targets it reads the blocks with loops that the compiler turns into vector instructions.

`memchr`, `memchr2`, `memchr3`, and `memrchr` take the arguments of the functions of the same names in the [memchr](https://crates.io/crates/memchr) crate and return the same places.

`count` is a loop that the compiler turns into vector instructions on every target, so on x86_64 it uses AVX2 only when the build targets an x86-64-v3 CPU, for example with `RUSTFLAGS="-C target-cpu=x86-64-v3"`.

## Installation

```bash
cargo add haymdall
```

## Usage

```rust
use haymdall::memmem::Finder;

fn main() {
    let text = b"user=ctf\nflag{h3ll0}\n";
    assert_eq!(haymdall::memchr(b'\n', text), Some(8));
    assert_eq!(haymdall::memrchr(b'\n', text), Some(20));
    assert_eq!(haymdall::memchr2(b'{', b'}', text), Some(13));
    assert_eq!(haymdall::count(b'\n', text), 2);

    let finder = Finder::new(b"flag{");
    assert_eq!(finder.find(text), Some(9));
    assert_eq!(finder.find(b"no flags here"), None);

    let finder = Finder::new(b"l");
    let mut places = Vec::new();
    let mut batch = [0; 8];
    let mut at = 0;
    loop {
        let (found, next) = finder.find_many(text, at, &mut batch);
        if found == 0 {
            break;
        }
        places.extend_from_slice(&batch[..found]);
        at = next;
    }
    assert_eq!(places, [10, 16, 17]);
}
```

## Contents

| Item                           | Contents                                                                                |
| ------------------------------ | --------------------------------------------------------------------------------------- |
| `memchr`, `memchr2`, `memchr3` | The first place of one, two, or three bytes                                             |
| `memrchr`                      | The last place of a byte                                                                |
| `count`                        | The number of places of a byte                                                          |
| `frequency`                    | A rank of how often a byte occurs in text and source code, higher for more common bytes |
| `memmem::Finder`               | A substring finder that owns its needle, with `find`, `needle`, and `find_many`, which writes the next places of the needle from an offset into a slice, places that overlap included, and returns how many it wrote, 0 once none is left, and the offset where the next call goes on |

An empty needle matches at 0, and a needle longer than the haystack matches nowhere. [docs/architecture.md](https://github.com/riya-amemiya/haymdall/blob/main/docs/architecture.md) explains how the searches work.

## Development

```bash
cargo test
cargo bench --bench compare
cargo +nightly fuzz run compare
```

The benchmark times each search with this crate and with memchr and prints both times. The fuzz target runs the same search in both crates and stops when the results differ.

## License

[MIT](https://github.com/riya-amemiya/haymdall/blob/main/LICENSE)
