/* bench.c - times libraries on the same data, in one process and in turns, after checking every output once.
 *
 *   bench -m MODE [OPTION...] -R A.so,B.so,... -- FILE...
 *   bench -i -R A.so,B.so,...    only says what is in these: name, version, levels, formats, modes (tabs between)
 *
 *   -m c|d|cs|ds|k   compress, decompress, both of these in pieces ("streaming"), or checksums
 *   -f raw|zlib|gzip what is around the compressed data (default raw)
 *   -s SIZE,...      cut pieces of these sizes out of every file; 0 is the whole file (default). -64 stands for pieces of 1 to
 *                    64 bytes, at random: nothing can get used to one size, as with most real messages
 *   -B BYTES         at most so many bytes of pieces per file, taken from all over it
 *   -k IN,OUT        cs, ds: the sizes of the pieces that input and room for output come in (default 65536,65536)
 *   -k IN,0          cs: every piece is a message, with a flush behind it, in one call with enough room
 *   -n               every piece as if it were the only one: with a new context, or without any if the library has a way
 *                    to do that, and with the time for that. Otherwise, one context does all pieces
 *   -L NAME=LEVEL,.. the levels to run, by the library's own name (such as isa-l=1,2). One -L per library. Default: all
 *   -S A.so:LEVEL,.. d, ds: who makes the streams. Or a folder that -w has made, for those of whole files
 *   -w DIR           only write the streams to DIR/MAKER-LEVEL/FILE.raw (.zlib, .gz), and FILE beside each
 *   -V A.so,...      decoders that check the compressors' output, too. The judge (judge.h) always does.
 *   -r ROUNDS        how often everything is timed (default 7)
 *   -T SECONDS       about how long all rounds may take together. Slow libraries then get fewer of them.
 *   -a               all libraries get the same rounds (at least three, also if the time is up), and one more column has
 *                    the times of all rounds, with commas between. Whoever compares two libraries round by round isn't misled
 *                    by a CPU that changes its speed.
 *   -x 1|2|3|4       makes the libraries believe that the CPU only has this x86-64 level: SSE2, SSE4.2 and PCLMULQDQ,
 *                    AVX2 and BMI2, or AVX-512 without its newer extensions. That works for those that ask CPUID at run
 *                    time (XGETBV still tells about AVX-512), on Linux and a CPU with the feature cpuid_fault. The C
 *                    library's memcpy stays the same.
 *   -t NAME          a name for this machine
 *
 * Prints a line per library, level, stream maker, file and size, with tabs between:
 *   machine mode format library level maker file size pieces bytes compressed-bytes best median rounds
 * The times are nanoseconds for all pieces together. If a result was wrong, they are FAILED, and stderr says why. It also
 * names the libraries that can't be loaded. They are skipped.
 */
#define _GNU_SOURCE
#include "judge.h"
#include <dlfcn.h>
#include <stdio.h>
#include <sys/stat.h>
#include <time.h>
#include <unistd.h>
#if defined(__x86_64__)
#include <cpuid.h>
#include <immintrin.h>
#ifdef __linux__
#include <asm/prctl.h>
#include <signal.h>
#include <sys/syscall.h>
#include <ucontext.h>
#endif
#endif
#ifdef __APPLE__
#include <pthread/qos.h>
#endif

enum {
	MAX_LIBS = 64, MAX_RUNS = 512, MAX_ROUNDS = 1000,
	GUARD = 64,		/* bytes behind the output that nobody may write to */
	MIN_ROUNDS = 3		/* also if the time is up */
};
static const double SLOW = 2e8;	/* a pass this long (in ns) counts as a round even when it is the first, checked one */

typedef struct { const uint8_t *data, *packed; size_t size, packed_size; } piece;
typedef struct { const library *lib; int level; const char *name, *folder; } maker;

/* One library at one level. For checksums, level 0 is CRC-32 and 1 is Adler-32. */
typedef struct {
	const library *lib;
	int level, failed, varies, planned, done;
	void *ctx;
	uint64_t result;	/* everything that the calls of one pass return, added up */
	size_t packed;
	double *times, first;	/* of the timed passes, and of the one in front of them */
} run;

static const char *machine = "", *write_to, *mode = "c", *file_name;
static int compressing, streaming, sums, new_contexts, all_times, fmt = R_RAW, rounds = 7;
static size_t in_piece = 65536, out_piece = 65536, out_cap;
static uint8_t *out, *back;	/* where the libraries write, and where their output is decoded for a check */
static const char *const fmt_names[] = { "raw", "zlib", "gzip" }, *const suffixes[] = { "raw", "zlib", "gz" };

static double now(void)
{
#ifdef __APPLE__
	return (double)clock_gettime_nsec_np(CLOCK_UPTIME_RAW); /* the usual clock only ticks once per microsecond there */
#else
	struct timespec ts;
	clock_gettime(CLOCK_MONOTONIC, &ts);
	return (double)ts.tv_sec * 1e9 + (double)ts.tv_nsec;
#endif
}
static void die(const char *a, const char *b) { fprintf(stderr, "bench: %s %s\n", a, b ? b : ""); exit(1); }
static void *get(size_t n)
{
	void *p;
	if (posix_memalign(&p, 4096, n + 4096)) die("out of memory", NULL);
	return memset(p, 0, n + 4096); /* so that nobody has to wait for the system to hand out pages */
}
static int split(char *s, char **v, int max)
{
	int n = 0;
	for (char *t = strtok(s, ","); t && n < max; t = strtok(NULL, ",")) v[n++] = t;
	return n;
}
static const library *load(const char *path)
{
	void *h = dlopen(path, RTLD_NOW | RTLD_LOCAL);
	const library *(*f)(void);
	if (!h) { fprintf(stderr, "bench: skipped: %s\n", dlerror()); return NULL; }
	*(void **)&f = dlsym(h, "library_get");
	if (!f) die("no library_get in", path);
	const library *l = f();
	if (!l) fprintf(stderr, "bench: skipped: %s: nothing in it for this CPU\n", path);
	return l;
}

/* Some AVX2 code returns with dirty upper halves; that must not slow down whoever comes next. */
#if defined(__x86_64__)
__attribute__((target("avx"))) static void clean_registers(void) { _mm256_zeroupper(); }
#else
static void clean_registers(void) {}
#endif

static long asked; /* how often somebody has asked for the CPU's features since -x hides them */
#if defined(__x86_64__) && defined(__linux__)
static int level_shown; /* of x86-64: 1 to 4 */

/* What a CPU of that level says, instead of what this one says */
static void hide_features(uint32_t leaf, uint32_t sub, uint32_t *a, uint32_t *b, uint32_t *c, uint32_t *d)
{
	/* The bits that stay, for levels 1 to 4. Leaf 1: CMPXCHG16B and RDRAND; then SSE3 to SSE4.2, PCLMULQDQ, POPCNT, AES; then
	 * all. Leaf 7: fast REP MOVSB; then BMI, AVX2, ADX; then AVX-512 F, DQ, CD, BW, VL. Extended leaf 1: LZCNT from level 3 on. */
	static const uint32_t leaf1[] = { 0x40002000, 0x42982203, ~0u, ~0u }, leaf7[] = { 0x200, 0x200, 0x80328, 0xd00b0328 };
	int i = level_shown - 1;
	if (leaf == 1) *c &= leaf1[i];
	else if (leaf == 7 && sub == 0) { *b &= leaf7[i]; *c = 0; *d &= 1 << 4; }
	else if (leaf == 7) *a = *b = *c = *d = 0;
	else if (leaf == 0x80000001) *c &= level_shown < 3 ? 1 : 0x21;
}
/* The system makes CPUID fail, and this answers in its place. */
static void on_cpuid(int signal_number, siginfo_t *info, void *context)
{
	greg_t *r = ((ucontext_t *)context)->uc_mcontext.gregs;
	const uint8_t *code = (const uint8_t *)r[REG_RIP];
	uint32_t leaf = (uint32_t)r[REG_RAX], sub = (uint32_t)r[REG_RCX], a, b, c, d;
	(void)info; asked++;
	if (code[0] != 0x0f || code[1] != 0xa2) { signal(signal_number, SIG_DFL); return; } /* a real crash */
	syscall(SYS_arch_prctl, ARCH_SET_CPUID, 1);
	__cpuid_count(leaf, sub, a, b, c, d);
	syscall(SYS_arch_prctl, ARCH_SET_CPUID, 0);
	hide_features(leaf, sub, &a, &b, &c, &d);
	r[REG_RAX] = a; r[REG_RBX] = b; r[REG_RCX] = c; r[REG_RDX] = d; r[REG_RIP] += 2;
}
static void show_level(int level)
{
	struct sigaction act = { .sa_sigaction = on_cpuid, .sa_flags = SA_SIGINFO };
	level_shown = level;
	if (level < 1 || level > 4 || sigaction(SIGSEGV, &act, NULL) || syscall(SYS_arch_prctl, ARCH_SET_CPUID, 0)) die("this CPU can't pretend to be another one", NULL);
}
#else
static void show_level(int level) { (void)level; die("-x is only there for Linux on x86", NULL); }
#endif

static void *make_context(const library *l, int level, size_t size) { return compressing ? l->c_new(level, fmt, size) : l->d_new(fmt); }
static void free_context(const library *l, void *ctx) { (compressing ? l->c_free : l->d_free)(ctx); }

/* Calls the library for n pieces of up to `size` bytes, and adds up what it returns. */
static uint64_t pass(const run *r, const piece *p, size_t n, size_t size)
{
	const library *l = r->lib;
	uint64_t sum = 0;
#define FOR_ALL(CALL) for (size_t i = 0; i < n; i++) sum += (CALL)
#define IN_CONTEXT(CALL) for (size_t i = 0; i < n; i++) { \
		void *ctx = new_contexts ? make_context(l, r->level, size) : r->ctx; \
		sum += (CALL); \
		if (new_contexts) free_context(l, ctx); \
	}
	if (sums && r->level) FOR_ALL(l->adler32(1, p[i].data, p[i].size));
	else if (sums) FOR_ALL(l->crc32(0, p[i].data, p[i].size));
	else if (compressing && streaming) IN_CONTEXT(l->cs_run(ctx, p[i].data, p[i].size, in_piece, out, out_cap, out_piece))
	else if (streaming) IN_CONTEXT(l->ds_run(ctx, p[i].packed, p[i].packed_size, in_piece, out, p[i].size, out_piece))
	else if (compressing && new_contexts && l->c_once) FOR_ALL(l->c_once(r->level, fmt, p[i].data, p[i].size, out, out_cap));
	else if (compressing) IN_CONTEXT(l->c_run(ctx, p[i].data, p[i].size, out, out_cap))
	else if (new_contexts && l->d_once) FOR_ALL(l->d_once(fmt, p[i].packed, p[i].packed_size, out, p[i].size));
	else IN_CONTEXT(l->d_run(ctx, p[i].packed, p[i].packed_size, out, p[i].size))
	return sum;
}

/* Decoders for -V, beside the judge */
static struct { const library *lib; void *ctx; } check[8];
static int nchecks;

/* Whether a call has returned the right thing. Returns NULL if so, or what is wrong. */
static const char *wrong(const run *r, const piece *p, uint64_t result)
{
	size_t size = p->size;
	static char text[100];
	if (sums) return result == (r->level ? judge_adler32(1, p->data, size) : judge_crc32(0, p->data, size)) ? NULL : "wrong checksum";
	if (result == R_FAIL) return "it reports an error";
	if (!compressing) {
		if (result != size || memcmp(out, p->data, size)) return "wrong output";
		for (int i = 0; i < GUARD; i++) if (out[size + i] != 0xAA) return "it writes behind the end of the output";
		return NULL;
	}
	const char *why = judge(fmt, out, result, p->data, size, out_piece ? 0 : in_piece, NULL);
	for (int i = 0; i < nchecks && !why; i++) {
		if (!check[i].ctx) continue;
		memset(back, 0x55, size);
		if (check[i].lib->d_run(check[i].ctx, out, result, back, size) != size || memcmp(back, p->data, size)) {
			snprintf(text, sizeof text, "%s can't decode it", check[i].lib->name);
			why = text;
		}
		clean_registers();
	}
	return why;
}

/* The first pass, one piece at a time, checks all outputs. */
static void check_all(run *r, const piece *p, size_t n, size_t size)
{
	r->result = r->packed = 0;
	for (size_t i = 0; i < n; i++) {
		if (!sums) memset(out, 0xAA, p[i].size + GUARD); /* or a library that does nothing could pass with another one's output */
		double t = now();
		uint64_t result = pass(r, p + i, 1, size);
		r->first += now() - t;
		clean_registers();
		const char *why = wrong(r, p + i, result);
		if (why) {
			fprintf(stderr, "bench: FAILED: %s %d, %s, size %zu, piece %zu: %s\n", r->lib->name, r->level, file_name, p[i].size, i, why);
			r->failed = 1;
			return;
		}
		r->result += result;
		r->packed += compressing ? result : p[i].packed_size;
	}
}

/* Gives everyone the same time, but not more than `rounds` rounds: what the fast ones leave over goes to the slow ones.
 * `time` is for all together, 0 = no limit. */
static void plan(run *r, int n, double time)
{
	double each = time / n;
	if (all_times) {
		double all = 0;
		for (int i = 0; i < n; i++) all += r[i].first;
		int can = time && time < all * rounds ? (int)(time / all) : rounds, least = R_MIN(3, rounds);
		for (int i = 0; i < n; i++) r[i].planned = can > least ? can : least;
		return;
	}
	for (int again = 0; time && again < 20; again++) {
		double used = 0;
		int hungry = 0;
		for (int i = 0; i < n; i++) if (!r[i].failed) {
			used += R_MIN(r[i].first * rounds, each);
			hungry += r[i].first * rounds > each;
		}
		if (!hungry) break;
		each += (time - used) / hungry;
	}
	for (int i = 0; i < n; i++) {
		int slow = r[i].first >= SLOW, least = slow ? 0 : R_MIN(MIN_ROUNDS, rounds);
		double can = time ? each / r[i].first : rounds;
		r[i].planned = can >= rounds ? rounds : can <= least ? least : (int)can;
		if (slow) r[i].times[r[i].done++] = r[i].first;
	}
}

static uint32_t rnd(uint32_t below)
{
	static uint32_t x = 1;
	x ^= x << 13; x ^= x >> 17; x ^= x << 5;
	return x % below;
}

/* One pass over everything. Returns its time. */
static double timed(run *r, const piece *p, size_t n, size_t size)
{
	clean_registers();
	pass(r, p, R_MIN(n / 16, 512), size); /* the others have left their own data in the caches */
	long before = asked;
	double t = now();
	uint64_t result = pass(r, p, n, size);
	t = now() - t;
	if (asked != before) fprintf(stderr, "bench: too slow with -x: %s asks for the CPU's features again and again\n", r->lib->name);
	if (result != r->result && !r->varies) {
		if (compressing) { /* Some start with the statistics of their last call. That is fine if the output is right again. */
			run again = *r;
			check_all(&again, p, n, size);
			r->varies = 1; r->failed = again.failed;
		} else {
			fprintf(stderr, "bench: FAILED: %s %d, %s, size %zu: another result than in the first round\n", r->lib->name, r->level, file_name, size);
			r->failed = 1;
		}
	}
	return t;
}

/* Gives the pieces the same sizes in another order, and all runs the sum of the checksums that they have to get now. */
static void mix_sizes(run *r, int n, piece *p, size_t np)
{
	uint64_t all[2] = { 0, 0 };
	for (size_t i = np; i-- > 0;) {
		size_t k = rnd((uint32_t)i + 1), size = p[i].size;
		p[i].size = p[k].size; p[k].size = size;
		all[0] += judge_crc32(0, p[i].data, p[i].size);
		all[1] += judge_adler32(1, p[i].data, p[i].size);
	}
	for (int i = 0; i < n; i++) r[i].result = all[r[i].level];
}

static void time_all(run *r, int n, piece *p, size_t np, size_t size, int mixed, double time)
{
	static int order[MAX_RUNS];
	for (int i = 0; i < n; i++) {
		order[i] = i;
		if (time && np > 1 && r[i].first < SLOW && !r[i].failed) r[i].first = timed(&r[i], p, np, size); /* without a clock call per piece */
	}
	plan(r, n, time);
	for (int round = 0; round < rounds; round++) {
		for (int i = n - 1; i > 0; i--) { int k = (int)rnd((uint32_t)i + 1), t = order[i]; order[i] = order[k]; order[k] = t; }
		if (sums && mixed) mix_sizes(r, n, p, np); /* only they tell the CPU what comes next, and it can learn hundreds of them by heart */
		for (int i = 0; i < n; i++) {
			run *q = &r[order[i]];
			/* who gets fewer rounds than the others has them spread over the whole time */
			if (!q->failed && (round + 1) * q->planned / rounds > round * q->planned / rounds) q->times[q->done++] = timed(q, p, np, size);
		}
	}
	clean_registers();
}

static int by_value(const void *a, const void *b) { double x = *(const double *)a, y = *(const double *)b; return (x > y) - (x < y); }

/* The levels to run: those given with -L, or all */
static int levels(const library *l, char *const *wanted, int n, int *v)
{
	int count = 0;
	size_t len = strlen(l->name);
	for (int i = 0; i < n; i++) {
		if (strncmp(wanted[i], l->name, len) || wanted[i][len] != '=') continue;
		for (char *s = wanted[i] + len + 1; *s && count < 32; s += *s == ',') v[count++] = (int)strtol(s, &s, 10);
		return count;
	}
	for (; count < l->nlevels && count < 32; count++) v[count] = l->levels[count];
	return count;
}

static void *read_file(const char *path, size_t *size)
{
	FILE *f = fopen(path, "rb");
	if (!f) die("can't open", path);
	fseek(f, 0, SEEK_END);
	size_t n = (size_t)ftell(f);
	rewind(f);
	void *p = get(n);
	if (fread(p, 1, n, f) != n) die("can't read", path);
	fclose(f);
	*size = n;
	return p;
}
static void save(const char *path, const void *p, size_t n)
{
	FILE *f = fopen(path, "wb");
	if (!f || fwrite(p, 1, n, f) != n || fclose(f)) die("can't write", path);
}

/* Makes the streams for all pieces, or reads them, and returns the memory they are in. */
static uint8_t *make_streams(const maker *m, piece *p, size_t np, size_t size)
{
	uint8_t *streams;
	void *ctx = NULL;
	size_t at = 0, cap = np * size + np * size / 4 + np * 512 + 65536;
	if (m->folder) {
		char from[4096];
		snprintf(from, sizeof from, "%s/%s.%s", m->folder, file_name, suffixes[fmt]);
		if (np > 1) die("a folder only has streams of whole files:", m->folder);
		streams = read_file(from, &cap);
	} else {
		if (!(ctx = m->lib->c_new(m->level, fmt, size))) die("can't make streams in this format or with this level:", m->name);
		streams = get(cap);
	}
	for (size_t i = 0; i < np; i++) {
		size_t k = m->folder ? cap : m->lib->c_run(ctx, p[i].data, p[i].size, streams + at, cap - at);
		const char *why = k == R_FAIL ? "it reports an error" : judge(fmt, streams + at, k, p[i].data, p[i].size, 0, NULL);
		if (why) {
			fprintf(stderr, "bench: can't use the stream of %s %d, %s, size %zu, piece %zu: %s\n", m->name, m->level, file_name, p[i].size, i, why);
			exit(1);
		}
		p[i].packed = streams + at; p[i].packed_size = k;
		at += k;
	}
	if (ctx) m->lib->c_free(ctx);
	clean_registers();
	return streams;
}
static void write_stream(const maker *m, const char *path, size_t size, const piece *p)
{
	char to[4096];
	mkdir(write_to, 0777);
	int n = snprintf(to, sizeof to, "%s/%s-%d", write_to, m->name, m->level);
	mkdir(to, 0777);
	n += snprintf(to + n, sizeof to - (size_t)n, "/%s", file_name);
	unlink(to);
	if (link(path, to)) save(to, p->data, size); /* a copy only if it is on another disk */
	snprintf(to + n, sizeof to - (size_t)n, ".%s", suffixes[fmt]);
	save(to, p->packed, p->packed_size);
}

static void describe(const library *l)
{
	printf("%s\t%s\t", l->name, l->version);
	for (int i = 0; i < l->nlevels; i++) printf("%s%d", i ? "," : "", l->levels[i]);
	for (int i = 0, any = 0; i < 3; i++) if (l->fmts >> i & 1) printf("%c%s", any++ ? ',' : '\t', fmt_names[i]);
	printf("\t%s%s%s%s%s\n", l->c_run ? "c " : "", l->d_run ? "d " : "", l->cs_run ? "cs " : "", l->ds_run ? "ds " : "", l->crc32 || l->adler32 ? "k " : "");
}

int main(int argc, char **argv)
{
	char *lib_paths[MAX_LIBS], *maker_paths[MAX_LIBS], *check_paths[8], *wanted[MAX_LIBS], *sizes[64] = { "0" };
	const library *libs[MAX_LIBS];
	static maker makers[MAX_LIBS];
	int nlibs = 0, nmakers = 0, nwanted = 0, nsizes = 1, info = 0, o;
	size_t budget = 0;
	double seconds = 0, spent = 0;
	static run r[MAX_RUNS];

	while ((o = getopt(argc, argv, "ianm:f:s:B:k:L:S:w:V:r:T:t:R:x:")) != -1) switch (o) {
	case 'i': info = 1; break;
	case 'a': all_times = 1; break;
	case 'n': new_contexts = 1; break;
	case 'm': mode = optarg; break;
	case 'f': for (fmt = 2; fmt >= 0 && strcmp(optarg, fmt_names[fmt]); fmt--) {} if (fmt < 0) die("no such format:", optarg); break;
	case 's': nsizes = split(optarg, sizes, 64); break;
	case 'B': budget = strtoull(optarg, NULL, 0); break;
	case 'k': if (sscanf(optarg, "%zu,%zu", &in_piece, &out_piece) != 2 || !in_piece) die("-k needs two sizes, not", optarg); break;
	case 'L': if (nwanted == MAX_LIBS) die("too many -L", NULL); wanted[nwanted++] = optarg; break;
	case 'S': nmakers = split(optarg, maker_paths, MAX_LIBS); break;
	case 'w': write_to = optarg; break;
	case 'V': nchecks = split(optarg, check_paths, 8); break;
	case 'r': rounds = atoi(optarg); if (rounds < 1 || rounds > MAX_ROUNDS) die("bad number of rounds:", optarg); break;
	case 'T': seconds = atof(optarg); break;
	case 't': machine = optarg; break;
	case 'R': nlibs = split(optarg, lib_paths, MAX_LIBS); break;
	case 'x': show_level(atoi(optarg)); break;
	default: return 2;
	}
	if (strcmp(mode, "c") && strcmp(mode, "cs") && strcmp(mode, "d") && strcmp(mode, "ds") && strcmp(mode, "k")) die("no such mode:", mode);
	compressing = *mode == 'c'; streaming = mode[1] == 's'; sums = *mode == 'k';
	if (!out_piece && !compressing) die("only a compressor has flushes: -k", NULL);
	if (write_to && *mode != 'd') die("the streams that -w writes are made for -m d", NULL);
#ifdef __APPLE__
	pthread_set_qos_class_self_np(QOS_CLASS_USER_INTERACTIVE, 0); /* the fast cores */
#endif
	{ int k = 0; for (int i = 0; i < nlibs; i++) if ((libs[k] = load(lib_paths[i]))) k++; nlibs = k; }
	if (info) { for (int i = 0; i < nlibs; i++) describe(libs[i]); return 0; }
	{ int k = 0; for (int i = 0; i < nchecks; i++) if ((check[k].lib = load(check_paths[i]))) k++; nchecks = k; }
	int there = 0;
	for (int i = 0; i < nmakers; i++) {
		char *path = maker_paths[i], *level = strrchr(path, ':');
		struct stat about;
		if (!stat(path, &about) && S_ISDIR(about.st_mode)) {
			while (path[strlen(path) - 1] == '/') path[strlen(path) - 1] = 0;
			char *name = strdup(strrchr(path, '/') ? strrchr(path, '/') + 1 : path);
			if (!(level = strrchr(name, '-'))) die("this folder isn't called MAKER-LEVEL:", path);
			*level = 0;
			makers[there++] = (maker){ NULL, atoi(level + 1), name, path };
			continue;
		}
		if (!level) die("-S needs a level, as in zlib.so:6, or a folder, not", path);
		*level = 0;
		const library *l = load(path);
		if (!l) continue;
		if (!l->c_run) die("no compressor in", path);
		makers[there++] = (maker){ l, atoi(level + 1), l->name, NULL };
	}
	nmakers = there;
	if (compressing || sums) { nmakers = 1; makers[0] = (maker){ NULL, 0, "-", NULL }; }
	else if (!nmakers) die("d and ds need somebody who makes the streams: -S", NULL);
	if (write_to) { nlibs = 0; nsizes = 1; sizes[0] = "0"; }
	else if (!nlibs) die("there is nothing to time: -R", NULL);

	for (int f = optind; f < argc; f++) {
		size_t file_size;
		uint8_t *data = read_file(argv[f], &file_size);
		file_name = strrchr(argv[f], '/') ? strrchr(argv[f], '/') + 1 : argv[f];
		out_cap = file_size + file_size / 4 + 65536;
		if (!out_piece) out_cap += file_size / in_piece * 256; /* for each message, isa-l 0 has a header of 109 bytes */
		out = get(out_cap); back = get(file_size);

		for (int s = 0; s < nsizes; s++) {
			long long listed = strtoll(sizes[s], NULL, 0);
			size_t size = listed ? (size_t)llabs(listed) : file_size, mean = listed < 0 ? size / 2 + 1 : size;
			if (size > file_size) continue;
			size_t np = size ? file_size / mean : 1;
			if (budget && np * mean > budget) np = budget / mean;
			np = np ? np : 1;
			size_t total = 0, step = np > 1 ? (file_size - size) / (np - 1) : 0;
			piece *p = get(np * sizeof *p);
			for (size_t i = 0; i < np; i++) {
				p[i].data = data + i * step;
				total += p[i].size = listed < 0 ? 1 + rnd((uint32_t)size) : size;
			}

			for (int m = 0; m < nmakers; m++) {
				const maker *by = &makers[m];
				uint8_t *streams = compressing || sums ? NULL : make_streams(by, p, np, size);
				if (write_to) write_stream(by, argv[f], size, p);

				int n = 0;
				for (int i = 0; i < nlibs; i++) {
					const library *l = libs[i];
					int v[32] = { by->level }, nv = 1;
					if (sums) { nv = 0; if (l->crc32) v[nv++] = 0; if (l->adler32) v[nv++] = 1; }
					else if (!(l->fmts >> fmt & 1) || (compressing ? streaming ? !l->cs_run || (!out_piece && l->fmts >> R_NO_MESSAGES & 1) : !l->c_run : streaming ? !l->ds_run : !l->d_run)) continue;
					else if (compressing) nv = levels(l, wanted, nwanted, v);
					for (int k = 0; k < nv; k++) {
						void *ctx = sums ? NULL : make_context(l, v[k], size);
						if (!sums && !ctx) {
							if (f == optind && compressing) fprintf(stderr, "bench: %s has no level %d in this format\n", l->name, v[k]);
							else if (f == optind) fprintf(stderr, "bench: %s can't read this format\n", l->name);
							continue;
						}
						if (n == MAX_RUNS) die("too many libraries and levels", NULL);
						r[n++] = (run){ .lib = l, .level = v[k], .ctx = ctx, .times = get((size_t)(rounds + 1) * sizeof(double)) };
					}
				}

				for (int i = 0; i < nchecks; i++) check[i].ctx = compressing && check[i].lib->d_run && check[i].lib->fmts >> fmt & 1 ? check[i].lib->d_new(fmt) : NULL;
				for (int i = 0; i < n; i++) check_all(&r[i], p, np, size);

				/* a fair part of the time that is left */
				int groups = ((argc - f) * nsizes - s) * nmakers - m;
				double start = now(), left = seconds * 1e9 - spent;
				time_all(r, n, p, np, size, listed < 0, seconds ? (left > 1 ? left : 1) / groups : 0);
				spent += now() - start;
				for (int i = 0; i < nchecks; i++) if (check[i].ctx) check[i].lib->d_free(check[i].ctx);

				for (int i = 0; i < n; i++) {
					run *q = &r[i];
					printf("%s\t%s\t%s\t%s\t%d\t%s\t%s\t%lld\t%zu\t%zu\t%zu\t", machine, mode, fmt_names[fmt], q->lib->name, q->level, by->name, file_name, listed, np, total, q->packed);
					char *all = get(32 * (size_t)q->done + 1), *end = all;
					for (int k = 0; all_times && k < q->done; k++) end += sprintf(end, "%c%.0f", k ? ',' : '\t', q->times[k]);
					qsort(q->times, (size_t)q->done, sizeof(double), by_value);
					if (q->failed) printf("FAILED\t-\t0\n");
					else printf("%.0f\t%.0f\t%d%s\n", q->times[0], q->times[q->done / 2], q->done, all);
					free(all);
					if (q->ctx) free_context(q->lib, q->ctx);
					free(q->times);
				}
				fflush(stdout);
				free(streams);
			}
			free(p);
		}
		free(data); free(out); free(back);
	}
	return 0;
}
