// HDR na langit: single scattering na atmospera + raymarched na cumulus. gcc -O3 -march=native -ffast-math -fopenmp sky.c -lm
// Output: float RGB equirect (gitna ng larawan = -Z, kaliwa->kanan = +X), W x H.
#include <math.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
typedef struct { float x, y, z; } v3;
static v3 V(float x, float y, float z) { return (v3){x, y, z}; }
static v3 add(v3 a, v3 b) { return V(a.x + b.x, a.y + b.y, a.z + b.z); }
static v3 mul(v3 a, float k) { return V(a.x * k, a.y * k, a.z * k); }
static v3 had(v3 a, v3 b) { return V(a.x * b.x, a.y * b.y, a.z * b.z); }
static float dot(v3 a, v3 b) { return a.x * b.x + a.y * b.y + a.z * b.z; }
static float clampf(float a, float l, float h) { return a < l ? l : a > h ? h : a; }
static float ss(float a, float b, float x) { x = clampf((x - a) / (b - a), 0, 1); return x * x * (3 - 2 * x); }
static unsigned h3(int x, int y, int z) { unsigned h = x * 374761393u + y * 668265263u + z * 2147483647u + 1274126177u; h = (h ^ (h >> 13)) * 1274126177u; return h ^ (h >> 16); }
static float r3(int x, int y, int z) { return (h3(x, y, z) & 0xffffff) / 16777215.f; }
static float vnoise(v3 p) {
  int x = floorf(p.x), y = floorf(p.y), z = floorf(p.z); float a = p.x - x, b = p.y - y, c = p.z - z;
  a = a * a * a * (a * (a * 6 - 15) + 10); b = b * b * b * (b * (b * 6 - 15) + 10); c = c * c * c * (c * (c * 6 - 15) + 10);
#define L(p, q, t) ((p) + ((q) - (p)) * (t))
  return L(L(L(r3(x, y, z), r3(x + 1, y, z), a), L(r3(x, y + 1, z), r3(x + 1, y + 1, z), a), b), L(L(r3(x, y, z + 1), r3(x + 1, y, z + 1), a), L(r3(x, y + 1, z + 1), r3(x + 1, y + 1, z + 1), a), b), c);
}
static float worley(v3 p) {
  int x = floorf(p.x), y = floorf(p.y), z = floorf(p.z); float m = 9;
  for (int i = -1; i < 2; i++) for (int j = -1; j < 2; j++) for (int k = -1; k < 2; k++) {
    unsigned h = h3(x + i, y + j, z + k); float dx = x + i + (h & 1023) / 1023.f - p.x, dy = y + j + ((h >> 10) & 1023) / 1023.f - p.y, dz = z + k + ((h >> 20) & 1023) / 1023.f - p.z;
    float d = dx * dx + dy * dy + dz * dz; if (d < m) m = d; }
  return sqrtf(m);
}
static float fbm(v3 p, int o) { float s = 0, a = .5; for (int i = 0; i < o; i++) { s += a * vnoise(p); p = add(mul(p, 2.03f), V(17.1, 9.2, 3.7)); a *= .5f; } return s; }
#define B0 1.15f
#define B1 2.7f
static float dens(v3 p, int detail) {  // km
  float h = (p.y - B0) / (B1 - B0); if (h < 0 || h > 1) return 0;
  float cover = fbm(V(p.x * .27f + 11.3f, 4.7f, p.z * .27f + 2.9f), 4);
  float top = ss(.485f, .70f, cover); if (top <= 0) return 0;
  float shape = ss(0, .09f, h) * (1 - ss(top * .55f, top * 1.02f + .02f, h));
  float base = fbm(mul(p, 1.05f), 3) * 1.1f + (1 - worley(mul(p, 1.5f))) * .42f;
  float d = base * shape - .40f + (cover - .56f) * .6f; if (d <= 0) return 0;
  if (detail) d -= (worley(mul(p, 5.2f)) * .16f + worley(mul(p, 12.f)) * .075f) * (1 - .4f * d);
  return d > 0 ? d * 26.f : 0;
}
static const v3 BR = {5.8e-3f, 13.5e-3f, 33.1e-3f}; static const float BM = 5.5e-3f, RE = 6360;
static float hgt(v3 p) { return sqrtf(p.x * p.x + (p.y + RE) * (p.y + RE) + p.z * p.z) - RE; }
static void depth(v3 p, v3 d, float *r, float *m, int n) { float b = p.y + RE, B = p.x * d.x + b * d.y + p.z * d.z, C = p.x * p.x + b * b + p.z * p.z - (RE + 60) * (RE + 60); float t = -B + sqrtf(fmaxf(B * B - C, 0)), s = t / n; *r = *m = 0; for (int i = 0; i < n; i++) { float h = fmaxf(hgt(add(p, mul(d, (i + .5f) * s))), 0); *r += expf(-h / 8) * s; *m += expf(-h / 1.2f) * s; } }
static v3 trans(float r, float m) { return V(expf(-(BR.x * r + BM * 1.1f * m)), expf(-(BR.y * r + BM * 1.1f * m)), expf(-(BR.z * r + BM * 1.1f * m))); }
static v3 atmo(v3 d, v3 s) {
  float cr = 0, cm = 0, mu = dot(d, s), pr = .0597f * (1 + mu * mu), g = .78f, pm = .1194f * (1 - g * g) * (1 + mu * mu) / ((2 + g * g) * powf(1 + g * g - 2 * g * mu, 1.5f)); v3 R = {0}, M = {0};
  float C = -(2 * RE * 60 + 3600), B = RE * d.y, t = -B + sqrtf(B * B - C), st = t / 40;
  for (int i = 0; i < 40; i++) { v3 p = mul(d, (i + .5f) * st); float h = fmaxf(hgt(p), 0), a = expf(-h / 8) * st, b = expf(-h / 1.2f) * st, r2, m2; cr += a; cm += b; depth(p, s, &r2, &m2, 8); v3 T = trans(cr + r2, cm + m2); R = add(R, mul(T, a)); M = add(M, mul(T, b)); }
  v3 L = add(mul(had(R, BR), pr * 20), mul(M, BM * pm * 20));
  v3 ms = mul(V(.055f, .095f, .17f), .55f + .45f * (1 - powf(1 - d.y, 3)));  // tinatayang multiple scattering
  v3 o = add(L, ms); float k = powf(1 - fminf(fmaxf(d.y, 0), 1), 9), l = (o.x + o.y + o.z) / 3, w = .5f + .5f * mu;  // manipis na ulop sa horizon
  return add(mul(o, 1 - .8f * k), mul(V(1.06f + .16f * w, .98f + .02f * w, .93f - .22f * w), .8f * k * fminf(l, 1.5f)));
}
int main(int c, char **a) {
  int W = atoi(a[1]), H = W / 2; v3 sun = V(atof(a[2]), atof(a[3]), atof(a[4])); sun = mul(sun, 1 / sqrtf(dot(sun, sun)));
  float *o = calloc(W * H * 3, 4), r, m; depth(V(0, .1f, 0), sun, &r, &m, 24); v3 sc = mul(trans(r, m), 20.f);
  fprintf(stderr, "sun rgb %f %f %f\n", sc.x, sc.y, sc.z); v3 zen = atmo(V(0, 1, 0), sun), hor = atmo(V(sun.x * .7f, .12f, -sun.z * .7f), sun);
#pragma omp parallel for schedule(dynamic, 4)
  for (int j = 0; j < H; j++) for (int i = 0; i < W; i++) {
    float el = (.5f - (j + .5f) / H) * M_PI, az = ((i + .5f) / W * 2 - 1) * M_PI; v3 d = V(sinf(az) * cosf(el), sinf(el), -cosf(az) * cosf(el)), sky;
    v3 u = d; if (u.y < .004f) { u.y = .004f; u = mul(u, 1 / sqrtf(dot(u, u))); } sky = atmo(u, sun);
    if (d.y > .015f) {
      float t0 = B0 / d.y, t1 = B1 / d.y; float mu = dot(d, sun); if (t0 < 45) {
        t1 = fminf(t1, t0 + 9); int n = 110; float st = (t1 - t0) / n, T = 1, tm = 0, wt = 0; v3 L = {0}; float t = t0 + st * r3(i, j, 5);
        float g1 = .62f, g2 = -.18f, ph = .75f * (1 - g1 * g1) / powf(1 + g1 * g1 - 2 * g1 * mu, 1.5f) + .25f * (1 - g2 * g2) / powf(1 + g2 * g2 - 2 * g2 * mu, 1.5f);
        for (int k = 0; k < n && T > .012f; k++, t += st) { v3 p = mul(d, t); float q = dens(p, 1); if (q <= 0) continue;
          float od = 0, ls = .045f, lt = 0; for (int l = 0; l < 7; l++) { lt += ls; od += dens(add(p, mul(sun, lt)), l < 3) * ls; ls *= 1.55f; }
          float h = (p.y - B0) / (B1 - B0), li = 0, at = 1, co = 1; for (int o2 = 0; o2 < 4; o2++) { li += co * expf(-od * at) * (o2 ? .5f * (ph - 1) * co + 1 : ph); at *= .32f; co *= .52f; }
          li *= .0796f * 1.35f; v3 am = add(mul(zen, .42f + .5f * h), mul(hor, .20f)); v3 S = add(mul(sc, li), am); float e = expf(-q * st); L = add(L, mul(S, T * (1 - e))); tm += t * T * (1 - e); wt += T * (1 - e); T *= e; }
        if (wt > 0) { float dist = tm / wt, f = expf(-powf(dist / 24.f, 1.25f)); sky = add(mul(sky, T + (1 - T) * (1 - f)), mul(L, f)); }
      } }
    float mu = dot(d, sun); float occ = 1; sky = add(sky, mul(sc, .035f * powf(clampf(mu, 0, 1), 900) + .008f * powf(clampf(mu, 0, 1), 90)));
    (void)occ; float *q = o + (j * W + i) * 3; q[0] = sky.x; q[1] = sky.y; q[2] = sky.z;
  }
  fwrite(o, 4, W * H * 3, stdout); return 0;
}
