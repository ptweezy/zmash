/* memory.c - how much memory libraries need to compress or decompress a file, beside the file and the room for the output.
 *   memory [-s SIZE,...] MAKER.so:LEVEL FILE A.so[=LEVEL,...]...
 * -s takes so many bytes from the middle of the file instead of all of it (0). MAKER makes the stream that all of them
 * decompress. Without levels, a library does all that it has. Prints a line for each library and level, with tabs between:
 *   name c|cs|cm|d|ds level size heap stack used output
 * c and d work in one go, cs and ds in pieces: input and room for output come in 64 KB at a time. cm are 100 messages of 100
 * bytes, with a flush behind each one. size and output are the bytes that go in and come out, the rest is memory. heap is the
 * most that was asked for at any time, together with the context, and used the most that was really there: whole pages of the
 * system, and those that nobody has written to don't count. The stack only counts beyond the few KB that every thread uses.
 * Each line comes from a process of its own. This only works on Linux, where a program can put its own malloc in front of
 * everybody's, and /proc says what is there. */
#define _GNU_SOURCE
#include "library.h"
#include <dlfcn.h>
#include <errno.h>
#include <fcntl.h>
#include <malloc.h>
#include <pthread.h>
#include <stdio.h>
#include <sys/prctl.h>
#include <sys/wait.h>
#include <unistd.h>

void *__libc_malloc(size_t), *__libc_calloc(size_t, size_t), *__libc_realloc(void *, size_t), *__libc_memalign(size_t, size_t);
void __libc_free(void *);

/* What all blocks have together, and the most that they and the pages have had */
static size_t now, most, used;
static int looking;
static void look(void)
{
	char text[4096], *line;
	int f = open("/proc/self/smaps_rollup", O_RDONLY);
	ssize_t n = f < 0 ? -1 : read(f, text, sizeof text - 1);
	if (f >= 0) close(f);
	text[n < 0 ? 0 : n] = 0;
	size_t there = (line = strstr(text, "\nAnonymous:")) ? strtoull(line + 11, NULL, 10) * 1024 : 0;
	if (there > used) used = there;
}
static void *add(void *p)
{
	if (p) now += malloc_usable_size(p);
	if (now > most) most = now;
	return p;
}
/* Before a large block goes, its pages are counted. */
static void drop(void *p)
{
	size_t n = malloc_usable_size(p);
	if (looking && n >= 32768) look();
	now -= n;
}
void *malloc(size_t n) { return add(__libc_malloc(n)); }
void *calloc(size_t k, size_t n) { return add(__libc_calloc(k, n)); }
void *memalign(size_t a, size_t n) { return add(__libc_memalign(a, n)); }
void *aligned_alloc(size_t a, size_t n) { return add(__libc_memalign(a, n)); }
int posix_memalign(void **p, size_t a, size_t n) { return (*p = add(__libc_memalign(a, n))) ? 0 : ENOMEM; }
void *realloc(void *p, size_t n) { if (p) drop(p); return add(__libc_realloc(p, n)); }
void free(void *p) { if (p) drop(p); __libc_free(p); }

static void die(const char *a, const char *b) { fprintf(stderr, "memory: %s %s\n", a, b); exit(1); }
static const library *load(const char *path)
{
	void *h = dlopen(path, RTLD_NOW | RTLD_LOCAL);
	const library *(*f)(void);
	if (!h) { fprintf(stderr, "memory: skipped: %s\n", dlerror()); return NULL; }
	*(void **)&f = dlsym(h, "library_get");
	return f ? f() : NULL;
}

enum { MODES = 5, PIECE = 65536, MESSAGE = 100 };
static const char *const modes[MODES] = { "c", "cs", "cm", "d", "ds" };
static uint8_t *data, *packed, *out;
static size_t packed_size, room;

/* One call. It runs in a thread, on a stack where one can see afterward how far down it went. */
typedef struct { const library *lib; const char *mode; int level, done; size_t size, result; } job;
static int can(const library *l, const char *mode)
{
	if (l && mode[1] == 'm' && l->fmts >> R_NO_MESSAGES & 1) return 0;
	return l && l->fmts & 1 && (*mode == 'c' ? mode[1] ? !!l->cs_run : !!l->c_run : mode[1] ? !!l->ds_run : !!l->d_run);
}
static void *work(void *p)
{
	job *j = p;
	const library *l = j->lib;
	if (!l) return NULL;
	int messages = j->mode[1] == 'm';
	void *ctx = *j->mode == 'c' ? l->c_new(j->level, R_RAW, messages ? MESSAGE : j->size) : l->d_new(R_RAW);
	if (!ctx) return NULL; /* it doesn't know this format */
	if (*j->mode == 'd') j->result = j->mode[1] ? l->ds_run(ctx, packed, packed_size, PIECE, out, j->size, PIECE) : l->d_run(ctx, packed, packed_size, out, j->size);
	else if (!j->mode[1]) j->result = l->c_run(ctx, data, j->size, out, room);
	else j->result = l->cs_run(ctx, data, j->size, messages ? MESSAGE : PIECE, out, room, messages ? 0 : PIECE);
	look();
	(*j->mode == 'c' ? l->c_free : l->d_free)(ctx);
	j->done = 1;
	return NULL;
}
static uint8_t *stack;
enum { STACK = 1 << 25, PAINT = 0xA5 };
static size_t stack_used(job *j)
{
	pthread_attr_t about;
	pthread_t thread;
	size_t unused = 0;
	memset(stack, PAINT, STACK);
	pthread_attr_init(&about); pthread_attr_setstack(&about, stack, STACK);
	if (pthread_create(&thread, &about, work, j) || pthread_join(thread, NULL)) die("can't start a thread", "");
	while (stack[unused] == PAINT) unused++;
	return STACK - unused;
}
static void measure(const library *l, const char *mode, int level, size_t size)
{
	job nothing = { 0 }, j = { l, mode, level, 0, size, 0 };
	size_t usual = stack_used(&nothing), had = now, before;
	look(); before = used; most = now; looking = 1;
	size_t deep = stack_used(&j);
	looking = 0;
	if (!j.done) return;
	if (j.result == R_FAIL || (*mode == 'd' && (j.result != size || memcmp(out, data, size)))) fprintf(stderr, "memory: FAILED: %s %s %d\n", l->name, mode, level);
	else printf("%s\t%s\t%d\t%zu\t%zu\t%zu\t%zu\t%zu\n", l->name, mode, level, size, most - had, deep > usual ? deep - usual : 0, used - before, j.result);
}

/* The library gets loaded in the new process, so that all that it keeps is new there. */
static void all_levels(const char *path, const char *list, const char *mode, size_t size)
{
	for (int k = 0, more = 1; more; k++) {
		fflush(stdout);
		pid_t child = fork();
		int status;
		if (!child) {
			const library *l = load(path);
			int count = *mode == 'd' ? 1 : l ? l->nlevels : 0, level = *mode == 'c' && k < count ? l->levels[k] : 0;
			if (!can(l, mode) || k >= count) _exit(1);
			char name[16]; snprintf(name, sizeof name, ",%d,", level);
			if (*mode == 'd' || !list || strstr(list, name)) measure(l, mode, level, size);
			fflush(stdout); _exit(k + 1 >= count);
		}
		if (child < 0 || waitpid(child, &status, 0) < 0) die("can't start a process", "");
		if (!WIFEXITED(status)) fprintf(stderr, "memory: FAILED: %s %s crashed\n", path, mode);
		more = WIFEXITED(status) && !WEXITSTATUS(status);
	}
}

int main(int argc, char **argv)
{
	const char *sizes = "0";
	if (argc > 2 && !strcmp(argv[1], "-s")) { sizes = argv[2]; argv += 2; argc -= 2; }
	char *level = argc > 3 ? strrchr(argv[1], ':') : NULL;
	if (!level) die("usage: memory [-s SIZE,...] MAKER.so:LEVEL FILE A.so[=LEVEL,...]...", "");
	*level++ = 0;
	/* Otherwise, malloc gives whole pages for large sizes, but only until the first ones are freed: up to 4 KB more each. */
	mallopt(M_MMAP_THRESHOLD, 32 << 20);
	prctl(PR_SET_THP_DISABLE, 1, 0, 0, 0); /* A single byte could count 2 MB. */
	FILE *f = fopen(argv[2], "rb");
	if (!f || fseek(f, 0, SEEK_END)) die("can't open", argv[2]);
	size_t all = (size_t)ftell(f); rewind(f);
	uint8_t *file = malloc(all + 64);
	room = all + all / 4 + 65536; packed = malloc(room); out = malloc(room);
	if (!file || !packed || !out || posix_memalign((void **)&stack, 4096, STACK) || fread(file, 1, all, f) != all) die("can't read", argv[2]);
	fclose(f);
	memset(out, 1, room); memset(packed, 1, room); /* so that these pages are there before anything is counted */

	for (const char *s = sizes; *s; s += strcspn(s, ","), s += *s == ',') {
		size_t size = strtoull(s, NULL, 10);
		if (!size || size > all) size = all;
		data = file + (all - size) / 2;
		/* The maker works in a process of its own, too, and leaves the stream in a file. */
		int ends[2]; if (pipe(ends)) die("can't make", "a pipe");
		if (!fork()) {
			const library *maker = load(argv[1]);
			void *ctx = maker && maker->c_run ? maker->c_new(atoi(level), R_RAW, size) : NULL;
			size_t n = ctx ? maker->c_run(ctx, data, size, packed, room) : R_FAIL;
			for (size_t at = 0; n != R_FAIL && at < n; ) { ssize_t w = write(ends[1], packed + at, n - at); if (w <= 0) _exit(1); at += (size_t)w; }
			_exit(0);
		}
		close(ends[1]); packed_size = 0;
		for (ssize_t n; (n = read(ends[0], packed + packed_size, room - packed_size)) > 0; ) packed_size += (size_t)n;
		close(ends[0]); wait(NULL);
		if (!packed_size) die("can't make a stream with", argv[1]);
		for (int i = 3; i < argc; i++) {
			char path[4096], list[256] = ",", *levels;
			snprintf(path, sizeof path, "%s", argv[i]);
			if ((levels = strchr(path, '='))) { *levels++ = 0; snprintf(list, sizeof list, ",%s,", levels); }
			for (int m = 0; m < MODES; m++) {
				if (m == 2 && (size < all || all < 100 * MESSAGE)) continue; /* once is enough */
				all_levels(path, levels ? list : NULL, modes[m], m == 2 ? 100 * MESSAGE : size);
			}
		}
	}
	return 0;
}
