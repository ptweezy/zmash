/* Every library with the zlib API: zlib, zlib-turbo, Cloudflare, Chromium,
 * dougallj, zlib-rs, AOCL, zlib-ng (native API), miniz and the system zlib on
 * macOS. */
#include "../library.h"
#if defined(USE_ZNG)
#include "zlib-ng.h"
#define Z(x) zng_##x
typedef zng_stream zs;
#define VER ZLIBNG_VERSION
#elif defined(USE_MINIZ)
#include "miniz.h"
#define Z(x) mz_##x
typedef mz_stream zs;
#define VER MZ_VERSION
#undef Z_OK
#define Z_OK MZ_OK
#define Z_STREAM_END MZ_STREAM_END
#define Z_BUF_ERROR MZ_BUF_ERROR
#define Z_FINISH MZ_FINISH
#define Z_NO_FLUSH MZ_NO_FLUSH
#define Z_SYNC_FLUSH MZ_SYNC_FLUSH
#define Z_DEFLATED MZ_DEFLATED
#define Z_DEFAULT_STRATEGY MZ_DEFAULT_STRATEGY
#else
#include "zlib.h"
#define Z(x) x
typedef z_stream zs;
#ifndef VER
#define VER ZLIB_VERSION
#endif
#endif
#ifndef LEVELS
#define LEVELS 1, 2, 3, 4, 5, 6, 7, 8, 9
#endif
#ifndef FMTS
#define FMTS R_ALLFMT
#endif
typedef struct { zs s; int level, fmt; } cc; /* with the stream in front, so that a pointer to this is also one to that */
static int wbits(int fmt, int w) { return fmt == R_RAW ? -w : fmt == R_ZLIB ? w : w + 16; }
/* windowBits and memLevel are the usual ones for n = 0. Otherwise, this takes the smallest window that all matches in n bytes
 * fit into (zlib never looks at the last 262 bytes of it), with a hash table and a buffer for symbols to match. */
static int c_start(zs *s, int level, int fmt, size_t n) {
	int w = n ? 9 : 15, m = 8; while (w < 15 && ((size_t)1 << w) < n + 262) w++;
	if (n) m = w - 6;
	return Z(deflateInit2)(s, level, Z_DEFLATED, wbits(fmt, w), m, Z_DEFAULT_STRATEGY) == Z_OK;
}
static int d_start(zs *s, int fmt) { return Z(inflateInit2)(s, wbits(fmt, 15)) == Z_OK; }
static void *c_new(int level, int fmt, size_t hint) {
	cc *c = calloc(1, sizeof *c); int small = 0;
#ifdef TUNE_SMALL
	small = hint <= 16384;
#endif
	c->level = level; c->fmt = fmt;
	if (c_start(&c->s, level, fmt, small ? hint : 0)) return c;
	free(c); return NULL;
}
static void c_free(void *p) { Z(deflateEnd)((zs *)p); free(p); }
static void d_free(void *p) { Z(inflateEnd)((zs *)p); free(p); }
#ifdef USE_MINIZ
/* It has functions of its own for whole buffers. Those that zlib has, too, also make a checksum of raw data. */
static int flags(int level, int fmt) { return (int)tdefl_create_comp_flags_from_zip_params(level, wbits(fmt, 15), MZ_DEFAULT_STRATEGY); }
static size_t c_run(void *p, const uint8_t *in, size_t n, uint8_t *out, size_t cap) {
	cc *c = p; tdefl_compressor *t = (tdefl_compressor *)c->s.state;
	tdefl_init(t, NULL, NULL, flags(c->level, c->fmt));
	if (tdefl_compress(t, in, &n, out, &cap, TDEFL_FINISH) != TDEFL_STATUS_DONE) return R_FAIL;
	return c->s.total_out = cap;
}
static size_t c_once(int level, int fmt, const uint8_t *in, size_t n, uint8_t *out, size_t cap) {
	size_t r = tdefl_compress_mem_to_mem(out, cap, in, n, flags(level, fmt)); return r ? r : R_FAIL;
}
static void *d_new(int fmt) { cc *d = calloc(1, sizeof *d); d->fmt = fmt; return d; }
static size_t d_once(int fmt, const uint8_t *in, size_t n, uint8_t *out, size_t outlen) {
	return tinfl_decompress_mem_to_mem(out, outlen, in, n, fmt == R_ZLIB ? TINFL_FLAG_PARSE_ZLIB_HEADER : 0);
}
static size_t d_run(void *p, const uint8_t *in, size_t n, uint8_t *out, size_t outlen) { return d_once(((cc *)p)->fmt, in, n, out, outlen); }
#else
static size_t c_run(void *p, const uint8_t *in, size_t n, uint8_t *out, size_t cap) {
	zs *s = p; if (s->total_out) Z(deflateReset)(s); /* a new one is ready */
	s->next_in = (void *)in; s->avail_in = (unsigned)n; s->next_out = out; s->avail_out = (unsigned)cap;
	return Z(deflate)(s, Z_FINISH) == Z_STREAM_END ? cap - s->avail_out : R_FAIL;
}
/* Always sized to the input: zlib-ng and others clear a table as large as the window for each new stream, or even more. */
static size_t c_once(int level, int fmt, const uint8_t *in, size_t n, uint8_t *out, size_t cap) {
	zs s = { 0 }; size_t r; if (!c_start(&s, level, fmt, n ? n : 1)) return R_FAIL;
	r = c_run(&s, in, n, out, cap); Z(deflateEnd)(&s); return r;
}
static void *d_new(int fmt) { zs *s = calloc(1, sizeof *s); if (d_start(s, fmt)) return s; free(s); return NULL; }
static size_t d_run(void *p, const uint8_t *in, size_t n, uint8_t *out, size_t outlen) {
	zs *s = p; if (s->total_in) Z(inflateReset)(s);
	s->next_in = (void *)in; s->avail_in = (unsigned)n; s->next_out = out; s->avail_out = (unsigned)outlen;
	return Z(inflate)(s, Z_FINISH) == Z_STREAM_END ? outlen - s->avail_out : R_FAIL;
}
static size_t d_once(int fmt, const uint8_t *in, size_t n, uint8_t *out, size_t outlen) {
	zs s = { 0 }; size_t r; if (!d_start(&s, fmt)) return R_FAIL;
	r = d_run(&s, in, n, out, outlen); Z(inflateEnd)(&s); return r;
}
#endif
static size_t cs_run(void *p, const uint8_t *in, size_t n, size_t ic, uint8_t *out, size_t cap, size_t oc) {
	zs *s = p; size_t ip = 0, op = 0; int r; if (s->total_out) Z(deflateReset)(s);
	s->avail_in = 0; s->avail_out = 0; s->next_out = out;
	if (!oc) { /* messages */
		s->avail_out = (unsigned)cap;
		for (; ip < n; ip += ic) {
			s->next_in = (void *)(in + ip); s->avail_in = (unsigned)R_MIN(ic, n - ip);
			if (Z(deflate)(s, Z_SYNC_FLUSH) != Z_OK || s->avail_in) return R_FAIL;
		}
		return Z(deflate)(s, Z_FINISH) == Z_STREAM_END ? cap - s->avail_out : R_FAIL;
	}
	do {
		if (!s->avail_in && ip < n) { size_t k = R_MIN(ic, n - ip); s->next_in = (void *)(in + ip); s->avail_in = (unsigned)k; ip += k; }
		if (!s->avail_out) { size_t k = R_MIN(oc, cap - op); if (!k) return R_FAIL; s->next_out = out + op; s->avail_out = (unsigned)k; op += k; }
		r = Z(deflate)(s, ip == n ? Z_FINISH : Z_NO_FLUSH);
	} while (r == Z_OK || r == Z_BUF_ERROR);
	return r == Z_STREAM_END ? op - s->avail_out : R_FAIL;
}
static size_t ds_run(void *p, const uint8_t *in, size_t n, size_t ic, uint8_t *out, size_t outlen, size_t oc) {
	zs *s = p; size_t ip = 0, op = 0; int r; if (s->total_in) Z(inflateReset)(s);
#ifdef USE_MINIZ
	else if (!s->state && !d_start(s, ((cc *)p)->fmt)) return R_FAIL;
#endif
	s->avail_in = 0; s->avail_out = 0; s->next_out = out;
	do {
		if (!s->avail_in && ip < n) { size_t k = R_MIN(ic, n - ip); s->next_in = (void *)(in + ip); s->avail_in = (unsigned)k; ip += k; }
		if (!s->avail_out) { size_t k = R_MIN(oc, outlen - op); s->next_out = out + op; s->avail_out = (unsigned)k; op += k; }
		r = Z(inflate)(s, Z_NO_FLUSH);
	} while (r == Z_OK);
	return r == Z_STREAM_END ? op - s->avail_out : R_FAIL;
}
#ifdef NO_CSUM
#define crc 0
#define adl 0
#else
static uint32_t crc(uint32_t c, const uint8_t *p, size_t n) { return (uint32_t)Z(crc32)(c, p, n); }
static uint32_t adl(uint32_t c, const uint8_t *p, size_t n) { return (uint32_t)Z(adler32)(c, p, n); }
#endif
static const int lv[] = { LEVELS };
static const library R = { RNAME, VER, lv, sizeof lv / sizeof *lv, FMTS, c_new, c_run, c_free, d_new, d_run, d_free, cs_run, ds_run, crc, adl, c_once, d_once };
const library *library_get(void) {
#ifndef NO_CSUM
	/* Chromium and AOCL only pick their SIMD checksums once these are called
	 * with a null buffer or a stream has been opened. */
	Z(crc32)(0, 0, 0); Z(adler32)(0, 0, 0);
	R.d_free(R.d_new(R_ZLIB)); R.c_free(R.c_new(6, R_ZLIB, 0));
#endif
	return &R;
}
