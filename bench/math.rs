// The tests of bench.rs again, with the same results and better algorithms, and explicit vectors.
// rustc needs a nightly for std::simd.
use std::simd::prelude::*;
use std::simd::StdFloat;
use std::time::Instant;

type Four = Simd<f64, 4>;
type Bytes = Simd<u8, 16>;

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
}

// Even numbers are never marked: index i stands for 2i + 1. The multiples of 3, 5, 7, 11 and 13 repeat
// every 15015 odd numbers (Chinese remainder theorem), so they are copied and not marked one by one.
// The rest is done in blocks that fit in the first-level cache.
const BLOCK: usize = 1 << 15;
const WHEEL: usize = 3 * 5 * 7 * 11 * 13;

fn sieve(n: usize) -> u64 {
    assert!(n >= 13);
    let half = (n + 1) / 2;
    let mut root = 1;
    while (root + 1) * (root + 1) <= n {
        root += 1;
    }
    let mut small = vec![false; root + 1];
    let mut primes: Vec<usize> = Vec::new();
    let mut next: Vec<usize> = Vec::new();
    let mut p = 3;
    while p <= root {
        if !small[p] {
            let mut j = p * p;
            while j <= root {
                small[j] = true;
                j += p;
            }
            if p > 13 {
                primes.push(p);
                next.push((p * p - 1) / 2);
            }
        }
        p += 2;
    }
    let mut pattern = vec![0u8; WHEEL + BLOCK];
    for q in [3usize, 5, 7, 11, 13] {
        let mut j = (q - 1) / 2;
        while j < pattern.len() {
            pattern[j] = 1;
            j += q;
        }
    }
    let mut count = 6u64; // 2 and the five primes of the wheel
    let mut low = 0;
    let mut block = vec![0u8; BLOCK];
    while low < half {
        let len = if half - low < BLOCK { half - low } else { BLOCK };
        let from = low % WHEEL;
        block[..len].copy_from_slice(&pattern[from..from + len]);
        if low == 0 {
            block[0] = 1; // 1 isn't prime
        }
        let part = &mut block[..len];
        for (p, at) in primes.iter().zip(next.iter_mut()) {
            let mut j = *at;
            while j < part.len() {
                part[j] = 1;
                j += *p;
            }
            *at = j - len;
        }
        let mut marked = 0u32; // at most BLOCK, so it can't wrap
        for x in part.iter() {
            marked = marked.wrapping_add(*x as u32);
        }
        count += (len - marked as usize) as u64;
        low += len;
    }
    count
}

// Every number here is an integer below 2^53, where float arithmetic is exact. So the order doesn't matter,
// and neither does fusing a product with its sum. That allows the usual kernel: 4 rows by 12 columns stay
// in registers, and 256 rows of 12 columns of b in the first-level cache.
fn kernel(a: [&[f64]; 4], b: &[f64], c: &mut [f64], n: usize) {
    let zero = Four::splat(0.0);
    let (mut p0, mut p1, mut p2) = (zero, zero, zero);
    let (mut q0, mut q1, mut q2) = (zero, zero, zero);
    let (mut r0, mut r1, mut r2) = (zero, zero, zero);
    let (mut s0, mut s1, mut s2) = (zero, zero, zero);
    let [a0, a1, a2, a3] = a;
    for ((((row, x0), x1), x2), x3) in b.chunks_exact(12).zip(a0).zip(a1).zip(a2).zip(a3) {
        let b0 = Four::from_slice(&row[0..4]);
        let b1 = Four::from_slice(&row[4..8]);
        let b2 = Four::from_slice(&row[8..12]);
        let x = Four::splat(*x0);
        p0 = x.mul_add(b0, p0);
        p1 = x.mul_add(b1, p1);
        p2 = x.mul_add(b2, p2);
        let x = Four::splat(*x1);
        q0 = x.mul_add(b0, q0);
        q1 = x.mul_add(b1, q1);
        q2 = x.mul_add(b2, q2);
        let x = Four::splat(*x2);
        r0 = x.mul_add(b0, r0);
        r1 = x.mul_add(b1, r1);
        r2 = x.mul_add(b2, r2);
        let x = Four::splat(*x3);
        s0 = x.mul_add(b0, s0);
        s1 = x.mul_add(b1, s1);
        s2 = x.mul_add(b2, s2);
    }
    let sums = [[p0, p1, p2], [q0, q1, q2], [r0, r1, r2], [s0, s1, s2]];
    for i in 0..4 {
        for k in 0..3 {
            let out = &mut c[i * n + 4 * k..i * n + 4 * k + 4];
            (Four::from_slice(out) + sums[i][k]).copy_to_slice(out);
        }
    }
}

fn matmul(n: usize) -> u64 {
    let mut a = vec![0.0f64; n * n];
    let mut b = vec![0.0f64; n * n];
    let mut c = vec![0.0f64; n * n];
    for i in 0..n * n {
        a[i] = ((i * 7 + 3) % 101) as f64;
        b[i] = ((i * 5 + 1) % 97) as f64;
    }
    const DEEP: usize = 256;
    assert!(n % DEEP == 0 && n % 12 == 0);
    let mut panel = vec![0.0f64; DEEP * 12];
    for kk in 0..n / DEEP {
        let k = kk * DEEP;
        for jj in 0..n / 12 {
            let j = jj * 12;
            for r in 0..DEEP {
                panel[r * 12..r * 12 + 12].copy_from_slice(&b[(k + r) * n + j..(k + r) * n + j + 12]);
            }
            for ii in 0..n / 4 {
                let i = ii * 4;
                let rows = [
                    &a[i * n + k..i * n + k + DEEP],
                    &a[(i + 1) * n + k..(i + 1) * n + k + DEEP],
                    &a[(i + 2) * n + k..(i + 2) * n + k + DEEP],
                    &a[(i + 3) * n + k..(i + 3) * n + k + DEEP],
                ];
                kernel(rows, &panel, &mut c[i * n + j..], n);
            }
        }
    }
    let mut sum = 0.0;
    for x in &c {
        sum += *x;
    }
    sum as u64
}

// The cube's turns form a group, and an element of it fits in two vectors: which piece is in each place,
// and in the high half of each byte, how it is twisted. Composing two is a permutation of bytes and a
// sum modulo 3 or 2. Because composing is associative:
// - the products of every word of WORD turns are made once, and applied in one go;
// - the sequence is cut in STREAMS parts that advance side by side, and their products are joined.
// To know where each part's random numbers start: a step of the generator is linear over GF(2), so
// jumping k steps ahead is multiplying by the k-th power of a 64 x 64 matrix of bits.
const WORD: usize = 4;
const WORDS: usize = 6 * 6 * 6 * 6;
const STREAMS: usize = 4;

#[derive(Clone, Copy)]
struct Cube {
    corners: Bytes,
    edges: Bytes,
}

// math.sh changes this body for rustc, whose std is compiled without the instruction that does it.
#[inline(always)]
fn pick(a: Bytes, places: Bytes) -> Bytes {
    a.swizzle_dyn(places)
}

fn compose(a: Cube, b: &Cube) -> Cube {
    let low = Bytes::splat(15);
    let c = pick(a.corners, b.corners & low) + (b.corners & Bytes::splat(0x30));
    let e = pick(a.edges, b.edges & low) ^ (b.edges & Bytes::splat(0x10));
    Cube { corners: c.simd_min(c - Bytes::splat(0x30)), edges: e }
}

fn turn(c: [usize; 4], e: [usize; 4], twist: [u8; 4], flip: u8) -> Cube {
    let mut corners = [0u8; 16];
    for i in 0..16 {
        corners[i] = i as u8;
    }
    let mut edges = corners;
    for i in 0..4 {
        corners[c[(i + 1) % 4]] = c[i] as u8 + 16 * twist[i];
        edges[e[(i + 1) % 4]] = e[i] as u8 + 16 * flip;
    }
    Cube { corners: Bytes::from_array(corners), edges: Bytes::from_array(edges) }
}

fn times(m: &[u64; 64], x: u64) -> u64 {
    let mut y = 0;
    for i in 0..64 {
        if x >> i & 1 == 1 {
            y ^= m[i];
        }
    }
    y
}

// Four parts of the sequence, side by side in one vector.
struct Four64(Simd<u64, 4>);
impl Four64 {
    fn new(seed: u64, part: usize) -> Four64 {
        Four64(Simd::from_array([seed, jump(seed, part), jump(seed, 2 * part), jump(seed, 3 * part)]))
    }

    fn next(&mut self) -> [u64; 4] {
        self.0 ^= self.0 << Simd::splat(13);
        self.0 ^= self.0 >> Simd::splat(7);
        self.0 ^= self.0 << Simd::splat(17);
        self.0.to_array()
    }
}

fn jump(seed: u64, steps: usize) -> u64 {
    let mut m = [0u64; 64];
    for i in 0..64 {
        m[i] = Rng(1 << i).next();
    }
    let (mut x, mut k) = (seed, steps);
    while k > 0 {
        if k % 2 == 1 {
            x = times(&m, x);
        }
        let mut square = [0u64; 64];
        for i in 0..64 {
            square[i] = times(&m, m[i]);
        }
        m = square;
        k /= 2;
    }
    x
}

fn word(a: u64, b: u64, c: u64, d: u64) -> usize {
    (a % 6 * 216 + b % 6 * 36 + c % 6 * 6 + d % 6) as usize
}

fn cube(steps: usize) -> u64 {
    let home = turn([0, 1, 2, 3], [0, 1, 2, 3], [0; 4], 0);
    let moves = [
        home,
        turn([4, 5, 6, 7], [4, 5, 6, 7], [0; 4], 0),
        turn([0, 3, 7, 4], [0, 8, 4, 9], [1, 2, 1, 2], 0),
        turn([2, 1, 5, 6], [2, 10, 6, 11], [1, 2, 1, 2], 0),
        turn([1, 0, 4, 5], [1, 9, 5, 10], [1, 2, 1, 2], 1),
        turn([3, 2, 6, 7], [3, 11, 7, 8], [1, 2, 1, 2], 1),
    ];
    let mut words: Vec<Cube> = Vec::new();
    for w in 0..WORDS {
        let ab = compose(moves[w / 216], &moves[w / 36 % 6]);
        words.push(compose(compose(ab, &moves[w / 6 % 6]), &moves[w % 6]));
    }
    let words: &[Cube] = &words;
    let seed = 88172645463325252;
    let each = steps / (WORD * STREAMS);
    let part = each * WORD;
    let mut r = Four64::new(seed, part);
    let mut same = [0u8; 16];
    for i in 0..16 {
        same[i] = i as u8;
    }
    let solved = Cube { corners: Bytes::from_array(same), edges: Bytes::from_array(same) };
    let (mut s0, mut s1, mut s2, mut s3) = (solved, solved, solved, solved);
    for _ in 0..each {
        let (a, b, c, d) = (r.next(), r.next(), r.next(), r.next());
        s0 = compose(s0, &words[word(a[0], b[0], c[0], d[0])]);
        s1 = compose(s1, &words[word(a[1], b[1], c[1], d[1])]);
        s2 = compose(s2, &words[word(a[2], b[2], c[2], d[2])]);
        s3 = compose(s3, &words[word(a[3], b[3], c[3], d[3])]);
    }
    let mut c = compose(compose(compose(s0, &s1), &s2), &s3);
    let mut last = Rng(r.0.to_array()[3]);
    for _ in STREAMS * part..steps {
        c = compose(c, &moves[(last.next() % 6) as usize]);
    }
    let (corners, edges) = (c.corners.to_array(), c.edges.to_array());
    let mut h = 0u64;
    for i in 0..8 {
        h = h * 31 % 1000000007 + (corners[i] % 16) as u64 * 3 + (corners[i] / 16) as u64;
    }
    for i in 0..12 {
        h = h * 31 % 1000000007 + (edges[i] % 16) as u64 * 2 + (edges[i] / 16) as u64;
    }
    h
}

// The square has 8 symmetries, and each one takes a solution to another. So it is enough to find one
// solution of each family and count how many different ones it stands for: 8, 4 or 2. Bounds on the first
// row and the sides drop most repeated ones early, and `family` settles the rest. After Takaken's program.
struct Board {
    size: usize,
    all: u32,
    row: [u32; 32],
    bound1: usize,
    bound2: usize,
    side: u32,
    last: u32,
    end: u32,
}

// With a queen in the corner, no symmetry other than the identity keeps a solution.
fn corner(all: u32, bound: usize, y: usize, rows: usize, left: u32, cols: u32, right: u32) -> u64 {
    let mut free = all & !(left | cols | right);
    if y == rows {
        return (free != 0) as u64;
    }
    if y < bound {
        free &= !2;
    }
    let mut n = 0;
    while free != 0 {
        let bit = free & free.wrapping_neg();
        free ^= bit;
        n += corner(all, bound, y + 1, rows, (left | bit) << 1 & all, cols | bit, (right | bit) >> 1);
    }
    n
}

fn inside(b: &mut Board, y: usize, left: u32, cols: u32, right: u32) -> u64 {
    let mut free = b.all & !(left | cols | right);
    if y == b.size - 1 {
        if free == 0 || free & b.last != 0 {
            return 0;
        }
        b.row[y] = free;
        return family(b);
    }
    if y < b.bound1 {
        free &= !b.side;
    } else if y == b.bound2 {
        if cols & b.side == 0 {
            return 0;
        }
        if cols & b.side != b.side {
            free &= b.side;
        }
    }
    let mut n = 0;
    while free != 0 {
        let bit = free & free.wrapping_neg();
        free ^= bit;
        b.row[y] = bit;
        n += inside(b, y + 1, (left | bit) << 1 & b.all, cols | bit, (right | bit) >> 1);
    }
    n
}

// 0 if a symmetry gives a solution that comes before this one, and if not, how many it stands for.
fn family(b: &Board) -> u64 {
    let e = b.size - 1;
    let mut place = [0usize; 32];
    let mut inverse = [0usize; 32];
    for y in 0..b.size {
        let x = b.row[y].trailing_zeros() as usize;
        place[y] = x;
        inverse[x] = y;
    }
    if b.row[b.bound2] == 1 {
        let mut y = 1;
        while y <= e && place[y] == e - inverse[y] {
            y += 1;
        }
        if y > e {
            return 2;
        }
        if place[y] > e - inverse[y] {
            return 0;
        }
    }
    if b.row[e] == b.end {
        let mut y = 1;
        while y <= e && place[y] == e - place[e - y] {
            y += 1;
        }
        if y > e {
            return 4;
        }
        if place[y] > e - place[e - y] {
            return 0;
        }
    }
    if b.row[b.bound1] == 1 << e {
        let mut y = 1;
        while y <= e && place[y] == inverse[e - y] {
            y += 1;
        }
        if y <= e && place[y] > inverse[e - y] {
            return 0;
        }
    }
    8
}

fn queens(size: usize) -> u64 {
    let all = (1u32 << size) - 1;
    let top = 1u32 << (size - 1);
    let mut n = 0;
    for bound in 2..size - 1 {
        let bit = 1u32 << bound;
        n += 8 * corner(all, bound, 2, size - 1, (2 | bit) << 1 & all, 1 | bit, bit >> 1);
    }
    let mut b = Board { size, all, row: [0; 32], bound1: 1, bound2: size - 2, side: top | 1, last: top | 1, end: top >> 1 };
    while b.bound1 < b.bound2 {
        let bit = 1u32 << b.bound1;
        b.row[0] = bit;
        n += inside(&mut b, 1, bit << 1 & all, bit, bit >> 1);
        b.last |= b.last >> 1 | b.last << 1;
        b.end >>= 1;
        b.bound1 += 1;
        b.bound2 -= 1;
    }
    n
}

// Comparing can't sort n keys in less than about n log n steps, but counting digits can. The top two
// digits of 12 bits leave about n^2 / 2^25 pairs in doubt, and one insertion pass settles them.
fn sort(n: usize) -> u64 {
    let mut rng = Rng(2463534242);
    let mut v = Vec::with_capacity(n);
    let mut counts = [[0u32; 4096]; 2];
    for _ in 0..n {
        let x = rng.next();
        counts[0][(x >> 40 & 4095) as usize] += 1;
        counts[1][(x >> 52) as usize] += 1;
        v.push(x);
    }
    let mut w = vec![0u64; n];
    for d in 0..2 {
        let shift = 40 + 12 * d;
        let mut at = [0u32; 4096];
        let mut sum = 0;
        for i in 0..4096 {
            at[i] = sum;
            sum += counts[d][i];
        }
        for x in &v {
            let slot = &mut at[(*x >> shift & 4095) as usize];
            w[*slot as usize] = *x;
            *slot += 1;
        }
        std::mem::swap(&mut v, &mut w);
    }
    for i in 1..n {
        let x = v[i];
        let mut j = i;
        while j > 0 && v[j - 1] > x {
            v[j] = v[j - 1];
            j -= 1;
        }
        if j != i {
            v[j] = x;
        }
    }
    v[n / 2] % 1000000007
}

// The keys are below a million, so the identity is a perfect hash. This no longer tests a HashMap.
// Counting is commutative, so four parts of the sequence go side by side.
fn map(n: usize) -> u64 {
    let seed = 362436069;
    let part = n / 4;
    let mut r = Four64::new(seed, part);
    let mut m = vec![0u32; 1000000];
    // There are fewer than 2^32 steps, so no count can wrap.
    assert!(n < 1 << 32);
    for _ in 0..part {
        let x = r.next();
        for k in 0..4 {
            let count = &mut m[(x[k] % 1000000) as usize];
            *count = count.wrapping_add(1);
        }
    }
    let mut last = Rng(r.0.to_array()[3]);
    for _ in 4 * part..n {
        m[(last.next() % 1000000) as usize] += 1;
    }
    let (mut best, mut used) = (0u32, 0u32);
    for x in &m {
        best = if *x > best { *x } else { best };
        used = used.wrapping_add((*x != 0) as u32);
    }
    best as u64 * 10000000 + used as u64
}

const SOLAR: f64 = 39.47841760435743;
const DAYS: f64 = 365.24;

// The ten distances of a step don't depend on each other, so their roots and divisions go side by side.
// The sums keep their order, so the result is the same to the last bit.
fn square(d: Four) -> f64 {
    let s = (d * d).to_array();
    s[0] + s[1] + s[2]
}

fn nbody(steps: usize) -> u64 {
    let mut p: [[f64; 3]; 5] = [
        [0.0, 0.0, 0.0],
        [4.841431442464721, -1.1603200440274284, -0.10362204447112311],
        [8.34336671824458, 4.124798564124305, -0.4035234171143214],
        [12.894369562139131, -15.111151401698631, -0.22330757889265573],
        [15.379697114850917, -25.919314609987964, 0.17925877295037118],
    ];
    let mut v: [[f64; 3]; 5] = [
        [0.0, 0.0, 0.0],
        [0.001660076642744037 * DAYS, 0.007699011184197404 * DAYS, -0.0000690460016972063 * DAYS],
        [-0.002767425107268624 * DAYS, 0.004998528012349172 * DAYS, 0.000023041729757376393 * DAYS],
        [0.002964601375647616 * DAYS, 0.0023784717395948095 * DAYS, -0.000029658956854023756 * DAYS],
        [0.0026806777249038932 * DAYS, 0.001628241700382423 * DAYS, -0.00009515922545197159 * DAYS],
    ];
    let m = [
        SOLAR,
        0.0009547919384243266 * SOLAR,
        0.0002858859806661308 * SOLAR,
        0.00004366244043351563 * SOLAR,
        0.000051513890204661145 * SOLAR,
    ];
    for k in 0..3 {
        let mut s = 0.0;
        for i in 0..5 {
            s += v[i][k] * m[i];
        }
        v[0][k] = -s / SOLAR;
    }
    let dt = 0.01;
    let load = |a: [f64; 3]| Four::from_array([a[0], a[1], a[2], 0.0]);
    let mut p0 = load(p[0]);
    let mut v0 = load(v[0]);
    let m0 = Four::splat(m[0]);
    let mut p1 = load(p[1]);
    let mut v1 = load(v[1]);
    let m1 = Four::splat(m[1]);
    let mut p2 = load(p[2]);
    let mut v2 = load(v[2]);
    let m2 = Four::splat(m[2]);
    let mut p3 = load(p[3]);
    let mut v3 = load(v[3]);
    let m3 = Four::splat(m[3]);
    let mut p4 = load(p[4]);
    let mut v4 = load(v[4]);
    let m4 = Four::splat(m[4]);
    let step = Four::splat(dt);
    for _ in 0..steps {
        let d0 = p0 - p1;
        let s0 = square(d0);
        let d1 = p0 - p2;
        let s1 = square(d1);
        let d2 = p0 - p3;
        let s2 = square(d2);
        let d3 = p0 - p4;
        let s3 = square(d3);
        let d4 = p1 - p2;
        let s4 = square(d4);
        let d5 = p1 - p3;
        let s5 = square(d5);
        let d6 = p1 - p4;
        let s6 = square(d6);
        let d7 = p2 - p3;
        let s7 = square(d7);
        let d8 = p2 - p4;
        let s8 = square(d8);
        let d9 = p3 - p4;
        let s9 = square(d9);
        let t = Four::from_array([s0, s1, s2, s3]);
        let g0 = (step / (t * t.sqrt())).to_array();
        let t = Four::from_array([s4, s5, s6, s7]);
        let g1 = (step / (t * t.sqrt())).to_array();
        let t = Four::from_array([s8, s9, 1.0, 1.0]);
        let g2 = (step / (t * t.sqrt())).to_array();
        let g = Four::splat(g0[0]);
        v0 -= d0 * m1 * g;
        v1 += d0 * m0 * g;
        let g = Four::splat(g0[1]);
        v0 -= d1 * m2 * g;
        v2 += d1 * m0 * g;
        let g = Four::splat(g0[2]);
        v0 -= d2 * m3 * g;
        v3 += d2 * m0 * g;
        let g = Four::splat(g0[3]);
        v0 -= d3 * m4 * g;
        v4 += d3 * m0 * g;
        let g = Four::splat(g1[0]);
        v1 -= d4 * m2 * g;
        v2 += d4 * m1 * g;
        let g = Four::splat(g1[1]);
        v1 -= d5 * m3 * g;
        v3 += d5 * m1 * g;
        let g = Four::splat(g1[2]);
        v1 -= d6 * m4 * g;
        v4 += d6 * m1 * g;
        let g = Four::splat(g1[3]);
        v2 -= d7 * m3 * g;
        v3 += d7 * m2 * g;
        let g = Four::splat(g2[0]);
        v2 -= d8 * m4 * g;
        v4 += d8 * m2 * g;
        let g = Four::splat(g2[1]);
        v3 -= d9 * m4 * g;
        v4 += d9 * m3 * g;
        p0 += step * v0;
        p1 += step * v1;
        p2 += step * v2;
        p3 += step * v3;
        p4 += step * v4;
    }
    let store = |a: Four| { let a = a.to_array(); [a[0], a[1], a[2]] };
    p = [store(p0), store(p1), store(p2), store(p3), store(p4)];
    v = [store(v0), store(v1), store(v2), store(v3), store(v4)];
    let mut e = 0.0;
    for i in 0..5 {
        e += 0.5 * m[i] * (v[i][0] * v[i][0] + v[i][1] * v[i][1] + v[i][2] * v[i][2]);
        for j in i + 1..5 {
            let dx = p[i][0] - p[j][0];
            let dy = p[i][1] - p[j][1];
            let dz = p[i][2] - p[j][2];
            e -= m[i] * m[j] / (dx * dx + dy * dy + dz * dz).sqrt();
        }
    }
    (-e * 1000000000.0) as u64
}

// The program computes A'(A u) again and again. A row of A is enough to finish one element of A u, and
// that element is all that A' needs from the row. So each division serves for both products, and the
// eight rows of a block go side by side. Each sum keeps the order of its terms. The denominators, which
// are Cantor's numbering of the pairs (i, j), are integers below 2^53, so floats give them exactly.
type Eight = Simd<f64, 8>;

fn gram(u: &[f64], out: &mut [f64], row: &mut [Eight]) {
    let n = u.len();
    assert!(n % 8 == 0);
    let (one, half) = (Eight::splat(1.0), Eight::splat(0.5));
    for x in out.iter_mut() {
        *x = 0.0;
    }
    for block in 0..n / 8 {
        let f = (8 * block) as f64;
        let i = Eight::from_array([f, f + 1.0, f + 2.0, f + 3.0, f + 4.0, f + 5.0, f + 6.0, f + 7.0]);
        let mut t = Eight::splat(0.0);
        let mut s = i;
        for (r, x) in row.iter_mut().zip(u) {
            let e = one / (s * (s + one) * half + i + one);
            *r = e;
            t += e * Eight::splat(*x);
            s += one;
        }
        for (r, x) in row.iter().zip(out.iter_mut()) {
            let e = (*r * t).to_array();
            *x = *x + e[0] + e[1] + e[2] + e[3] + e[4] + e[5] + e[6] + e[7];
        }
    }
}

fn spectral(n: usize) -> u64 {
    let mut u = vec![1.0f64; n];
    let mut v = vec![0.0f64; n];
    let mut row = vec![Eight::splat(0.0); n];
    for _ in 0..10 {
        gram(&u, &mut v, &mut row);
        gram(&v, &mut u, &mut row);
    }
    let mut vbv = 0.0;
    let mut vv = 0.0;
    for i in 0..n {
        vbv += u[i] * v[i];
        vv += v[i] * v[i];
    }
    ((vbv / vv).sqrt() * 1000000000.0) as u64
}

fn show(name: &str, start: Instant, result: u64) {
    println!("{} {} {}", name, result, start.elapsed().as_micros());
}

fn main() {
    let t = Instant::now();
    show("sieve", t, sieve(50000000));
    let t = Instant::now();
    show("matmul", t, matmul(768));
    let t = Instant::now();
    show("cube", t, cube(30000000));
    let t = Instant::now();
    show("queens", t, queens(14));
    let t = Instant::now();
    show("sort", t, sort(5000000));
    let t = Instant::now();
    show("hashmap", t, map(10000000));
    let t = Instant::now();
    show("nbody", t, nbody(5000000));
    let t = Instant::now();
    show("spectral", t, spectral(2000));
}
