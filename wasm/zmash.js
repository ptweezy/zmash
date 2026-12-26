// DEFLATE, zlib and gzip for browsers, Node.js, Deno and Bun. zmash.d.ts describes the functions.
// @ts-self-types="./zmash.d.ts"

const FORMATS = { raw: 0, zlib: 1, gzip: 2 };
// The module's decompress() returns -1 for the first one, and so on.
const ERRORS = {
	BAD_DATA: 'the compressed data is invalid',
	TRUNCATED: 'the compressed data ends too early',
	TOO_LARGE: 'the output is larger than maxSize',
	NO_MEMORY: 'there is not enough memory',
};
// The memory of a WebAssembly module can't shrink. If it is larger than this, it isn't used again. With data of 300 KB, the
// compressors of all levels and the decompressor need 84 MB together, and most of that is for levels 9 and 10.
const KEEP = 100 << 20;
const PIECE = 1 << 16; // Checksums are computed piece by piece, so that they need little memory.
const NO_LEVEL = -1; // for everything that isn't compression

// Returns the number of the format.
function check(data, format = 'raw') {
	// Not "instanceof Uint8Array", because a frame has a class of its own with this name.
	if (Object.prototype.toString.call(data) !== '[object Uint8Array]') throw new TypeError('zmash: the data has to be a Uint8Array');
	if (!Object.hasOwn(FORMATS, format)) throw new TypeError(`zmash: the format has to be raw, zlib or gzip, not ${format}`);
	return FORMATS[format];
}

async function compile(source) {
	source = await source;
	if (typeof source === 'string' || source instanceof URL) {
		const url = new URL(source, import.meta.url);
		// Node.js can't fetch() files.
		const fs = url.protocol === 'file:' && globalThis.process?.getBuiltinModule?.('node:fs');
		source = fs ? await fs.promises.readFile(url) : await fetch(url);
	}
	if (typeof source.arrayBuffer === 'function') {
		if (source.ok === false) throw new Error(`zmash: ${source.url} can't be loaded (${source.status})`);
		source = await source.arrayBuffer();
	}
	return source instanceof WebAssembly.Module ? source : WebAssembly.compile(source);
}

export async function load(source = new URL('zmash.wasm', import.meta.url)) {
	const module = await compile(source);
	let ready = (await WebAssembly.instantiate(module)).exports;
	const minLevel = ready.min_level(), maxLevel = ready.max_level();

	// Copies the data into the module's memory and calls work with the module's functions. That returns the result, or the code
	// of an error.
	function run(level, data, work) {
		const wasm = ready ?? new WebAssembly.Instance(module).exports;
		ready = undefined; // It only comes back if nothing unexpected happens.
		let result = 'NO_MEMORY';
		const at = data.length < 2 ** 32 && wasm.room(level, data.length) >>> 0;
		if (at) {
			new Uint8Array(wasm.memory.buffer, at, data.length).set(data);
			result = work(wasm);
		}
		if (wasm.memory.buffer.byteLength <= KEEP) ready = wasm;
		if (typeof result === 'string') throw Object.assign(new Error(`zmash: ${ERRORS[result]}`), { code: result });
		return result;
	}
	const output = (wasm, size) => new Uint8Array(wasm.memory.buffer, wasm.output() >>> 0, size).slice();

	function checksum(name, data, value) {
		check(data);
		for (let i = 0; i < data.length; i += PIECE) {
			const piece = data.subarray(i, i + PIECE);
			value = run(NO_LEVEL, piece, (wasm) => wasm[name](value, piece.length));
		}
		return value >>> 0;
	}

	return {
		minLevel,
		maxLevel,
		compress(data, { level = Math.min(6, maxLevel), format = 'gzip' } = {}) {
			const f = check(data, format);
			if (!Number.isInteger(level) || level < minLevel || level > maxLevel)
				throw new RangeError(`zmash: the level has to be from ${minLevel} to ${maxLevel}, not ${level}`);
			return run(level, data, (wasm) => {
				const size = wasm.compress(level, f, data.length) >>> 0;
				return size ? output(wasm, size) : 'NO_MEMORY';
			});
		},
		decompress(data, { format = 'gzip', maxSize = 2 ** 32 - 1 } = {}) {
			const f = check(data, format), n = data.length;
			if (!(maxSize >= 0)) throw new RangeError(`zmash: maxSize has to be a number of bytes, not ${maxSize}`);
			const max = Math.min(maxSize, 2 ** 32 - 1);
			// The end of a gzip stream says how large the data is. For the others, this has to be a guess.
			const said = f === FORMATS.gzip && n > 18 ? new DataView(data.buffer, data.byteOffset + n - 4, 4).getUint32(0, true) : 0;
			const guess = said && said <= 1032 * n ? said : Math.max(4 * n, Math.min(32 * n, 1 << 24)) + 1000;
			return run(NO_LEVEL, data, (wasm) => {
				const size = wasm.decompress(f, n, Math.min(guess, max), max);
				return Object.keys(ERRORS)[-1 - size] ?? output(wasm, size >>> 0);
			});
		},
		crc32: (data, value = 0) => checksum('crc32', data, value),
		adler32: (data, value = 1) => checksum('adler32', data, value),
	};
}
