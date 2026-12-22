//! `turns/src/lib.rt` with vectors, without contracts. For rustc it needs `RUSTC_BOOTSTRAP=1`, since `std::simd` isn't stable there.
#![feature(portable_simd)]
use std::simd::prelude::*;
use std::time::Instant;

/// Which corner and edge is at each place, and how far it is turned there.
#[derive(Clone, Copy)]
pub struct Cube {
    pub corner: [u8; 8],
    pub twist: [u8; 8],
    pub edge: [u8; 12],
    pub flip: [u8; 12],
}

pub fn home() -> Cube
{
    Cube {
        corner: [0, 1, 2, 3, 4, 5, 6, 7],
        twist: [0, 0, 0, 0, 0, 0, 0, 0],
        edge: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        flip: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    }
}

fn turns() -> [Cube; 6]
{
    [
        // U
        Cube {
            corner: [3, 0, 1, 2, 4, 5, 6, 7],
            twist: [0, 0, 0, 0, 0, 0, 0, 0],
            edge: [3, 0, 1, 2, 4, 5, 6, 7, 8, 9, 10, 11],
            flip: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
        },
        // D
        Cube {
            corner: [0, 1, 2, 3, 7, 4, 5, 6],
            twist: [0, 0, 0, 0, 0, 0, 0, 0],
            edge: [0, 1, 2, 3, 7, 4, 5, 6, 8, 9, 10, 11],
            flip: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
        },
        // R
        Cube {
            corner: [4, 1, 2, 0, 7, 5, 6, 3],
            twist: [2, 0, 0, 1, 1, 0, 0, 2],
            edge: [9, 1, 2, 3, 8, 5, 6, 7, 0, 4, 10, 11],
            flip: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
        },
        // L
        Cube {
            corner: [0, 2, 6, 3, 4, 1, 5, 7],
            twist: [0, 1, 2, 0, 0, 2, 1, 0],
            edge: [0, 1, 11, 3, 4, 5, 10, 7, 8, 9, 2, 6],
            flip: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
        },
        // F
        Cube {
            corner: [1, 5, 2, 3, 0, 4, 6, 7],
            twist: [1, 2, 0, 0, 2, 1, 0, 0],
            edge: [0, 10, 2, 3, 4, 9, 6, 7, 8, 1, 5, 11],
            flip: [0, 1, 0, 0, 0, 1, 0, 0, 0, 1, 1, 0],
        },
        // B
        Cube {
            corner: [0, 1, 3, 7, 4, 5, 2, 6],
            twist: [0, 0, 1, 2, 0, 0, 2, 1],
            edge: [0, 1, 2, 8, 4, 5, 6, 11, 7, 9, 10, 3],
            flip: [0, 0, 0, 1, 0, 0, 0, 1, 1, 0, 0, 1],
        },
    ]
}


/// The same as `Cube`, in lanes. The places past the last piece hold a piece of their own.
#[derive(Clone, Copy)]
pub struct Packed {
    corner: u8x16,
    twist: u8x16,
    edge: u8x16,
    flip: u8x16,
}

#[inline(always)]
fn turned(m: u8, places: u8x16, added: u8x16, state: u8x16) -> u8x16 {
    let sum = state.swizzle_dyn(places) + added;
    sum.simd_min(sum - u8x16::splat(m))
}

#[inline(always)]
fn compose(a: Packed, b: Packed) -> Packed {
    Packed {
        corner: a.corner.swizzle_dyn(b.corner),
        twist: turned(3, b.corner, b.twist, a.twist),
        edge: a.edge.swizzle_dyn(b.edge),
        flip: turned(2, b.edge, b.flip, a.flip),
    }
}

fn pack(c: &Cube) -> Packed {
    let same = u8x16::from_array([0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15]);
    let still = u8x16::splat(0);
    Packed {
        corner: u8x16::load_or(&c.corner, same),
        twist: u8x16::load_or(&c.twist, still),
        edge: u8x16::load_or(&c.edge, same),
        flip: u8x16::load_or(&c.flip, still),
    }
}

fn unpack(p: Packed) -> Cube {
    Cube {
        corner: *p.corner.to_array().first_chunk::<8>().unwrap(),
        twist: *p.twist.to_array().first_chunk::<8>().unwrap(),
        edge: *p.edge.to_array().first_chunk::<12>().unwrap(),
        flip: *p.flip.to_array().first_chunk::<12>().unwrap(),
    }
}

#[inline(never)]
pub fn play(moves: &[u8]) -> Cube {
    let turns = packed_turns();
    let mut now = pack(&home());
    for &m in moves {
        now = compose(now, turns[m as usize]);
    }
    unpack(now)
}

pub fn words() -> Vec<Packed> {
    let turns = packed_turns();
    let mut words = Vec::new();
    let mut w = 0usize;
    while w < 1296 {
        let two = compose(turns[w / 216], turns[w / 36 % 6]);
        let three = compose(two, turns[w / 6 % 6]);
        words.push(compose(three, turns[w % 6]));
        w += 1;
    }
    words
}

#[inline(never)]
pub fn play_by_words(words: &[Packed], moves: &[u8]) -> Cube {
    let turns = packed_turns();
    let mut now = pack(&home());
    let mut i = 0usize;
    while moves.len() - i >= 4 {
        let a = moves[i] as usize;
        let b = moves[i + 1] as usize;
        let c = moves[i + 2] as usize;
        let d = moves[i + 3] as usize;
        now = compose(now, words[a * 216 + b * 36 + c * 6 + d]);
        i += 4;
    }
    while i < moves.len() {
        now = compose(now, turns[moves[i] as usize]);
        i += 1;
    }
    unpack(now)
}

fn packed_turns() -> [Packed; 6] {
    let t = turns();
    [pack(&t[0]), pack(&t[1]), pack(&t[2]), pack(&t[3]), pack(&t[4]), pack(&t[5])]
}

/// Turns that look random.
fn some_moves(count: usize) -> Vec<u8>
{
    let mut moves = Vec::new();
    let mut x = 0x9e37_79b9_7f4a_7c15u64;
    while moves.len() < count {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        moves.push((x % 6) as u8);
    }
    moves
}

fn main() {
    let moves = some_moves(10_000_000);
    let start = Instant::now();
    let slow = play(&moves);
    let one_by_one = start.elapsed();
    let start = Instant::now();
    let table = words();
    let building = start.elapsed();
    let start = Instant::now();
    let fast = play_by_words(&table, &moves);
    let by_words = start.elapsed();
    println!("one by one {} us, table {} us, by words {} us", one_by_one.as_micros(), building.as_micros(), by_words.as_micros());
    println!("{:?} {:?} {:?} {:?}", slow.corner, slow.twist, slow.edge, slow.flip);
    println!("{:?} {:?} {:?} {:?}", fast.corner, fast.twist, fast.edge, fast.flip);
}
