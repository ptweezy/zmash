/* One small interface that every library under test is wrapped in.
 * Each adapter is built into its own shared object that exports only
 * library_get(), so libraries with clashing symbols can share a process. */
#ifndef LIBRARY_H
#define LIBRARY_H
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>

enum { R_RAW = 0, R_ZLIB = 1, R_GZIP = 2, R_NO_MESSAGES = 3 };
#define R_FAIL ((size_t)-1)

typedef struct library {
	const char *name, *version;
	const int *levels;	/* 0-terminated by nlevels; NULL = no compressor */
	int nlevels;
	unsigned fmts;		/* bit i set = format i supported. Bit R_NO_MESSAGES: cs_run has no flush, see there */

	/* One-shot. Contexts are reused between calls. `hint` is the largest
	 * input the context will see, so that a library that can be tuned for
	 * small inputs gets its best settings. */
	void  *(*c_new)(int level, int fmt, size_t hint);
	size_t (*c_run)(void *c, const uint8_t *in, size_t n, uint8_t *out, size_t cap);
	void   (*c_free)(void *c);
	void  *(*d_new)(int fmt);
	size_t (*d_run)(void *d, const uint8_t *in, size_t n, uint8_t *out, size_t outlen);
	void   (*d_free)(void *d);

	/* Streaming: input arrives in pieces of `ic` bytes and output space in
	 * pieces of `oc` bytes. The library is not told that they are adjacent.
	 * For cs_run, oc = 0 means that each piece is a message: there is a sync
	 * flush behind it, and all the room that is left for its output. That never
	 * happens to a library with the bit R_NO_MESSAGES. */
	size_t (*cs_run)(void *c, const uint8_t *in, size_t n, size_t ic, uint8_t *out, size_t cap, size_t oc);
	size_t (*ds_run)(void *d, const uint8_t *in, size_t n, size_t ic, uint8_t *out, size_t outlen, size_t oc);

	uint32_t (*crc32)(uint32_t crc, const uint8_t *p, size_t n);
	uint32_t (*adler32)(uint32_t adler, const uint8_t *p, size_t n);

	/* One-shot, and there is no other call before or after this one (bench
	 * -n): what the library's documentation recommends for that, such as a
	 * function that needs no context, or a context on the stack. Without
	 * these two, bench makes a context, uses it once, and frees it. */
	size_t (*c_once)(int level, int fmt, const uint8_t *in, size_t n, uint8_t *out, size_t cap);
	size_t (*d_once)(int fmt, const uint8_t *in, size_t n, uint8_t *out, size_t outlen);
} library;

#ifdef PROGRAM
#define R_EXPORT static /* an exported library_get would stay in the program, and with it everything in its table */
#elif defined(__cplusplus)
#define R_EXPORT extern "C" __attribute__((visibility("default")))
#else
#define R_EXPORT __attribute__((visibility("default")))
#endif
R_EXPORT const library *library_get(void);

#define R_MIN(a, b) ((a) < (b) ? (a) : (b))
#define R_ALLFMT 7u

#ifdef PROGRAM
/* For sizes.py, a small program instead of a library for bench. It turns its input into raw DEFLATE data (PROGRAM 1), back
 * again (2), either of them (3), or leaves it as it is (0). The compiler knows what is in the adapter's table, so the
 * linker only keeps what the program can use.
 *   program c LEVEL <data >stream, program d SIZE <stream >data */
#include <stdio.h>
int main(int argc, char **argv)
{
	/* in every program, so that it isn't counted for those libraries that use it */
	static void *(*volatile const uses[])(void) = {
		(void *(*)(void))memcpy, (void *(*)(void))memmove, (void *(*)(void))memset, (void *(*)(void))memcmp,
		(void *(*)(void))calloc, (void *(*)(void))realloc, (void *(*)(void))aligned_alloc, (void *(*)(void))abort,
	};
	size_t max = 1 << 24, room = max + max / 8 + 4096, n, size = 0;
	uint8_t *in = (uint8_t *)malloc(max), *out = (uint8_t *)malloc(room);
	if (argc != 3 || !in || !out || !uses[0]) { fprintf(stderr, "usage: %s c|d LEVEL|SIZE\n", argv[0]); return 2; }
	n = fread(in, 1, max, stdin);
	long number = atol(argv[2]);
#if PROGRAM & 1
	if (*argv[1] == 'c' && library_get()->c_run) size = library_get()->c_run(library_get()->c_new((int)number, R_RAW, n), in, n, out, room);
#endif
#if PROGRAM & 2
	if (*argv[1] == 'd' && library_get()->d_run) size = library_get()->d_run(library_get()->d_new(R_RAW), in, n, out, (size_t)number);
#endif
#if !PROGRAM
	(void)library_get; (void)number;
	memcpy(out, in, size = n);
#endif
	return size == R_FAIL || fwrite(out, 1, size, stdout) != size;
}
#endif
#endif
