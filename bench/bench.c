// Direct translation of bench.rs, without sort and hashmap, which C does not ship.
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <math.h>
#include <time.h>
typedef uint64_t u64; typedef uint32_t u32; typedef uint8_t u8;
static u64 rng_next(u64 *s) { *s ^= *s << 13; *s ^= *s >> 7; *s ^= *s << 17; return *s; }
static u64 sieve(size_t n) {
  u8 *c = calloc(n + 1, 1); u64 count = 0;
  for (size_t i = 2; i <= n; i++) if (!c[i]) { count++; for (size_t j = i * i; j <= n; j += i) c[j] = 1; }
  free(c); return count;
}
static u64 matmul(size_t n) {
  double *a = malloc(n*n*8), *b = malloc(n*n*8), *c = calloc(n*n, 8);
  for (size_t i = 0; i < n*n; i++) { a[i] = (i*7+3)%101; b[i] = (i*5+1)%97; }
  for (size_t i = 0; i < n; i++) for (size_t k = 0; k < n; k++) { double x = a[i*n+k];
    for (size_t j = 0; j < n; j++) c[i*n+j] += x * b[k*n+j]; }
  double s = 0; for (size_t i = 0; i < n*n; i++) s += c[i];
  free(a); free(b); free(c); return (u64)s;
}
typedef struct { u8 cp[8], co[8], ep[12], eo[12]; } Cube;
static Cube solved(void) { Cube c; memset(&c, 0, sizeof c); for (int i = 0; i < 8; i++) c.cp[i] = i; for (int i = 0; i < 12; i++) c.ep[i] = i; return c; }
static Cube compose(const Cube *a, const Cube *b) {
  Cube r = *a;
  for (int i = 0; i < 8; i++) { int j = b->cp[i]; r.cp[i] = a->cp[j]; r.co[i] = (u8)(a->co[j] + b->co[i]) % 3; }
  for (int i = 0; i < 12; i++) { int j = b->ep[i]; r.ep[i] = a->ep[j]; r.eo[i] = (u8)(a->eo[j] + b->eo[i]) % 2; }
  return r;
}
static Cube cyc(const int c[4], const int e[4], const u8 t[4], u8 f) {
  Cube m = solved();
  for (int i = 0; i < 4; i++) { m.cp[c[(i+1)%4]] = c[i]; m.co[c[(i+1)%4]] = t[i]; m.ep[e[(i+1)%4]] = e[i]; m.eo[e[(i+1)%4]] = f; }
  return m;
}
static u64 cube(size_t steps) {
  Cube mv[6] = {
    cyc((int[]){0,1,2,3}, (int[]){0,1,2,3}, (u8[]){0,0,0,0}, 0), cyc((int[]){4,5,6,7}, (int[]){4,5,6,7}, (u8[]){0,0,0,0}, 0),
    cyc((int[]){0,3,7,4}, (int[]){0,8,4,9}, (u8[]){1,2,1,2}, 0), cyc((int[]){2,1,5,6}, (int[]){2,10,6,11}, (u8[]){1,2,1,2}, 0),
    cyc((int[]){1,0,4,5}, (int[]){1,9,5,10}, (u8[]){1,2,1,2}, 1), cyc((int[]){3,2,6,7}, (int[]){3,11,7,8}, (u8[]){1,2,1,2}, 1) };
  u64 s = 88172645463325252ULL; Cube c = solved();
  for (size_t i = 0; i < steps; i++) c = compose(&c, &mv[rng_next(&s) % 6]);
  u64 h = 0;
  for (int i = 0; i < 8; i++) h = h * 31 % 1000000007 + (u64)c.cp[i] * 3 + c.co[i];
  for (int i = 0; i < 12; i++) h = h * 31 % 1000000007 + (u64)c.ep[i] * 2 + c.eo[i];
  return h;
}
static u64 queens(u32 all, u32 cols, u32 l, u32 r) {
  if (cols == all) return 1;
  u32 fr = all & ~(cols | l | r); u64 n = 0;
  while (fr) { u32 b = fr & -fr; fr ^= b; n += queens(all, cols | b, ((l | b) << 1) & all, (r | b) >> 1); }
  return n;
}
#define SOLAR 39.47841760435743
#define DAYS 365.24
static u64 nbody(size_t steps) {
  double p[5][3] = {{0,0,0},{4.841431442464721,-1.1603200440274284,-0.10362204447112311},{8.34336671824458,4.124798564124305,-0.4035234171143214},{12.894369562139131,-15.111151401698631,-0.22330757889265573},{15.379697114850917,-25.919314609987964,0.17925877295037118}};
  double v[5][3] = {{0,0,0},{0.001660076642744037*DAYS,0.007699011184197404*DAYS,-0.0000690460016972063*DAYS},{-0.002767425107268624*DAYS,0.004998528012349172*DAYS,0.000023041729757376393*DAYS},{0.002964601375647616*DAYS,0.0023784717395948095*DAYS,-0.000029658956854023756*DAYS},{0.0026806777249038932*DAYS,0.001628241700382423*DAYS,-0.00009515922545197159*DAYS}};
  double m[5] = {SOLAR,0.0009547919384243266*SOLAR,0.0002858859806661308*SOLAR,0.00004366244043351563*SOLAR,0.000051513890204661145*SOLAR};
  for (int k = 0; k < 3; k++) { double s = 0; for (int i = 0; i < 5; i++) s += v[i][k]*m[i]; v[0][k] = -s/SOLAR; }
  double dt = 0.01;
  for (size_t t = 0; t < steps; t++) {
    for (int i = 0; i < 5; i++) for (int j = i+1; j < 5; j++) {
      double dx = p[i][0]-p[j][0], dy = p[i][1]-p[j][1], dz = p[i][2]-p[j][2];
      double d2 = dx*dx+dy*dy+dz*dz, mag = dt/(d2*sqrt(d2));
      v[i][0] -= dx*m[j]*mag; v[i][1] -= dy*m[j]*mag; v[i][2] -= dz*m[j]*mag;
      v[j][0] += dx*m[i]*mag; v[j][1] += dy*m[i]*mag; v[j][2] += dz*m[i]*mag;
    }
    for (int i = 0; i < 5; i++) for (int k = 0; k < 3; k++) p[i][k] += dt*v[i][k];
  }
  double e = 0;
  for (int i = 0; i < 5; i++) { e += 0.5*m[i]*(v[i][0]*v[i][0]+v[i][1]*v[i][1]+v[i][2]*v[i][2]);
    for (int j = i+1; j < 5; j++) { double dx = p[i][0]-p[j][0], dy = p[i][1]-p[j][1], dz = p[i][2]-p[j][2]; e -= m[i]*m[j]/sqrt(dx*dx+dy*dy+dz*dz); } }
  return (u64)(-e * 1000000000.0);
}
static double ent(size_t i, size_t j) { return 1.0 / (double)((i+j)*(i+j+1)/2+i+1); }
static void smul(const double *v, double *o, size_t n, int tr) { for (size_t i = 0; i < n; i++) { double s = 0; for (size_t j = 0; j < n; j++) s += (tr ? ent(j,i) : ent(i,j)) * v[j]; o[i] = s; } }
static u64 spectral(size_t n) {
  double *u = malloc(n*8), *v = calloc(n,8), *t = calloc(n,8); for (size_t i = 0; i < n; i++) u[i] = 1;
  for (int k = 0; k < 10; k++) { smul(u,t,n,0); smul(t,v,n,1); smul(v,t,n,0); smul(t,u,n,1); }
  double a = 0, b = 0; for (size_t i = 0; i < n; i++) { a += u[i]*v[i]; b += v[i]*v[i]; }
  return (u64)(sqrt(a/b) * 1000000000.0);
}
static u64 now(void) { struct timespec t; clock_gettime(CLOCK_MONOTONIC, &t); return (u64)t.tv_sec*1000000 + t.tv_nsec/1000; }
#define SHOW(name, expr) do { u64 a = now(); u64 r = expr; u64 d = now()-a; printf("%s %lu %lu\n", name, (unsigned long)r, (unsigned long)d); } while (0)
int main(void) {
  SHOW("sieve", sieve(50000000)); SHOW("matmul", matmul(768)); SHOW("cube", cube(30000000));
  SHOW("queens", queens((1<<14)-1,0,0,0)); SHOW("nbody", nbody(5000000)); SHOW("spectral", spectral(2000));
}
