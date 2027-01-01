# zmash for JavaScript

DEFLATE, zlib and gzip in WebAssembly, for browsers, Node.js, Deno and Bun: <https://github.com/ptweezy/zmash>

```js
import { load } from './zmash.js';

const { compress, decompress, crc32 } = await load(); // reads zmash.wasm, which has to be beside zmash.js

const packed = compress(new TextEncoder().encode('Hello, hello, hello!'));
const text = new TextDecoder().decode(decompress(packed));
```

Everything after `load` works at once, without promises. Data goes in and comes out as a `Uint8Array`. The options, such as
`compress(data, { level: 1, format: 'zlib' })`, are explained in `zmash.d.ts`.

- **In a web page**, put `zmash.js` and `zmash.wasm` into the same folder. No other tool is needed. The server should send
  `zmash.wasm` compressed, as it would a text file. In a worker, large data doesn't block the page.
- **With npm**, the archive that contains this file can be installed like a package from the registry:
  `npm install ./zmash-VERSION-js.tgz`, and then `import { load } from 'zmash'`.
- If `zmash.wasm` is somewhere else, pass its address, its bytes or a `WebAssembly.Module` to `load`.
- It takes up to 2 GB of data at once, if there is enough memory for the input and the output. Between two calls, it keeps up to 100 MB of memory.

It needs a browser from 2024 or newer, or Node.js 20.16. The module uses WebAssembly's SIMD instructions, with which compression is up
to twice as fast at levels 1 to 8, three to eight times as fast at level 9, and two to three times at level 10. For an engine without them,
you can build another module, which works with the same `zmash.js`:

    cargo build --release -p zmash-wasm --target wasm32-unknown-unknown

In a checkout of the library, this writes it to `target/wasm32-unknown-unknown/release/zmash_wasm.wasm`.
