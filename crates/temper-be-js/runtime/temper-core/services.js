/**
 * Services (Temper RFC 674): `import(I)` of an interface links to the
 * implementation the environment provides for `I`, keyed by `I`'s qname.
 */

/** @type {Map<string, unknown>} */
const services = new Map();

/**
 * Makes `implementation` what later `linkService(qname)`s give.
 *
 * @param {string} qname the interface's, as `std/random.type Random`
 * @param {unknown} implementation
 */
export function provideService(qname, implementation) {
  services.set(qname, implementation);
}

/**
 * The implementation provided for the interface with the qname, failing if
 * none is or it isn't one.
 *
 * @template T
 * @param {string} qname
 * @param {new (...args: any[]) => T} type the interface
 * @return {T}
 */
export function linkService(qname, type) {
  const implementation = services.get(qname);
  if (!(implementation instanceof type)) {
    throw Error(`no service provides ${qname}`);
  }
  return implementation;
}

/**
 * 64 random bits from the platform's cryptographic source, for std/random's
 * `SystemStrongRandom`.
 *
 * @return {bigint}
 */
export function systemStrongRandomInt64() {
  const words = new globalThis.BigInt64Array(1);
  globalThis.crypto.getRandomValues(words);
  return words[0];
}
