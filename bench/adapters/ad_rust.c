/* miniz_oxide, fdeflate, zune-inflate, sirocco, zenflate, lastpng-deflate, zflate, ferroflate and the checksum crates; one per build. */
#include "../library.h"
#if defined(RS_MINIZ)
void *mzo_c_new(int, int); void mzo_c_free(void *); size_t mzo_c_run(void *, const uint8_t *, size_t, uint8_t *, size_t);
size_t mzo_cs_run(void *, const uint8_t *, size_t, size_t, uint8_t *, size_t, size_t);
void *mzo_d_new(void); void mzo_d_free(void *); size_t mzo_d_run(void *, int, const uint8_t *, size_t, uint8_t *, size_t);
size_t mzo_ds_run(void *, int, const uint8_t *, size_t, size_t, uint8_t *, size_t, size_t);
size_t mzo_c_once(int, int, const uint8_t *, size_t, uint8_t *, size_t); size_t mzo_d_once(int, const uint8_t *, size_t, uint8_t *, size_t);
typedef struct { void *p; int fmt; } bx;
static void *c_new(int l, int f, size_t h) { (void)h; return mzo_c_new(l, f); }
static void *d_new(int f) { bx *b = malloc(sizeof *b); b->p = mzo_d_new(); b->fmt = f; return b; }
static void d_free(void *p) { bx *b = p; mzo_d_free(b->p); free(b); }
static size_t d_run(void *p, const uint8_t *i, size_t n, uint8_t *o, size_t ol) { bx *b = p; return mzo_d_run(b->p, b->fmt, i, n, o, ol); }
static size_t ds_run(void *p, const uint8_t *i, size_t n, size_t ic, uint8_t *o, size_t ol, size_t oc) { bx *b = p; return mzo_ds_run(b->p, b->fmt, i, n, ic, o, ol, oc); }
static const int lv[] = { 1, 2, 3, 4, 5, 6, 7, 8, 9, 10 };
static const library R = { "miniz_oxide", VER, lv, 10, 3u, c_new, mzo_c_run, mzo_c_free, d_new, d_run, d_free, mzo_cs_run, ds_run, 0, 0, mzo_c_once, mzo_d_once };
#elif defined(RS_FDEFLATE)
size_t fd_c_run(int, int, const uint8_t *, size_t, uint8_t *, size_t); size_t fd_d_run(const uint8_t *, size_t, uint8_t *, size_t);
typedef struct { int level, fmt; } bx;
static void *c_new(int l, int f, size_t h) { bx *b = malloc(sizeof *b); (void)h; b->level = l; b->fmt = f; return b; }
static size_t c_run(void *p, const uint8_t *i, size_t n, uint8_t *o, size_t cap) { bx *b = p; return fd_c_run(b->level, b->fmt, i, n, o, cap); }
static void *d_new(int f) { return f == R_ZLIB ? malloc(1) : NULL; }
static size_t d_run(void *p, const uint8_t *i, size_t n, uint8_t *o, size_t ol) { (void)p; return fd_d_run(i, n, o, ol); }
static size_t d_once(int f, const uint8_t *i, size_t n, uint8_t *o, size_t ol) { (void)f; return fd_d_run(i, n, o, ol); }
static const int lv[] = { 1, 2, 3, 4, 5, 6, 7 };
static const library R = { "fdeflate", VER, lv, 7, 3u, c_new, c_run, free, d_new, d_run, free, 0, 0, 0, 0, fd_c_run, d_once };
#elif defined(RS_ZUNE)
size_t zu_d_run(int, const uint8_t *, size_t, uint8_t *, size_t);
static void *d_new(int f) { int *p = malloc(sizeof *p); *p = f; return p; }
static size_t d_run(void *p, const uint8_t *i, size_t n, uint8_t *o, size_t ol) { return zu_d_run(*(int *)p, i, n, o, ol); }
static const library R = { "zune-inflate", VER, 0, 0, 7u, 0, 0, 0, d_new, d_run, free, 0, 0, 0, 0, 0, zu_d_run };
#elif defined(RS_SIROCCO)
void *si_c_new(int, int); void si_c_free(void *); size_t si_c_run(void *, const uint8_t *, size_t, uint8_t *, size_t);
size_t si_cs_run(void *, const uint8_t *, size_t, size_t, uint8_t *, size_t, size_t);
void *si_d_new(int); void si_d_free(void *); size_t si_d_run(void *, const uint8_t *, size_t, uint8_t *, size_t);
size_t si_ds_run(void *, const uint8_t *, size_t, size_t, uint8_t *, size_t, size_t);
size_t si_c_once(int, int, const uint8_t *, size_t, uint8_t *, size_t); size_t si_d_once(int, const uint8_t *, size_t, uint8_t *, size_t);
static void *c_new(int l, int f, size_t h) { (void)h; return l >= 0 && l <= 9 ? si_c_new(l, f) : NULL; }
static const int lv[] = { 1, 2, 3, 4, 5, 6, 7, 8, 9 };
static const library R = { "sirocco", VER, lv, 9, R_ALLFMT, c_new, si_c_run, si_c_free, si_d_new, si_d_run, si_d_free, si_cs_run, si_ds_run, 0, 0, si_c_once, si_d_once };
#elif defined(RS_ZENFLATE)
void *ze_c_new(int, int); void ze_c_free(void *); size_t ze_c_run(void *, const uint8_t *, size_t, uint8_t *, size_t);
void *ze_d_new(int); void ze_d_free(void *); size_t ze_d_run(void *, const uint8_t *, size_t, uint8_t *, size_t);
size_t ze_ds_run(void *, const uint8_t *, size_t, size_t, uint8_t *, size_t, size_t);
size_t ze_c_once(int, int, const uint8_t *, size_t, uint8_t *, size_t); size_t ze_d_once(int, const uint8_t *, size_t, uint8_t *, size_t);
uint32_t ze_crc32(uint32_t, const uint8_t *, size_t); uint32_t ze_adler32(uint32_t, const uint8_t *, size_t);
static void *c_new(int l, int f, size_t h) { (void)h; return l >= 0 && l <= 200 ? ze_c_new(l, f) : NULL; }
/* Of its efforts from 0 to 200, these are its presets (1, 10, 15, 22, 30), the first and the last one of each way to find matches, and two from
   the middle of the longest ranges. From 31 on, it works like Zopfli, but the output of version 0.6.1 can be wrong there, so these are left out:
   it writes four literals at once, for which its buffer only has room if no code is longer than 14 bits, and those efforts use 15. */
static const int lv[] = { 1, 4, 5, 9, 10, 11, 13, 15, 17, 18, 22, 23, 26, 30 };
static const library R = { "zenflate", VER, lv, sizeof lv / sizeof *lv, R_ALLFMT, c_new, ze_c_run, ze_c_free, ze_d_new, ze_d_run, ze_d_free, 0, ze_ds_run, ze_crc32, ze_adler32, ze_c_once, ze_d_once };
#elif defined(RS_LASTPNG)
size_t lp_c_run(int, int, const uint8_t *, size_t, uint8_t *, size_t); size_t lp_cs_run(int, int, const uint8_t *, size_t, size_t, uint8_t *, size_t, size_t);
typedef struct { int level, fmt; } bx;
static void *c_new(int l, int f, size_t h) { bx *b; (void)h; if (l < 1 || l > 6 || f == R_GZIP) return NULL; b = malloc(sizeof *b); b->level = l; b->fmt = f; return b; }
static size_t c_run(void *p, const uint8_t *i, size_t n, uint8_t *o, size_t cap) { bx *b = p; return lp_c_run(b->level, b->fmt, i, n, o, cap); }
static size_t cs_run(void *p, const uint8_t *i, size_t n, size_t ic, uint8_t *o, size_t cap, size_t oc) { bx *b = p; return lp_cs_run(b->level, b->fmt, i, n, ic, o, cap, oc); }
static const int lv[] = { 1, 2, 3, 4, 5, 6 };
static const library R = { "lastpng-deflate", VER, lv, 6, 1u << R_RAW | 1u << R_ZLIB | 1u << R_NO_MESSAGES, c_new, c_run, free, 0, 0, 0, cs_run, 0, 0, 0, lp_c_run, 0 };
#elif defined(RS_ZFLATE)
void *zf_c_new(int, int); void zf_c_free(void *); size_t zf_c_run(void *, const uint8_t *, size_t, uint8_t *, size_t);
void *zf_d_new(int); void zf_d_free(void *); size_t zf_d_run(void *, const uint8_t *, size_t, uint8_t *, size_t);
size_t zf_c_once(int, int, const uint8_t *, size_t, uint8_t *, size_t); size_t zf_d_once(int, const uint8_t *, size_t, uint8_t *, size_t);
uint32_t zf_crc32(uint32_t, const uint8_t *, size_t); uint32_t zf_adler32(uint32_t, const uint8_t *, size_t);
static void *c_new(int l, int f, size_t h) { (void)h; return l >= 0 && l <= 12 ? zf_c_new(l, f) : NULL; }
static const int lv[] = { 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12 };
static const library R = { "zflate", VER, lv, 12, R_ALLFMT, c_new, zf_c_run, zf_c_free, zf_d_new, zf_d_run, zf_d_free, 0, 0, zf_crc32, zf_adler32, zf_c_once, zf_d_once };
#elif defined(RS_FERROFLATE)
void *fe_c_new(int, int); void fe_c_free(void *); size_t fe_c_run(void *, const uint8_t *, size_t, uint8_t *, size_t);
size_t fe_cs_run(void *, const uint8_t *, size_t, size_t, uint8_t *, size_t, size_t);
void *fe_d_new(int); void fe_d_free(void *); size_t fe_d_run(void *, const uint8_t *, size_t, uint8_t *, size_t);
size_t fe_ds_run(void *, const uint8_t *, size_t, size_t, uint8_t *, size_t, size_t);
size_t fe_c_once(int, int, const uint8_t *, size_t, uint8_t *, size_t); size_t fe_d_once(int, const uint8_t *, size_t, uint8_t *, size_t);
static void *c_new(int l, int f, size_t h) { (void)h; return l >= 0 && l <= 10 ? fe_c_new(l, f) : NULL; }
static const int lv[] = { 1, 2, 3, 4, 5, 6, 7, 8, 9, 10 };
static const library R = { "ferroflate", VER, lv, 10, R_ALLFMT, c_new, fe_c_run, fe_c_free, fe_d_new, fe_d_run, fe_d_free, fe_cs_run, fe_ds_run, 0, 0, fe_c_once, fe_d_once };
#elif defined(RS_CRC32FAST)
uint32_t rs_crc32fast(uint32_t, const uint8_t *, size_t); uint32_t rs_simdadler(uint32_t, const uint8_t *, size_t);
static const library R = { "crc32fast+simd-adler32", VER, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, rs_crc32fast, rs_simdadler };
#else
uint32_t rs_crcfast(uint32_t, const uint8_t *, size_t);
static const library R = { "crc-fast", VER, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, rs_crcfast, 0 };
#endif
const library *library_get(void) { return &R; }
