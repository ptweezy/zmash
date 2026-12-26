/*
 * portable.c - tests the C library on any system that has a C compiler. It makes its own data, and has its own decoder and
 * its own writer of random streams. So it only needs the library, and memcmp(), memcpy() and memset().
 *
 *	portable [ROUNDS [SEED]]	500 rounds, the default, take about a second.
 *
 * The random numbers are the same everywhere, so another computer can repeat what fails. For a system without stdio.h,
 * define FREESTANDING, provide test_print(), and call test_main(). The buffers take five times MAX_SIZE.
 */
#include "zmash.h"
#include <string.h>

#ifndef MAX_SIZE
#  define MAX_SIZE 100000	/* more than two windows, so that the largest offsets and what lies beyond are tested */
#endif
#define GUARD 64		/* so many bytes behind every output have to stay as they are */
/* For a function that fills an array: without it, GCC 11 to 13 can use the old values after a call on ARM64 (GCC bug 113787). */
#if defined(__GNUC__) && __GNUC__ >= 11 && !defined(__clang__)
#  define NOIPA __attribute__((noipa))
#else
#  define NOIPA
#endif

typedef unsigned char byte;
static byte data[MAX_SIZE + GUARD], packed[2 * MAX_SIZE + GUARD], out[MAX_SIZE + GUARD], right[MAX_SIZE];
static uint32_t failures, round_number, random_state;
static uint32_t made, made_sum;	/* how many bytes the compressor has made, and their CRC-32 */
static zmash_decompressor *decompressor;
static zmash_stream_decompressor *stream_decompressor;

#ifdef FREESTANDING
void test_print(const char *text);
#else
#  include <stdio.h>
#  include <stdlib.h>
static void test_print(const char *text) { fputs(text, stdout); fflush(stdout); }
#endif

static void print_number(const char *before, uint32_t n)
{
	char text[11], *p = text + 10;
	for (*p = 0; *--p = (char)('0' + n % 10), n /= 10;)
		;
	test_print(before);
	test_print(p);
}
#define CHECK(x) ((x) ? (void)0 : wrong(__LINE__, #x))
static void wrong(uint32_t line, const char *what)
{
	if (++failures > 20)
		return;
	print_number("portable.c:", line);
	print_number(": in round ", round_number);
	test_print(", this is wrong: ");
	test_print(what);
	test_print("\n");
}

/* A random number below n */
static uint32_t rnd(uint32_t n)
{
	random_state ^= random_state << 13;
	random_state ^= random_state >> 17;
	random_state ^= random_state << 5;
	return (uint32_t)((uint64_t)random_state * n >> 32);
}
/* Smaller numbers are more likely, and all sizes of numbers equally so. */
static uint32_t skewed(uint32_t n) { return rnd(rnd(rnd(n) + 1) + 1); }

static uint32_t crc32(uint32_t crc, const byte *p, size_t n)
{
	for (crc = ~crc; n; n--) {
		crc ^= *p++;
		for (int bit = 0; bit < 8; bit++)
			crc = crc >> 1 ^ (crc & 1) * 0xedb88320;
	}
	return ~crc;
}
static uint32_t adler32(uint32_t adler, const byte *p, size_t n)
{
	uint32_t a = adler & 0xffff, b = adler >> 16;
	for (; n; n--) {
		a = (a + *p++) % 65521;
		b = (b + a) % 65521;
	}
	return b << 16 | a;
}

/* Codes */

/* By symbol: the length, or 0 if it has no code, and the code with its first bit lowest */
typedef struct {
	int num;
	byte len[288];
	uint16_t bits[288];
} code;

/* The lowest bits of v in reverse order */
static uint16_t reversed(uint32_t v, int bits)
{
	v = (v & 0x5555) << 1 | (v >> 1 & 0x5555);
	v = (v & 0x3333) << 2 | (v >> 2 & 0x3333);
	v = (v & 0x0f0f) << 4 | (v >> 4 & 0x0f0f);
	v = (v & 0x00ff) << 8 | (v >> 8 & 0x00ff);
	return (uint16_t)(v >> (16 - bits));
}
/* Turns lengths into codes. Returns 0 if there are too many codes, or too few. A single one of 1 bit is fine, too, or none. */
NOIPA static int make_code(code *c)
{
	uint32_t next = 0, codes = 0;
	for (int len = 1; len < 16; len++) {
		next <<= 1;
		for (int s = 0; s < c->num; s++)
			if (c->len[s] == len) {
				c->bits[s] = reversed(next++, len);
				codes++;
			}
		if (next > 1u << len)
			return 0;
	}
	return next == 1u << 15 || !codes || (codes == 1 && next == 1u << 14);
}
static void static_codes(code *litlen, code *offset)
{
	litlen->num = 288;
	for (int s = 0; s < 288; s++)
		litlen->len[s] = s < 144 ? 8 : s < 256 ? 9 : s < 280 ? 7 : 8;
	offset->num = 32;
	memset(offset->len, 5, 32);
	make_code(litlen);
	make_code(offset);
}

static const uint16_t len_base[] = {
	3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115, 131, 163, 195, 227, 258
};
static const byte len_extra[] = { 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0 };
static const uint16_t offset_base[] = {
	1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769,
	1025, 1537, 2049, 3073, 4097, 6145, 8193, 12289, 16385, 24577
};
static const byte offset_extra[] = {
	0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12, 13, 13
};
static const byte precode_order[] = { 16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15 };

/* A decoder that is as simple as possible. It says what has to come out, and which error it is. */

typedef struct {
	const byte *in;
	size_t end, pos;	/* in bits */
	size_t n, room;		/* bytes in right[] */
} reader;

/* Behind the end of the input come zeros. */
static uint32_t peek(const reader *r, size_t pos, int n)
{
	uint32_t v = 0;
	for (int i = 0; i < 4; i++)
		if (pos / 8 + (size_t)i < r->end / 8)
			v |= (uint32_t)r->in[pos / 8 + (size_t)i] << 8 * i;
	return v >> pos % 8 & ((1u << n) - 1);
}
static int find_symbol(const reader *r, const code *c, size_t pos)
{
	const uint32_t bits = peek(r, pos, 15);
	for (int s = 0; s < c->num; s++)
		if (c->len[s] && !((bits ^ c->bits[s]) & ((1u << c->len[s]) - 1)))
			return s;
	return -1;
}
/* An invalid code only counts as one if there are 15 more bits. */
static zmash_status invalid(const reader *r, size_t pos)
{
	return pos + 15 > r->end ? ZMASH_TRUNCATED : ZMASH_BAD_DATA;
}

static zmash_status read_symbols(reader *r, const code *litlen, const code *offset)
{
	for (;;) {
		size_t at = r->pos;
		int s = find_symbol(r, litlen, at);
		if (s < 0 || s > 285)
			return invalid(r, at);
		at += litlen->len[s];
		if (s <= 256) {
			if (at > r->end)
				return ZMASH_TRUNCATED;
			r->pos = at;
			if (s == 256)
				return ZMASH_OK;
			if (r->n == r->room)
				return ZMASH_NO_SPACE;
			right[r->n++] = (byte)s;
			continue;
		}
		s -= 257;
		size_t len = len_base[s] + peek(r, at, len_extra[s]);
		at += len_extra[s];
		s = find_symbol(r, offset, at);
		if (s < 0 || s > 29)
			return invalid(r, at);
		at += offset->len[s];
		const size_t distance = offset_base[s] + peek(r, at, offset_extra[s]);
		at += offset_extra[s];
		if (at > r->end)
			return ZMASH_TRUNCATED;
		if (distance > r->n)
			return ZMASH_BAD_DATA;
		if (len > r->room - r->n)
			return ZMASH_NO_SPACE;
		for (; len; len--, r->n++)
			right[r->n] = right[r->n - distance];
		r->pos = at;
	}
}

static zmash_status read_codes(reader *r, code *litlen, code *offset)
{
	static byte lens[286 + 30 + 138];
	static code pre;
	const uint32_t counts = peek(r, r->pos, 14);
	const int num_litlen = 257 + (int)(counts & 31), num_offset = 1 + (int)(counts >> 5 & 31), num_pre = 4 + (int)(counts >> 10);
	int n = 0, valid = 1, num = num_litlen + num_offset, codes = 0;

	r->pos += 14;
	if (r->pos > r->end)
		return ZMASH_TRUNCATED;
	if (num_litlen > 286 || num_offset > 30)
		return ZMASH_BAD_DATA;
	pre.num = 19;
	memset(pre.len, 0, 19);
	for (int i = 0; i < num_pre; i++, r->pos += 3) {
		pre.len[precode_order[i]] = (byte)peek(r, r->pos, 3);
		codes += pre.len[precode_order[i]] != 0;
	}
	if (r->pos > r->end)
		return ZMASH_TRUNCATED;
	if (!make_code(&pre) || codes < 2)
		return ZMASH_BAD_DATA;
	while (n < num) {
		const int s = find_symbol(r, &pre, r->pos), extra = s < 16 ? 0 : s == 16 ? 2 : s == 17 ? 3 : 7;
		int count = 1;
		byte len = (byte)s;
		if (s > 15) {
			len = s == 16 && n ? lens[n - 1] : 0;
			valid &= s != 16 || n;
			count = (s == 18 ? 11 : 3) + (int)peek(r, r->pos + pre.len[s], extra);
		}
		r->pos += (size_t)(pre.len[s] + extra);
		if (r->pos > r->end)
			return ZMASH_TRUNCATED;
		for (; count; count--)
			lens[n++] = len;
	}
	if (!valid || n != num || !lens[256])
		return ZMASH_BAD_DATA;
	memcpy(litlen->len, lens, (size_t)(litlen->num = num_litlen));
	memcpy(offset->len, lens + num_litlen, (size_t)(offset->num = num_offset));
	return make_code(litlen) && make_code(offset) ? ZMASH_OK : ZMASH_BAD_DATA;
}

static zmash_status read_blocks(reader *r)
{
	static code litlen, offset;
	for (;;) {
		const uint32_t header = peek(r, r->pos, 3);
		zmash_status status = ZMASH_OK;
		r->pos += 3;
		if (r->pos > r->end)
			return ZMASH_TRUNCATED;
		if (header >> 1 == 3)
			return ZMASH_BAD_DATA;
		if (header >> 1) {
			if (header >> 1 == 1)
				static_codes(&litlen, &offset);
			else
				status = read_codes(r, &litlen, &offset);
			if (!status)
				status = read_symbols(r, &litlen, &offset);
			if (status)
				return status;
		} else {
			const size_t at = (r->pos + 7) / 8, left = r->end / 8 - at;
			const byte *p = r->in + at;
			if (left < 4)
				return ZMASH_TRUNCATED;
			size_t len = p[0] | (size_t)p[1] << 8;
			if ((p[0] ^ p[2]) != 255 || (p[1] ^ p[3]) != 255)
				return ZMASH_BAD_DATA;
			/* What is there counts, as much of it as there is room for. */
			if (left - 4 < len) {
				status = ZMASH_TRUNCATED;
				len = left - 4;
			}
			if (r->room - r->n < len) {
				status = ZMASH_NO_SPACE;
				len = r->room - r->n;
			}
			memcpy(right + r->n, p + 4, len);
			r->n += len;
			if (status)
				return status;
			r->pos = 8 * (at + 4 + len);
		}
		if (header & 1)
			return ZMASH_OK;
	}
}

/* Returns the size of the gzip header, or 0 and sets *status. */
static size_t gzip_header(const byte *in, size_t n, zmash_status *status)
{
	size_t at = 10;
	*status = ZMASH_TRUNCATED;
	if (n < 10)
		return 0;
	if (in[0] != 0x1f || in[1] != 0x8b || in[2] != 8 || in[3] > 31) {
		*status = ZMASH_BAD_DATA;
		return 0;
	}
	if (in[3] & 4) {
		if (n - at < 2 || n - at - 2 < (size_t)(in[at] | in[at + 1] << 8))
			return 0;
		at += 2 + (size_t)(in[at] | in[at + 1] << 8);
	}
	for (int text = 8; text <= 16; text *= 2)
		if (in[3] & text) {
			do {
				if (at == n)
					return 0;
			} while (in[at++]);
		}
	if (in[3] & 2) {
		if (n - at < 2)
			return 0;
		if ((crc32(0, in, at) & 0xffff) != (uint32_t)(in[at] | in[at + 1] << 8)) {
			*status = ZMASH_BAD_DATA;
			return 0;
		}
		at += 2;
	}
	*status = ZMASH_OK;
	return at;
}

/* Leaves the output in right[], also that in front of a mistake. */
static zmash_status read_stream(zmash_format format, const byte *in, size_t n, size_t room, size_t *used, size_t *written)
{
	const size_t trailer = format == ZMASH_RAW ? 0 : format == ZMASH_ZLIB ? 4 : 8;
	zmash_status status;
	reader r = { NULL, 0, 0, 0, 0 };

	r.in = in;
	r.end = 8 * n;
	r.room = room;
	if (format == ZMASH_ZLIB) {
		if (n < 2)
			return ZMASH_TRUNCATED;
		if ((in[0] & 15) != 8 || in[0] >> 4 > 7 || in[1] & 32 || (in[0] * 256 + in[1]) % 31)
			return ZMASH_BAD_DATA;
		r.pos = 16;
	} else if (format == ZMASH_GZIP) {
		r.pos = 8 * gzip_header(in, n, &status);
		if (status)
			return status;
	}
	status = read_blocks(&r);
	*written = r.n;
	if (status)
		return status;
	const byte *t = in + (r.pos + 7) / 8;
	if ((size_t)(in + n - t) < trailer)
		return ZMASH_TRUNCATED;
	if (format != ZMASH_RAW) {
		const uint32_t sum = format == ZMASH_ZLIB ? adler32(1, right, r.n) : crc32(0, right, r.n);
		for (int i = 0; i < 4; i++)
			if (t[i] != (byte)(sum >> (format == ZMASH_ZLIB ? 24 - 8 * i : 8 * i)))
				return ZMASH_BAD_DATA;
		for (int i = 4; i < (int)trailer; i++)
			if (t[i] != (byte)((uint32_t)r.n >> 8 * (i - 4)))
				return ZMASH_BAD_DATA;
	}
	*used = (size_t)(t - in) + trailer;
	return ZMASH_OK;
}

/* The same in pieces of random sizes, with or without a copy of the output, until there is no more room */
static void check_pieces(zmash_format format, size_t n, size_t room, zmash_status status, size_t used, size_t written)
{
	/* How many calls this takes depends on the CPU. The random numbers behind it must not. */
	const uint32_t before = random_state;
	const uint32_t most_in = (uint32_t)n / 300 + 1 + skewed((uint32_t)n + 1);
	const uint32_t most_out = (uint32_t)room / 300 + 1 + skewed((uint32_t)room + 1);
	const uint32_t copy = rnd(2);
	size_t in_at = 0, out_at = 0, got;
	zmash_status now;

	memset(out, 0xa5, room + GUARD);
	zmash_stream_decompressor_reset(stream_decompressor, format, NULL, 0);
	do {
		size_t in_size = rnd(most_in + 1), out_size = rnd(most_out + 1), read = 0;
		got = 0;
		if (in_size > n - in_at)
			in_size = n - in_at;
		if (out_size > room - out_at)
			out_size = room - out_at;
		if (copy) {
			now = zmash_stream_decompress(stream_decompressor, packed + in_at, in_size, out + out_at, out_size, &read, &got);
			CHECK(read <= in_size && got <= out_size);
		} else {
			const void *in = packed + in_at, *chunk = NULL;
			size_t left = in_size;
			now = zmash_stream_decompress_chunk(stream_decompressor, &in, &left, &chunk, &got);
			CHECK(left <= in_size && (const byte *)in == packed + in_at + (in_size - left));
			read = in_size - left;
			if (now != ZMASH_NEEDS_OUTPUT)
				got = 0;
			if (got > room - out_at) {
				memcpy(out + out_at, chunk, room - out_at);
				out_at = room;
				break;
			}
			if (got)
				memcpy(out + out_at, chunk, got);
		}
		CHECK(now != ZMASH_NEEDS_INPUT || read == in_size);
		in_at += read;
		out_at += got;
		/* A mistake behind the last output is only reported by the call after that. */
	} while ((now == ZMASH_NEEDS_INPUT && in_at < n) || (now == ZMASH_NEEDS_OUTPUT && (out_at < room || got)));
	random_state = before;
	/* If there isn't enough room, there can also be another mistake behind that. */
	CHECK(now == status || (status == ZMASH_NO_SPACE && now != ZMASH_DONE));
	if (now == status && status != ZMASH_NO_SPACE)
		CHECK(out_at == written);
	if (!now && !status)
		CHECK(in_at == used);
	CHECK(!memcmp(out, right, out_at < written ? out_at : written));
	for (int i = 0; i < GUARD; i++)
		CHECK(out[room + (size_t)i] == 0xa5);
}

/* Whether the library and the simple decoder agree about these n bytes of packed[] */
static zmash_status check_stream(zmash_format format, size_t n, size_t room)
{
	size_t used = 0, written = 0, lib_used = 1, lib_written = 1;
	const zmash_status status = read_stream(format, packed, n, room, &used, &written);
	zmash_status lib;

	memset(out, 0xa5, room + GUARD);
	lib = zmash_decompress(decompressor, format, packed, n, out, room, &lib_used, &lib_written);
	/* If there isn't enough room, there can be another mistake in the input that is found first. */
	CHECK(lib == status || (status == ZMASH_NO_SPACE && lib != ZMASH_OK));
	if (!status && !lib) {
		CHECK(lib_used == used);
		CHECK(lib_written == written);
		CHECK(!memcmp(out, right, written));
	}
	for (int i = 0; i < GUARD; i++)
		CHECK(out[room + (size_t)i] == 0xa5);
	if (!rnd(4))
		check_pieces(format, n, room, status, used, written);
	return status;
}

/* Writes random streams into packed[]. */

typedef struct {
	size_t bits, out;	/* the size of the stream in bits, and of what it stands for */
} writer;

static void put(writer *w, uint32_t v, int n)
{
	for (; n; n--, v >>= 1, w->bits++) {
		if (!(w->bits % 8))
			packed[w->bits / 8] = 0;
		packed[w->bits / 8] |= (byte)((v & 1) << w->bits % 8);
	}
}
static void put_symbol(writer *w, const code *c, int s) { put(w, c->bits[s], c->len[s]); }

/* A random complete code for `want` of the `num` symbols, `needed` (if it isn't negative) being one of them */
static void random_code(code *c, int num, int want, int needed, int max_len)
{
	static byte leaf[288];
	const uint32_t shape = rnd(3);
	int n = 1;

	leaf[0] = 0;
	/* Splitting one makes it longer, and adds another one. */
	while (n < want || n < 2) {
		int i = (int)(shape == 0 ? rnd((uint32_t)n) : shape == 1 ? skewed((uint32_t)n) : (uint32_t)n - 1 - rnd(n < 4 ? (uint32_t)n : 4));
		for (int tries = 0; leaf[i] == max_len && tries < n; tries++)
			i = (i + 1) % n;
		if (leaf[i] == max_len)
			break;
		leaf[n++] = ++leaf[i];
	}
	c->num = num;
	memset(c->len, 0, sizeof(c->len));
	for (int i = (int)rnd((uint32_t)n); n; i = (int)rnd((uint32_t)n)) {
		int s = needed >= 0 ? needed : (int)rnd((uint32_t)num);
		while (c->len[s])
			s = (s + 1) % num;
		needed = -1;
		c->len[s] = leaf[i];
		leaf[i] = leaf[--n];
	}
	make_code(c);
}

static void put_codes(writer *w, const code *litlen, const code *offset)
{
	static byte lens[288 + 32], symbol[288 + 32], extra[288 + 32];
	static code pre;
	int num_litlen = 286, num_offset = 30, n = 0, num_pre = 19, used = 0;

	while (num_litlen > 257 && !litlen->len[num_litlen - 1])
		num_litlen--;
	while (num_offset > 1 && !offset->len[num_offset - 1])
		num_offset--;
	memcpy(lens, litlen->len, (size_t)num_litlen);
	memcpy(lens + num_litlen, offset->len, (size_t)num_offset);
	for (int i = 0, run; i < num_litlen + num_offset; i += run, n++) {
		const int zero = !lens[i], repeats = i && lens[i] == lens[i - 1];
		for (run = 1; i + run < num_litlen + num_offset && lens[i + run] == lens[i];)
			run++;
		symbol[n] = lens[i];
		extra[n] = 0;
		if (run < 3 || !(zero || repeats) || !rnd(10)) {
			run = 1;
		} else if (zero && run > 10) {
			run = run > 138 ? 138 : run;
			symbol[n] = 18;
			extra[n] = (byte)(run - 11);
		} else {
			const int most = zero ? 10 : 6;
			run = run > most ? most : run;
			symbol[n] = zero ? 17 : 16;
			extra[n] = (byte)(run - 3);
		}
	}
	/* The code for the lengths needs a code for each symbol that is used, and may have more. */
	do {
		random_code(&pre, 19, 2 + (int)rnd(18), -1, 7);
		used = 0;
		for (int i = 0; i < n; i++)
			used += pre.len[symbol[i]] != 0;
	} while (used < n && rnd(50));
	if (used < n)
		random_code(&pre, 19, 19, -1, 7);
	while (num_pre > 4 && !pre.len[precode_order[num_pre - 1]])
		num_pre--;
	put(w, (uint32_t)(num_litlen - 257), 5);
	put(w, (uint32_t)(num_offset - 1), 5);
	put(w, (uint32_t)(num_pre - 4), 4);
	for (int i = 0; i < num_pre; i++)
		put(w, pre.len[precode_order[i]], 3);
	for (int i = 0; i < n; i++) {
		put_symbol(w, &pre, symbol[i]);
		put(w, extra[i], symbol[i] < 16 ? 0 : symbol[i] == 16 ? 2 : symbol[i] == 17 ? 3 : 7);
	}
}

/* The symbol of a random position in the code: short codes are picked more often. */
static int pick(const code *c)
{
	const uint32_t bits = rnd(1u << 15);
	for (int s = 0; s < c->num; s++)
		if (c->len[s] && !((bits ^ c->bits[s]) & ((1u << c->len[s]) - 1)))
			return s;
	return -1;
}

static void put_symbols(writer *w, const code *litlen, const code *offset, size_t size, size_t limit)
{
	int nothing = 0;
	while (w->out < size && w->bits < limit && nothing < 100) {
		int s = rnd(4) ? pick(litlen) : (int)rnd((uint32_t)litlen->num), o;
		if (s < 0 || s == 256 || s > 285 || !litlen->len[s]) {
			nothing++;
			continue;
		}
		if (s < 256) {
			put_symbol(w, litlen, s);
			w->out++;
			nothing = 0;
			continue;
		}
		o = rnd(2) ? pick(offset) : (int)rnd((uint32_t)offset->num);
		const uint32_t len_more = rnd(1u << len_extra[s - 257]);
		if (o < 0 || o > 29 || !offset->len[o] || offset_base[o] > w->out || w->out + len_base[s - 257] + len_more > size) {
			nothing++;
			continue;
		}
		uint32_t more = rnd(1u << offset_extra[o]);
		if (offset_base[o] + more > w->out)
			more = (uint32_t)w->out - offset_base[o];
		put_symbol(w, litlen, s);
		put(w, len_more, len_extra[s - 257]);
		put_symbol(w, offset, o);
		put(w, more, offset_extra[o]);
		w->out += len_base[s - 257] + len_more;
		nothing = 0;
	}
	put_symbol(w, litlen, 256);
}

/* Returns the size of a random stream of blocks for up to `size` bytes, which *out_size gets set to. */
static size_t random_blocks(size_t start, size_t size, size_t *out_size)
{
	static code litlen, offset;
	writer w = { 0, 0 };
	uint32_t blocks = 1 + skewed(8);

	w.bits = 8 * start;
	for (; blocks; blocks--) {
		const uint32_t type = rnd(8);
		const size_t goal = blocks == 1 ? size : w.out + rnd((uint32_t)(size - w.out) + 1);
		put(&w, blocks == 1, 1);
		if (!type) {
			size_t n = goal - w.out < 65535 ? goal - w.out : 65535;
			put(&w, 0, 2);
			while (w.bits % 8)
				put(&w, rnd(2), 1);
			if (w.bits / 8 + n > MAX_SIZE)
				n = 0;
			put(&w, (uint32_t)n, 16);
			put(&w, ~(uint32_t)n, 16);
			for (w.out += n; n; n--)
				put(&w, rnd(256), 8);
			continue;
		}
		put(&w, type == 1 ? 1 : 2, 2);
		if (type == 1) {
			static_codes(&litlen, &offset);
		} else {
			random_code(&litlen, 286, 2 + (int)(rnd(2) ? rnd(285) : skewed(40)), 256, 15);
			random_code(&offset, 30, 1 + (int)rnd(30), -1, 15);
			if (!rnd(8)) {
				/* a single offset of one bit, or none */
				const uint32_t s = rnd(30);
				memset(offset.len, 0, sizeof(offset.len));
				offset.len[s] = (byte)rnd(2);
				make_code(&offset);
			}
			put_codes(&w, &litlen, &offset);
		}
		put_symbols(&w, &litlen, &offset, goal, 8 * (size_t)MAX_SIZE);
	}
	*out_size = w.out;
	return (w.bits + 7) / 8;
}

/* Data of many kinds */
static void random_data(byte *p, size_t n)
{
	static byte words[64][12];
	const uint32_t kind = rnd(8), period = 1 + skewed(rnd(2) ? 40000 : 40), letters = 1 + skewed(256);
	size_t i = 0;

	if (kind == 4)
		for (int w = 0; w < 64; w++)
			for (int j = 0; j < 12; j++)
				words[w][j] = (byte)('a' + skewed(26));
	while (i < n)
		switch (kind) {
		case 0:
			p[i++] = (byte)period;
			break;
		case 1:
			p[i++] = (byte)rnd(256);
			break;
		case 2:
			p[i++] = (byte)rnd(letters);
			break;
		case 3:
			p[i] = (byte)(i >= period && rnd(1000) ? p[i - period] : rnd(256));
			i++;
			break;
		case 4: {
			const byte *w = words[skewed(64)];
			for (uint32_t len = 1 + (w[0] + w[1]) % 11u; len && i < n; len--)
				p[i++] = *w++;
			if (i < n)
				p[i++] = ' ';
			break;
		}
		case 5: {
			/* copies from anywhere, with a few new bytes between them */
			uint32_t len = 3 + skewed(300);
			const size_t from = i ? i - 1 - rnd(i < 40000 ? (uint32_t)i : 40000) : 0;
			for (uint32_t j = rnd(4); j && i < n; j--)
				p[i++] = (byte)rnd(letters);
			for (size_t j = from; len && i < n && j < i; len--)
				p[i++] = p[j++];
			break;
		}
		case 6:
			/* numbers that count up */
			p[i] = (byte)(((uint32_t)(i / 4) * period) >> 8 * (i % 4));
			i++;
			break;
		default:
			p[i] = (byte)(rnd(50) ? 0 : rnd(256));
			i++;
		}
	if (n > 100 && !rnd(4)) {
		/* a part of something else in it */
		const size_t at = rnd((uint32_t)n / 2), size = rnd((uint32_t)(n - at));
		for (size_t j = 0; j < size; j++)
			p[at + j] = (byte)(period + rnd(letters));
	}
}

static size_t random_size(size_t most)
{
	const uint32_t n = rnd(10) < 6 ? rnd(300) : rnd(4) ? rnd(5000) : rnd((uint32_t)most + 1);
	return n < most ? n : most;
}

static void test_checksums(void)
{
	const size_t at = rnd(65), n = random_size(MAX_SIZE - 65), part = rnd((uint32_t)n + 1);
	const uint32_t crc = rnd(2) ? rnd(0xffffffff) : 0, adler = rnd(2) ? rnd(65521) << 16 | rnd(65521) : 1;
	const byte *p = data + at;

	if (rnd(8))
		random_data(data, at + n);
	else
		memset(data, 0xff, at + n);	/* so that sums get as large as possible */
	CHECK(zmash_crc32(crc, p, n) == crc32(crc, p, n));
	CHECK(zmash_adler32(adler, p, n) == adler32(adler, p, n));
	CHECK(zmash_crc32(zmash_crc32(crc, p, part), p + part, n - part) == crc32(crc, p, n));
	CHECK(zmash_adler32(zmash_adler32(adler, p, part), p + part, n - part) == adler32(adler, p, n));
}

/* Whole streams, then the same ones cut off, damaged, or with too little room */
static void test_decompress(void)
{
	const zmash_format format = (zmash_format)rnd(3);
	size_t size = random_size(MAX_SIZE), head = 0, n, i;

	if (format == ZMASH_ZLIB) {
		packed[0] = (byte)(rnd(8) << 4 | 8);
		packed[1] = (byte)(rnd(4) << 6);
		packed[1] = (byte)(packed[1] + (31 - (packed[0] * 256 + packed[1]) % 31) % 31);
		head = 2;
	} else if (format == ZMASH_GZIP) {
		const byte flags = (byte)(rnd(2) ? rnd(32) : 0);
		for (i = 0; i < 10; i++)
			packed[i] = (byte)rnd(256);
		packed[0] = 0x1f;
		packed[1] = 0x8b;
		packed[2] = 8;
		packed[3] = flags;
		head = 10;
		if (flags & 4) {
			const uint32_t extra = skewed(700);
			packed[head++] = (byte)extra;
			packed[head++] = (byte)(extra >> 8);
			for (i = 0; i < extra; i++)
				packed[head++] = (byte)rnd(256);
		}
		for (int text = 8; text <= 16; text *= 2)
			if (flags & text) {
				for (i = skewed(300); i; i--)
					packed[head++] = (byte)(1 + rnd(255));
				packed[head++] = 0;
			}
		if (flags & 2) {
			const uint32_t crc = crc32(0, packed, head);
			packed[head++] = (byte)crc;
			packed[head++] = (byte)(crc >> 8);
		}
	}
	n = random_blocks(head, size, &size);
	if (format != ZMASH_RAW) {
		/* The simple decoder says what the checksums have to be. */
		size_t used = 0, written = 0;
		CHECK(read_stream(ZMASH_RAW, packed + head, n - head, size, &used, &written) == ZMASH_OK);
		CHECK(used == n - head && written == size);
		const uint32_t sum = format == ZMASH_ZLIB ? adler32(1, right, size) : crc32(0, right, size);
		for (i = 0; i < 4; i++)
			packed[n++] = (byte)(sum >> (format == ZMASH_ZLIB ? 24 - 8 * i : 8 * i));
		for (i = 0; i < 4 && format == ZMASH_GZIP; i++)
			packed[n++] = (byte)((uint32_t)size >> 8 * i);
	}
	CHECK(check_stream(format, n, size) == ZMASH_OK);
	/* more input and more room than needed */
	for (i = 0; i < 40; i++)
		packed[n + i] = (byte)rnd(256);
	CHECK(check_stream(format, n + rnd(41), size + rnd((uint32_t)(MAX_SIZE - size) + 1)) == ZMASH_OK);
	if (size)
		check_stream(format, n, size - 1 - skewed((uint32_t)size));
	check_stream(format, n - 1 - skewed((uint32_t)n), size);
	for (i = 0; i < n && i < 40; i++)
		CHECK(check_stream(format, i, size) == ZMASH_TRUNCATED);
	for (int damages = 0; damages < 4; damages++) {
		const size_t bit = rnd(2) ? rnd((uint32_t)(8 * n)) : skewed((uint32_t)(8 * n));
		packed[bit / 8] ^= (byte)(1 << bit % 8);
		check_stream(format, n, rnd(2) ? size : size + rnd((uint32_t)(MAX_SIZE - size) + 1));
	}
}

static void test_compress(int level)
{
	const zmash_format format = (zmash_format)rnd(3);
	const size_t size = random_size(MAX_SIZE), bound = zmash_compress_bound(format, size);
	size_t n, used = 0, written = 0;
	zmash_compressor *c = zmash_compressor_new(level);

	CHECK(c);
	CHECK(bound > size && bound <= 2 * MAX_SIZE);
	if (!c || bound > 2 * MAX_SIZE)
		return;
	random_data(data, size);
	memset(packed + bound, 0xa5, GUARD);
	n = zmash_compress(c, format, data, size, packed, bound);
	CHECK(n > 0 && n <= bound);
	for (int i = 0; i < GUARD; i++)
		CHECK(packed[bound + (size_t)i] == 0xa5);
	made += (uint32_t)n;
	made_sum = crc32(made_sum, packed, n);
	CHECK(read_stream(format, packed, n, size, &used, &written) == ZMASH_OK);
	CHECK(used == n && written == size && !memcmp(right, data, size));
	CHECK(check_stream(format, n, size) == ZMASH_OK);
	/* the same again, with just enough room, and with too little */
	if (n <= MAX_SIZE) {
		memset(out, 0xa5, n + GUARD);
		CHECK(zmash_compress(c, format, data, size, out, n) == n && !memcmp(out, packed, n));
		CHECK(!zmash_compress(c, format, data, size, out, n - 1 - skewed((uint32_t)n)));
		for (int i = 0; i < GUARD; i++)
			CHECK(out[n + (size_t)i] == 0xa5);
	}
	zmash_compressor_free(c);
}

/* In random data that repeats, all matches have the same distance. 32768 is the largest that they may have. */
static void test_window(int level)
{
	zmash_compressor *c = zmash_compressor_new(level);

	CHECK(c);
	for (uint32_t distance = 32767; c && distance <= 32769 && distance < MAX_SIZE; distance++) {
		size_t n, used = 0, written = 0;
		for (size_t i = 0; i < MAX_SIZE; i++)
			data[i] = i < distance ? (byte)rnd(256) : data[i - distance];
		n = zmash_compress(c, ZMASH_RAW, data, MAX_SIZE, packed, sizeof(packed));
		CHECK(read_stream(ZMASH_RAW, packed, n, MAX_SIZE, &used, &written) == ZMASH_OK);
		CHECK(used == n && written == MAX_SIZE && !memcmp(right, data, MAX_SIZE));
	}
	zmash_compressor_free(c);
}

/* Whether this CPU and its system have what the library needs for its match finders with AVX2. They make another output. */
#if defined(FREESTANDING) || defined(WITHOUT_AVX2) || !(defined(__x86_64__) || defined(_M_X64)) || defined(__arm64ec__) || \
	defined(_M_ARM64EC) || defined(__TINYC__) || defined(__PCC__)
#  define has_avx2() 0
#else
#  if defined(_MSC_VER) && !defined(__clang__)
#    include <intrin.h>
#    define CPUID(leaf, r) __cpuidex((int *)(r), (int)(leaf), 0)
#    define XCR0() ((uint32_t)_xgetbv(0))
#  else
#    include <cpuid.h>
#    define CPUID(leaf, r) __cpuid_count(leaf, 0, (r)[0], (r)[1], (r)[2], (r)[3])
static uint32_t XCR0(void)
{
	uint32_t low, high;
	__asm__ __volatile__(".byte 0x0f, 0x01, 0xd0" /* XGETBV, which old assemblers don't know */ : "=a"(low), "=d"(high) : "c"(0));
	return (void)high, low;
}
#  endif
static int has_avx2(void)
{
	enum { EAX, EBX, ECX, REGISTERS = 4 };
	uint32_t basic[REGISTERS], more[REGISTERS];
	CPUID(0u, basic);
	if (basic[EAX] < 7)
		return 0;
	CPUID(1u, basic);
	if (~basic[ECX] & (1u << 23 | 1u << 27 | 1u << 28))	/* POPCNT, XGETBV, AVX */
		return 0;
	CPUID(7u, basic);
	CPUID(0x80000001u, more);
	/* BMI1, AVX2, BMI2; LZCNT; and the system saves the registers. */
	return !(~basic[EBX] & (1u << 3 | 1u << 5 | 1u << 8)) && (more[ECX] >> 5 & 1) && (XCR0() & 6) == 6;
}
#endif

/* The highest level that there is enough memory for. Only the smallest computers don't have enough for all. */
static int highest_level(void)
{
	int level = ZMASH_MAX_LEVEL;
#ifdef FREESTANDING
	for (; level > ZMASH_MIN_LEVEL; level--) {
		zmash_compressor *c = zmash_compressor_new(level);
		const size_t n = c ? zmash_compress(c, ZMASH_RAW, data, MAX_SIZE, packed, sizeof(packed)) : 0;
		zmash_compressor_free(c);
		if (n)
			break;
		print_number("There isn't enough memory for level ", (uint32_t)level);
		test_print("\n");
	}
#endif
	return level;
}

int test_main(uint32_t rounds, uint32_t seed)
{
	const int highest = highest_level();
	uint32_t next = 10;

	print_number("zmash " ZMASH_VERSION ", ", 8 * (uint32_t)sizeof(void *));
	print_number(" bits: ", rounds);
	print_number(" rounds, seed ", seed);
	test_print("\n");
	random_state = seed * 0x9e3779b9 | 1;
	decompressor = zmash_decompressor_new();
	stream_decompressor = zmash_stream_decompressor_new(ZMASH_GZIP);
	CHECK(decompressor && stream_decompressor);
	if (!decompressor || !stream_decompressor)
		return 1;
	for (int level = ZMASH_MIN_LEVEL; level <= highest; level++)
		test_window(level);
	for (round_number = 0; round_number < rounds && failures < 20; round_number++) {
		test_checksums();
		test_decompress();
		test_compress(ZMASH_MIN_LEVEL + (int)(round_number % (uint32_t)(highest - ZMASH_MIN_LEVEL + 1)));
		if (round_number + 1 == next || round_number + 1 == rounds) {
			/* These lines are the same for the same kind of CPU. ci/exhaustive/same.py compares them. */
			print_number("Output of ", round_number + 1);
			print_number(" rounds, seed ", seed);
			print_number(", up to ", MAX_SIZE);
			test_print(" bytes");
			if (highest < ZMASH_MAX_LEVEL)
				print_number(", levels up to ", (uint32_t)highest);
			if (has_avx2())
				test_print(", with AVX2");
			print_number(": ", made);
			print_number(" bytes, checksum ", made_sum);
			test_print("\n");
			next *= 2;
		}
	}
	zmash_decompressor_free(decompressor);
	zmash_stream_decompressor_free(stream_decompressor);
	if (failures) {
		print_number("", failures);
		test_print(" checks failed.\n");
		return 1;
	}
	test_print("All fine.\n");
	return 0;
}

#ifndef FREESTANDING
int main(int argc, char **argv)
{
	return test_main(argc > 1 ? (uint32_t)strtoul(argv[1], NULL, 10) : 500, argc > 2 ? (uint32_t)strtoul(argv[2], NULL, 10) : 1);
}
#endif
