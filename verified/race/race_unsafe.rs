// Without checks, by `unsafe`. Otherwise the same code as turns/src/lib.rt and race/src/main.rt, without the contracts. rustc and Rattle both take it.
use std::time::Instant;
/// Which corner and edge is at each place, and how far it is turned there.
#[derive(Clone, Copy)]
pub struct Cube {
    pub corner: [u8; 8],
    pub twist: [u8; 8],
    pub edge: [u8; 12],
    pub flip: [u8; 12],
}

#[inline(always)]
fn pick<const N: usize>(places: &[u8; N], state: &[u8; N]) -> [u8; N]
{
    let mut next = [0; N];
    let mut i = 0;
    while i < N {
        unsafe { *next.get_unchecked_mut(i) = *state.get_unchecked(*places.get_unchecked(i) as usize) };
        i += 1;
    }
    next
}

#[inline(always)]
fn twisted<const N: usize>(m: u8, places: &[u8; N], added: &[u8; N], state: &[u8; N]) -> [u8; N]
{
    let mut next = [0; N];
    let mut i = 0;
    while i < N {
        unsafe { *next.get_unchecked_mut(i) = (*state.get_unchecked(*places.get_unchecked(i) as usize) + *added.get_unchecked(i)) % m };
        i += 1;
    }
    next
}

/// The cube `a` after the turn `b`.
#[inline(always)]
pub fn compose(a: &Cube, b: &Cube) -> Cube
{
    Cube {
        corner: pick(&b.corner, &a.corner),
        twist: twisted(3, &b.corner, &b.twist, &a.twist),
        edge: pick(&b.edge, &a.edge),
        flip: twisted(2, &b.edge, &b.flip, &a.flip),
    }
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

/// Does the turns one by one.
pub fn play(moves: &[u8]) -> Cube
{
    let turns = turns();
    let mut now = home();
    for &m in moves {
        now = compose(&now, unsafe { turns.get_unchecked(m as usize) });
    }
    now
}

/// The product of each word of four turns.
pub fn words() -> Vec<Cube>
{
    let turns = turns();
    let mut words = Vec::new();
    let mut w = 0usize;
    while w < 1296 {
        let two = compose(&turns[w / 216], &turns[w / 36 % 6]);
        let three = compose(&two, &turns[w / 6 % 6]);
        words.push(compose(&three, &turns[w % 6]));
        w += 1;
    }
    words
}

/// Does the turns four at a time, with the table that `words` gives.
pub fn play_by_words(words: &[Cube], moves: &[u8]) -> Cube
{
    let turns = turns();
    let mut now = home();
    let mut i = 0usize;
    while moves.len() - i >= 4 {
        let a = unsafe { *moves.get_unchecked(i) } as usize;
        let b = unsafe { *moves.get_unchecked(i + 1) } as usize;
        let c = unsafe { *moves.get_unchecked(i + 2) } as usize;
        let d = unsafe { *moves.get_unchecked(i + 3) } as usize;
        now = compose(&now, unsafe { words.get_unchecked(a * 216 + b * 36 + c * 6 + d) });
        i += 4;
    }
    while i < moves.len() {
        now = compose(&now, unsafe { turns.get_unchecked(*moves.get_unchecked(i) as usize) });
        i += 1;
    }
    now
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
