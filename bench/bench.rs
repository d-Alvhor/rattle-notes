// The same file is compiled by rustc and by rattle. Each test prints its name,
// a result (to check that all builds agree) and its time in microseconds.
use std::collections::hash_map::RandomState;
use std::collections::HashMap;
use std::time::Instant;

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
}

fn sieve(n: usize) -> u64 {
    let mut composite = vec![false; n + 1];
    let mut count = 0u64;
    let mut i = 2;
    while i <= n {
        if !composite[i] {
            count += 1;
            let mut j = i * i;
            while j <= n {
                composite[j] = true;
                j += i;
            }
        }
        i += 1;
    }
    count
}

fn matmul(n: usize) -> u64 {
    let mut a = vec![0.0f64; n * n];
    let mut b = vec![0.0f64; n * n];
    let mut c = vec![0.0f64; n * n];
    for i in 0..n * n {
        a[i] = ((i * 7 + 3) % 101) as f64;
        b[i] = ((i * 5 + 1) % 97) as f64;
    }
    for i in 0..n {
        for k in 0..n {
            let x = a[i * n + k];
            for j in 0..n {
                c[i * n + j] += x * b[k * n + j];
            }
        }
    }
    let mut sum = 0.0;
    for x in &c {
        sum += *x;
    }
    sum as u64
}

// Rubik's cube: 8 corners and 12 edges; a turn permutes them and changes orientations.
#[derive(Clone, Copy)]
struct Cube {
    cp: [u8; 8],
    co: [u8; 8],
    ep: [u8; 12],
    eo: [u8; 12],
}

fn solved() -> Cube {
    let mut c = Cube { cp: [0; 8], co: [0; 8], ep: [0; 12], eo: [0; 12] };
    for i in 0..8 {
        c.cp[i] = i as u8;
    }
    for i in 0..12 {
        c.ep[i] = i as u8;
    }
    c
}

fn compose(a: &Cube, b: &Cube) -> Cube {
    let mut r = *a;
    for i in 0..8 {
        let j = b.cp[i] as usize;
        r.cp[i] = a.cp[j];
        r.co[i] = (a.co[j] + b.co[i]) % 3;
    }
    for i in 0..12 {
        let j = b.ep[i] as usize;
        r.ep[i] = a.ep[j];
        r.eo[i] = (a.eo[j] + b.eo[i]) % 2;
    }
    r
}

fn cycle_move(c: [usize; 4], e: [usize; 4], twist: [u8; 4], flip: u8) -> Cube {
    let mut m = solved();
    for i in 0..4 {
        m.cp[c[(i + 1) % 4]] = c[i] as u8;
        m.co[c[(i + 1) % 4]] = twist[i];
        m.ep[e[(i + 1) % 4]] = e[i] as u8;
        m.eo[e[(i + 1) % 4]] = flip;
    }
    m
}

fn cube(steps: usize) -> u64 {
    let moves = [
        cycle_move([0, 1, 2, 3], [0, 1, 2, 3], [0, 0, 0, 0], 0),
        cycle_move([4, 5, 6, 7], [4, 5, 6, 7], [0, 0, 0, 0], 0),
        cycle_move([0, 3, 7, 4], [0, 8, 4, 9], [1, 2, 1, 2], 0),
        cycle_move([2, 1, 5, 6], [2, 10, 6, 11], [1, 2, 1, 2], 0),
        cycle_move([1, 0, 4, 5], [1, 9, 5, 10], [1, 2, 1, 2], 1),
        cycle_move([3, 2, 6, 7], [3, 11, 7, 8], [1, 2, 1, 2], 1),
    ];
    let mut rng = Rng(88172645463325252);
    let mut c = solved();
    for _ in 0..steps {
        let m = (rng.next() % 6) as usize;
        c = compose(&c, &moves[m]);
    }
    let mut h = 0u64;
    for i in 0..8 {
        h = h * 31 % 1000000007 + (c.cp[i] as u64) * 3 + c.co[i] as u64;
    }
    for i in 0..12 {
        h = h * 31 % 1000000007 + (c.ep[i] as u64) * 2 + c.eo[i] as u64;
    }
    h
}

fn queens(all: u32, cols: u32, left: u32, right: u32) -> u64 {
    if cols == all {
        return 1;
    }
    let mut free = all & !(cols | left | right);
    let mut n = 0;
    while free != 0 {
        let bit = free & free.wrapping_neg();
        free ^= bit;
        n += queens(all, cols | bit, ((left | bit) << 1) & all, (right | bit) >> 1);
    }
    n
}

fn sort(n: usize) -> u64 {
    let mut rng = Rng(2463534242);
    let mut v = Vec::new();
    for _ in 0..n {
        v.push(rng.next());
    }
    v.sort_unstable();
    v[n / 2] % 1000000007
}

fn map(n: usize) -> u64 {
    let mut rng = Rng(362436069);
    let mut m: HashMap<u64, u64, RandomState> = HashMap::with_hasher(RandomState::new());
    for _ in 0..n {
        *m.entry(rng.next() % 1000000).or_insert(0) += 1;
    }
    let mut best = 0;
    for (_, v) in &m {
        if *v > best {
            best = *v;
        }
    }
    best * 10000000 + m.len() as u64
}

const SOLAR: f64 = 39.47841760435743;
const DAYS: f64 = 365.24;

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
    for _ in 0..steps {
        for i in 0..5 {
            for j in i + 1..5 {
                let dx = p[i][0] - p[j][0];
                let dy = p[i][1] - p[j][1];
                let dz = p[i][2] - p[j][2];
                let d2 = dx * dx + dy * dy + dz * dz;
                let mag = dt / (d2 * d2.sqrt());
                v[i][0] -= dx * m[j] * mag;
                v[i][1] -= dy * m[j] * mag;
                v[i][2] -= dz * m[j] * mag;
                v[j][0] += dx * m[i] * mag;
                v[j][1] += dy * m[i] * mag;
                v[j][2] += dz * m[i] * mag;
            }
        }
        for i in 0..5 {
            for k in 0..3 {
                p[i][k] += dt * v[i][k];
            }
        }
    }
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

fn spectral_entry(i: usize, j: usize) -> f64 {
    1.0 / (((i + j) * (i + j + 1) / 2 + i + 1) as f64)
}

fn spectral_mul(v: &Vec<f64>, out: &mut Vec<f64>, transposed: bool) {
    let n = v.len();
    for i in 0..n {
        let mut s = 0.0;
        for j in 0..n {
            s += if transposed { spectral_entry(j, i) } else { spectral_entry(i, j) } * v[j];
        }
        out[i] = s;
    }
}

fn spectral(n: usize) -> u64 {
    let mut u = vec![1.0f64; n];
    let mut v = vec![0.0f64; n];
    let mut t = vec![0.0f64; n];
    for _ in 0..10 {
        spectral_mul(&u, &mut t, false);
        spectral_mul(&t, &mut v, true);
        spectral_mul(&v, &mut t, false);
        spectral_mul(&t, &mut u, true);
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
    show("queens", t, queens((1 << 14) - 1, 0, 0, 0));
    let t = Instant::now();
    show("sort", t, sort(5000000));
    let t = Instant::now();
    show("hashmap", t, map(10000000));
    let t = Instant::now();
    show("nbody", t, nbody(5000000));
    let t = Instant::now();
    show("spectral", t, spectral(2000));
}
