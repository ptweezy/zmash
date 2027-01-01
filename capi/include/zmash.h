/*
 * zmash - DEFLATE (RFC 1951), zlib (RFC 1950) and gzip (RFC 1952)
 */
#ifndef ZMASH_H
#define ZMASH_H

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

#define ZMASH_VERSION "0.0.3"

#ifndef ZMASH_API
#  if defined(__GNUC__)
#    define ZMASH_API __attribute__((visibility("default")))
#  else
#    define ZMASH_API
#  endif
#endif

typedef enum {
	ZMASH_RAW = 0,	/* bare DEFLATE data */
	ZMASH_ZLIB = 1,
	ZMASH_GZIP = 2
} zmash_format;

typedef enum {
	ZMASH_OK = 0,
	ZMASH_BAD_DATA = 1,	/* the input is invalid, its checksum is wrong, or it
				   needs a preset dictionary that it didn't get */
	ZMASH_TRUNCATED = 2,	/* the input ends before the stream does */
	ZMASH_NO_SPACE = 3,	/* the output buffer is too small */
	ZMASH_NO_MEMORY = 4,	/* everything gets its memory when it first needs it */

	/* The same with a stream in pieces */
	ZMASH_DONE = ZMASH_OK,
	ZMASH_NEEDS_INPUT = ZMASH_TRUNCATED,
	ZMASH_NEEDS_OUTPUT = ZMASH_NO_SPACE
} zmash_status;

/*
 * No buffer has more than PTRDIFF_MAX bytes. All of the room for output has to
 * be there: for speed, more of it may be written to than the output needs.
 */

/*
 * Compression. A compressor can be used for any number of buffers, by one
 * thread at a time.
 */
typedef struct zmash_compressor zmash_compressor;

#define ZMASH_MIN_LEVEL 0
#define ZMASH_MAX_LEVEL 10

/* Returns NULL if the level doesn't exist or memory runs out. A new one is
 * small and costs next to nothing. It gets its memory when it first needs it,
 * and keeps it for the next buffers: up to 0.8 MB at levels 1 to 3, and 1.2 MB
 * at levels 4 to 8. Level 9 asks for 5.3 MB at once, but only uses 0.1 MB of them
 * and 20 to 80 bytes for each one of the input, up to 4.4 MB. Level 10 asks for
 * 12 MB, or for 35 MB with glibc, and uses 0.3 MB and about 65 bytes for each one
 * of the input, up to 11.8 MB. After zmash_compressor_free(), all but what levels
 * 9 and 10 have asked for at once waits for the next one.
 *
 * Level 0 stores the data. Levels 1 to 3 are the fastest ones. Up to 4 KB at
 * once, or between two flushes of a stream, level 1 is for speed alone, and
 * mostly uses the codes that the format has for all data: with 1 KB, it takes
 * less than half as long as level 2, and its output is about 20% larger. Levels
 * 4 to 9 make smaller output, which is the same in every 64-bit program on a CPU
 * with AVX2 or NEON. That of level 9 is about 1.5% smaller than that of level 8,
 * and takes 2.5 to 3.6 times as long for large inputs. The output of level 10 is
 * nearly always the smallest of all levels, and the same on every CPU. It takes
 * 8 to 14 times as long as level 8 for large inputs, depending on the CPU, and
 * for small ones, from about 0.04 milliseconds with 64 bytes to about 0.4 with 4
 * KB on a fast CPU. Without AVX2 or NEON, level 9 works like level 10, but only
 * takes half as long. */
ZMASH_API zmash_compressor *zmash_compressor_new(int level);
ZMASH_API void zmash_compressor_free(zmash_compressor *c);

/* Gives back the memory that waits for the next compressor or decompressor. It is
 * never more than a single one needs: at most 0.8 MB after levels 1 to 3, 1.2 MB
 * after levels 4 to 8, and 0.5 MB after levels 9 and 10. If a program uses all
 * levels, it's 1.5 MB, as they share some of it. Streams have 0.25 MB more.
 * Decompressors leave up to 0.4 MB, or 0.5 MB on Apple's systems. The next ones
 * have to get new memory after this. It is for programs that need none of them any
 * more or have little memory, and for those that are about to unload the library.
 * Any thread can call it at any time.
 *
 * Two tables with 40 KB in all, which everything here shares, stay until the program
 * ends, even if the library is unloaded, and if it is loaded again, it makes new ones.
 * Memory checkers may call them and the memory that waits "possibly lost", because the
 * library has pointers into these blocks, not to where they begin. */
ZMASH_API void zmash_free_unused_memory(void);

/* Returns the compressed size, or 0 if it would be more than out_size. That
 * can't happen if out_size is at least zmash_compress_bound(format, in_size).
 * Then, 0 means that memory has run out. 'in' and 'out' must not overlap. What
 * is behind the stream in 'out' can change, too. */
ZMASH_API size_t zmash_compress(zmash_compressor *c, zmash_format format,
				const void *in, size_t in_size, void *out, size_t out_size);
ZMASH_API size_t zmash_compress_bound(zmash_format format, size_t in_size);

/*
 * Compression in pieces of any size: for data that arrives bit by bit, that
 * doesn't fit into memory, or that has to be on its way before the rest of it
 * is there. A stream compressor can be used for any number of streams, by one
 * thread at a time.
 */
typedef struct zmash_stream_compressor zmash_stream_compressor;

/* What happens to the end of the input. The numbers are the same as zlib's. */
typedef enum {
	ZMASH_NO_FLUSH = 0,	/* it can wait for more input: this compresses best */
	ZMASH_SYNC_FLUSH = 2,	/* all of it comes out, so that whoever decompresses the
				   output gets everything so far; it ends with 00 00 FF FF */
	ZMASH_FULL_FLUSH = 3,	/* the same, and nothing behind it refers to anything in
				   front of it, so decompression can also start there */
	ZMASH_FINISH = 4	/* the stream ends there */
} zmash_flush;

/* Returns NULL if the level doesn't exist or memory runs out. A new one is
 * small, like a new zmash_compressor. It gets as much memory as that one, and up
 * to 0.25 MB more for input that waits and for output that there may be no room for.
 * If there always is as much room as zmash_stream_compress_bound() says, a stream
 * that comes in a single call doesn't need that from level 1 on if it has up to
 * 8,000 bytes, and from level 4 on, up to 96 KB. 14 KB are enough for a stream of up
 * to 12,000 bytes from level 4 on, and for any at level 0 if each call has a flush.
 * From level 1 on, the last 32 KB of a preset dictionary wait there like input.
 * After zmash_stream_compressor_free(), the same waits for the next one as with that
 * one, and what it had of these 0.25 MB. */
ZMASH_API zmash_stream_compressor *zmash_stream_compressor_new(int level, zmash_format format);
ZMASH_API void zmash_stream_compressor_free(zmash_stream_compressor *c);

/*
 * Forgets the current stream, and gets ready for the start of the next one.
 *
 * 'dictionary' is NULL with a size of 0, or a preset dictionary: data that the
 * stream refers to as if it came before its start. Whoever decompresses it needs
 * the same one.
 * Only its last 32 KB count, and what is needed most should be at the end. For
 * messages of up to 256 bytes, levels 2 and 3 only know the last 16 KB, and farther
 * away than 8 KB, they mostly find long strings. The other levels know all 32 KB,
 * but at levels 4 to 8, a dictionary of more than 8 KB makes these messages take 3
 * to 30 times as long: the larger it is, the longer. Gzip streams can't have a
 * dictionary, so there, it isn't used.
 */
ZMASH_API void zmash_stream_compressor_reset(zmash_stream_compressor *c, zmash_format format,
					     const void *dictionary, size_t dictionary_size);

/*
 * Reads as much of 'in' and writes as much to 'out' as possible. They must not
 * overlap. *in_used and *out_used are set to the number of bytes read and
 * written, and may be NULL; what is in 'out' behind those can change, too.
 * Returns
 *
 * - ZMASH_NEEDS_INPUT: all of 'in' has been read, and what 'flush' asks for has
 *   been written.
 * - ZMASH_NEEDS_OUTPUT: there is more to write. Call it again with what is left
 *   of 'in', which can be nothing, with the same 'flush', and with new room.
 * - ZMASH_DONE: this was the end of the stream.
 * - ZMASH_NO_MEMORY: the stream can't go on.
 *
 * After the last two, more calls do nothing but return the same, until
 * zmash_stream_compressor_reset().
 */
ZMASH_API zmash_status zmash_stream_compress(zmash_stream_compressor *c,
					     const void *in, size_t in_size, void *out, size_t out_size,
					     zmash_flush flush, size_t *in_used, size_t *out_used);

/*
 * The same without copying the output:
 *
 *	while ((status = zmash_stream_compress_chunk(c, &in, &in_size, flush, &out, &out_size)) == ZMASH_NEEDS_OUTPUT)
 *		fwrite(out, 1, out_size, file);
 *
 * With ZMASH_NEEDS_OUTPUT, *out is a part of the compressor's own memory with
 * *out_size bytes, which is valid until the next call. Otherwise, *out_size is 0.
 * *in and *in_size are set to what is left of the input.
 */
ZMASH_API zmash_status zmash_stream_compress_chunk(zmash_stream_compressor *c, const void **in, size_t *in_size,
						   zmash_flush flush, const void **out, size_t *out_size);

/* With this much room, a single call of zmash_stream_compress() reads in_size
 * bytes and writes everything, with any flush. */
ZMASH_API size_t zmash_stream_compress_bound(const zmash_stream_compressor *c, size_t in_size);

/*
 * Decompression. A decompressor can be used for any number of buffers, by one
 * thread at a time.
 */
typedef struct zmash_decompressor zmash_decompressor;

/* Returns NULL if memory runs out. A new one is small and costs next to nothing.
 * It gets its memory when it first needs it, and keeps it for the next buffers:
 * up to 22 KB for inputs below 1 KB, and up to 0.4 MB for others (0.5 MB on
 * Apple's systems). After zmash_decompressor_free(), that memory waits for the
 * next one. */
ZMASH_API zmash_decompressor *zmash_decompressor_new(void);
ZMASH_API void zmash_decompressor_free(zmash_decompressor *d);

/*
 * Decompresses one stream (for gzip: one member) from the start of 'in'.
 * 'in' and 'out' must not overlap.
 *
 * in_used and out_used may be NULL. On success they are set to the number of
 * bytes read, which can be less than in_size, and written. What is in 'out'
 * behind those can change, too, and after an error, all of it.
 */
ZMASH_API zmash_status zmash_decompress(zmash_decompressor *d, zmash_format format,
					const void *in, size_t in_size, void *out, size_t out_size,
					size_t *in_used, size_t *out_used);

/*
 * Decompression in pieces of any size: for streams that arrive bit by bit, that
 * don't fit into memory, or whose output has no known size. A stream
 * decompressor can be used for any number of streams, by one thread at a time.
 */
typedef struct zmash_stream_decompressor zmash_stream_decompressor;

/* Returns NULL if memory runs out. A new one is small and costs next to nothing.
 * It gets its memory when it first needs it, and keeps it for the next streams:
 * 22 KB for nearly all of up to 1 KB with up to 3 KB of output, if nothing else
 * follows in the same piece, and up to 0.4 MB for others (0.5 MB on Apple's
 * systems). After zmash_stream_decompressor_free(), that memory waits for the
 * next one. */
ZMASH_API zmash_stream_decompressor *zmash_stream_decompressor_new(zmash_format format);
ZMASH_API void zmash_stream_decompressor_free(zmash_stream_decompressor *d);

/*
 * Forgets the current stream, and gets ready for the start of the next one.
 *
 * 'dictionary' is NULL with a size of 0, or a preset dictionary: data that the
 * stream can refer to as if it came before its start. A zlib stream says in its
 * header whether it needs one, and which: if it is another one, it counts as
 * invalid. Gzip streams never use any.
 */
ZMASH_API void zmash_stream_decompressor_reset(zmash_stream_decompressor *d, zmash_format format,
					       const void *dictionary, size_t dictionary_size);

/*
 * Decompresses as much of 'in' as there is room for in 'out'. They must not
 * overlap. *in_used and *out_used are set to the number of bytes read and
 * written, and may be NULL. After an error, both are 0. What is in 'out' behind
 * those stays as it is. Returns
 *
 * - ZMASH_NEEDS_INPUT: all of 'in' has been read, and all that the input so far
 *   stands for has been written. If there is no more, the stream has been cut
 *   off.
 * - ZMASH_NEEDS_OUTPUT: there is more to write. Call it again with what is left
 *   of 'in', which can be nothing, and with new room. This also comes back, even if
 *   there is room left, when a mistake follows what has been written: the next call
 *   says so.
 * - ZMASH_DONE: the stream has ended, and its checksum is right. What is left of
 *   'in' isn't part of it. A gzip file can have several members: if there is more
 *   input, reset the decompressor, and go on with that.
 * - ZMASH_BAD_DATA: the stream is invalid. All output in front of the mistake
 *   has been written by the calls before.
 * - ZMASH_NO_MEMORY
 *
 * After the last three, more calls do nothing but return the same, until
 * zmash_stream_decompressor_reset().
 */
ZMASH_API zmash_status zmash_stream_decompress(zmash_stream_decompressor *d,
					       const void *in, size_t in_size, void *out, size_t out_size,
					       size_t *in_used, size_t *out_used);

/*
 * The same without copying the output:
 *
 *	while ((status = zmash_stream_decompress_chunk(d, &in, &in_size, &out, &out_size)) == ZMASH_NEEDS_OUTPUT)
 *		fwrite(out, 1, out_size, file);
 *
 * With ZMASH_NEEDS_OUTPUT, *out is a part of the decompressor's own memory with
 * *out_size bytes, which is valid until the next call. Otherwise, *out_size is 0.
 * *in and *in_size are set to what is left of the input, or stay as they are after
 * an error.
 */
ZMASH_API zmash_status zmash_stream_decompress_chunk(zmash_stream_decompressor *d, const void **in, size_t *in_size,
						     const void **out, size_t *out_size);

/* Checksums. Start with crc = 0 or adler = 1, and pass the result back in to continue. */
ZMASH_API uint32_t zmash_crc32(uint32_t crc, const void *buf, size_t size);
ZMASH_API uint32_t zmash_adler32(uint32_t adler, const void *buf, size_t size);

#ifdef __cplusplus
}
#endif
#endif
