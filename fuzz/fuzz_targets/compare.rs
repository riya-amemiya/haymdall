#![no_main]

use haymdall::memmem::Finder;
use libfuzzer_sys::fuzz_target;

const HAYSTACK: usize = 16 << 10;
const NEEDLE: usize = 64;
const ALIGNMENT: usize = 64;

fn bytes(needle: &[u8], hay: &[u8]) {
    let Some(&[a, b, c]) = needle.first_chunk() else {
        return;
    };
    assert_eq!(haymdall::memchr(a, hay), memchr::memchr(a, hay));
    assert_eq!(haymdall::memchr2(a, b, hay), memchr::memchr2(a, b, hay));
    assert_eq!(
        haymdall::memchr3(a, b, c, hay),
        memchr::memchr3(a, b, c, hay)
    );
    assert_eq!(haymdall::memrchr(a, hay), memchr::memrchr(a, hay));
    assert_eq!(haymdall::count(a, hay), memchr::memchr_iter(a, hay).count());
}

fn place(needle: &[u8], hay: &[u8]) {
    let finder = Finder::new(needle);
    assert_eq!(finder.needle(), needle);
    assert_eq!(finder.find(hay), memchr::memmem::find(hay, needle));
}

fn places(needle: &[u8], hay: &[u8], from: usize, room: usize) {
    let ours = Finder::new(needle);
    let theirs = memchr::memmem::Finder::new(needle);
    let mut out = vec![0; room];
    let (mut at, mut next) = (from, from);
    loop {
        let (found, after) = ours.find_many(hay, at, &mut out);
        for &place in &out[..found] {
            let rest = hay.get(next..).unwrap_or_default();
            assert_eq!(Some(place), theirs.find(rest).map(|i| next + i));
            next = place + 1;
        }
        if found == 0 {
            let rest = hay.get(next..);
            assert_eq!(rest.and_then(|rest| theirs.find(rest)), None);
            return;
        }
        at = after;
    }
}

fuzz_target!(|data: &[u8]| {
    let Some((&[operation, length, times, skip, room], payload)) = data.split_first_chunk() else {
        return;
    };
    let (needle, unit) = payload.split_at(payload.len().min(usize::from(length) % (NEEDLE + 1)));
    let len = (unit.len() * (usize::from(times) + 1)).min(HAYSTACK);
    let hay: Vec<u8> = unit.iter().copied().cycle().take(len).collect();
    let skip = usize::from(skip);
    let hay = &hay[(skip % ALIGNMENT).min(len)..];
    match operation % 3 {
        0 => bytes(needle, hay),
        1 => place(needle, hay),
        _ => places(needle, hay, skip / ALIGNMENT, usize::from(room) + 1),
    }
});
