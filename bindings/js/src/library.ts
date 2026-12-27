// The WebAssembly module and how to pass data to it.

/** What the functions of the C interface look like from outside. */
type Exports = Record<`cpx_${string}`, (...values: number[]) => number> & {
  memory: WebAssembly.Memory;
};

export type ErrorCode = "syntax" | "invalid" | "limit" | "internal";

/** Styles, locales or data that cannot be used. */
export class CiteprocError extends Error {
  override name = "CiteprocError";
  /**
   * `"syntax"` if the input is not well-formed, `"limit"` if it exceeds one of
   * the limits, `"invalid"` if it is wrong in another way, and `"internal"` if
   * there is a bug in this package.
   */
  readonly code: ErrorCode;
  /** The byte of the input at which the error is, if it is known. */
  readonly offset: number | undefined;

  constructor(message: string, code: ErrorCode, offset?: number) {
    super(offset === undefined ? message : `${message} (byte ${offset})`);
    this.code = code;
    this.offset = offset;
  }
}

export type Data = string | Uint8Array | ArrayBuffer;

const encoder = new TextEncoder();
const decoder = new TextDecoder("utf-8", { ignoreBOM: true });

const CODES: Record<number, ErrorCode> = { 1: "syntax", 2: "invalid", 3: "limit" };

// The first bytes of the scratch memory are places for up to four results.
const RESULT = 0;
const LENGTH = 16;
const FAILURE = 20;
const FIRST_ARGUMENT = 24;
const SCRATCH = 16 * 1024;

/**
 * An instance of the module. Its functions cannot be interrupted, so all of
 * them share one piece of scratch memory.
 */
export class Library {
  readonly #exports: Exports;
  readonly #scratch: number;
  #used = FIRST_ARGUMENT;
  /** Arguments that are too large for the scratch memory. */
  #large: [address: number, size: number][] = [];
  #view: DataView;
  #bytes: Uint8Array;
  #isBroken = false;

  constructor(module: WebAssembly.Module) {
    this.#exports = new WebAssembly.Instance(module).exports as Exports;
    if (this.#exports.cpx_abi_version!() !== 2) {
      throw new Error("the WebAssembly module does not belong to this version of citeprocx");
    }
    this.#scratch = this.#exports.cpx_memory_new!(SCRATCH);
    // This has made the memory grow.
    this.#view = new DataView(this.#exports.memory.buffer);
    this.#bytes = new Uint8Array(this.#exports.memory.buffer);
  }

  get isBroken(): boolean {
    return this.#isBroken;
  }

  /** The views become useless when the memory grows. */
  #refresh(): void {
    const { buffer } = this.#exports.memory;
    if (this.#view.buffer !== buffer) {
      this.#view = new DataView(buffer);
      this.#bytes = new Uint8Array(buffer);
    }
  }

  /** Calls a function that cannot fail. */
  call(name: `cpx_${string}`, ...values: number[]): number {
    if (this.#isBroken) {
      throw new CiteprocError("this object was made before a failure, make a new one", "internal");
    }
    try {
      // Addresses above 2 GB arrive as negative numbers.
      const result = this.#exports[name]!(...values) >>> 0;
      this.#refresh();
      return result;
    } catch (cause) {
      // Nobody knows the state of the memory now, so this instance is not used
      // any more.
      this.#isBroken = true;
      const error = new CiteprocError("citeprocx ran out of memory or has a bug", "internal");
      error.cause = cause;
      throw error;
    }
  }

  /** Frees a handle. It is already gone if the instance is broken. */
  free(name: `cpx_${string}_free`, handle: number): void {
    if (!this.#isBroken) this.call(name, handle);
  }

  /** Calls a function that takes a place for an error as its last argument. */
  run(name: `cpx_${string}`, ...values: number[]): void {
    const status = this.call(name, ...values, this.#scratch + FAILURE);
    if (status === 0) return;
    const error = this.#read(FAILURE);
    const message = this.text("cpx_error_message", error) ?? "unknown error";
    const hasOffset = this.call("cpx_error_offset", error, this.#scratch + LENGTH) !== 0;
    const offset = hasOffset ? this.#read(LENGTH) : undefined;
    this.call("cpx_error_free", error);
    const code = CODES[status];
    if (code !== undefined) throw new CiteprocError(message, code, offset);
    if (status === 4) throw new TypeError(message);
    throw new CiteprocError(message, "internal");
  }

  /** Calls a function that makes a handle. */
  make(name: `cpx_${string}`, ...values: number[]): number {
    this.run(name, ...values, this.#scratch + RESULT);
    return this.#read(RESULT);
  }

  /** Calls a function that makes several lists of texts, up to four. */
  lists(count: number, name: `cpx_${string}`, ...values: number[]): string[][] {
    const places = [0, 4, 8, 12].slice(0, count);
    this.run(name, ...values, ...places.map((place) => this.#scratch + place));
    const lists = places.map((place) => this.#read(place));
    try {
      return lists.map((list) => this.texts(list));
    } finally {
      for (const list of lists) this.free("cpx_texts_free", list);
    }
  }

  #read(place: number): number {
    return this.#view.getUint32(this.#scratch + place, true);
  }

  /** Runs something that needs arguments in memory, and frees them. */
  with<T>(body: () => T): T {
    const before = this.#used;
    const largeBefore = this.#large.length;
    try {
      return body();
    } finally {
      this.#used = before;
      for (const [address, size] of this.#large.splice(largeBefore)) {
        if (!this.#isBroken) this.call("cpx_memory_free", address, size);
      }
    }
  }

  /** Finds memory for an argument. Only use this within `with`. */
  #reserve(size: number): number {
    if (this.#used + size <= SCRATCH) {
      const address = this.#scratch + this.#used;
      // Numbers must stand at multiples of four.
      this.#used += (size + 3) & ~3;
      return address;
    }
    const address = this.call("cpx_memory_new", size);
    if (address === 0) throw new RangeError("there is not enough memory");
    this.#large.push([address, size]);
    return address;
  }

  /** Copies text or bytes. Returns two arguments, which are null for `undefined`. */
  pass(data: Data | undefined): [address: number, length: number] {
    if (data === undefined) return [0, 0];
    if (typeof data === "string") {
      // A character takes three bytes at most.
      if (data.length * 3 <= SCRATCH - this.#used) {
        const address = this.#scratch + this.#used;
        const target = this.#bytes.subarray(address, address + data.length * 3);
        const { written } = encoder.encodeInto(data, target);
        this.#used += (written + 3) & ~3;
        return [address, written];
      }
      data = encoder.encode(data);
    } else if (!(data instanceof Uint8Array)) {
      data = new Uint8Array(data);
    }
    if (data.length === 0) return [0, 0];
    const address = this.#reserve(data.length);
    this.#bytes.set(data, address);
    return [address, data.length];
  }

  /** Copies numbers, for example handles. Returns address and count. */
  passNumbers(numbers: readonly number[]): [address: number, count: number] {
    if (numbers.length === 0) return [0, 0];
    const address = this.#reserve(numbers.length * 4);
    numbers.forEach((number, i) => {
      this.#view.setUint32(address + i * 4, number, true);
    });
    return [address, numbers.length];
  }

  #decode(address: number, length: number): string {
    return decoder.decode(this.#bytes.subarray(address, address + length));
  }

  /** Copies a text that belongs to a handle. */
  text(name: `cpx_${string}`, ...values: number[]): string | undefined {
    const address = this.call(name, ...values, this.#scratch + LENGTH);
    return address === 0 ? undefined : this.#decode(address, this.#read(LENGTH));
  }

  /** Copies an array that belongs to a handle. */
  numbers(name: `cpx_${string}`, handle: number, count?: number): number[] {
    const address =
      count === undefined
        ? this.call(name, handle, this.#scratch + LENGTH)
        : this.call(name, handle);
    const length = count ?? this.#read(LENGTH);
    return Array.from({ length }, (_, i) => this.#view.getUint32(address + i * 4, true));
  }

  /** Copies all texts of a list. */
  texts(list: number): string[] {
    const count = this.call("cpx_texts_count", list);
    const ends = this.numbers("cpx_texts_offsets", list, count + 1);
    const start = this.call("cpx_texts_data", list, 0);
    const length = ends[count]!;
    const whole = this.#decode(start, length);
    // Without other characters than those of ASCII, the places are the same.
    const isAscii = whole.length === length;
    return Array.from({ length: count }, (_, i) =>
      isAscii
        ? whole.slice(ends[i], ends[i + 1])
        : this.#decode(start + ends[i]!, ends[i + 1]! - ends[i]!),
    );
  }

  /** Copies all texts of a new list and frees it. */
  take(list: number): string[] {
    try {
      return this.texts(list);
    } finally {
      this.free("cpx_texts_free", list);
    }
  }
}

let compiled: WebAssembly.Module | undefined;
let current: Library | undefined;

/** Sets the module from which instances are made. */
export function setModule(module: WebAssembly.Module): void {
  compiled ??= module;
}

export function hasModule(): boolean {
  return compiled !== undefined;
}

/** The instance for new objects. After a failure, there is a new one. */
export function library(): Library {
  if (current === undefined || current.isBroken) {
    if (compiled === undefined) {
      throw new Error("call `await init()` before anything else of citeprocx");
    }
    current = new Library(compiled);
  }
  return current;
}

const registry = new FinalizationRegistry<() => void>((free) => {
  free();
});

/** A handle that is freed at the latest when nobody can reach its owner. */
export class Handle {
  readonly library: Library;
  readonly address: number;
  readonly #free: () => void;

  constructor(owner: object, from: Library, address: number, name: `cpx_${string}_free`) {
    this.library = from;
    this.address = address;
    // It must not refer to the owner, which would live forever then.
    this.#free = () => {
      from.free(name, address);
    };
    registry.register(owner, this.#free, this);
  }

  free(): void {
    registry.unregister(this);
    this.#free();
  }
}
