/**
 * Services (Temper RFC 674): `import(I)` of an interface calls the
 * provider the environment has for `I`, keyed by `I`'s qname, and gives
 * what it makes.
 */

/** @type {Map<string, () => unknown>} */
const services = new Map();

/**
 * Makes `provider` what later `linkService(qname)`s call.
 *
 * @param {string} qname the interface's, as `std/random.type Random`
 * @param {() => unknown} provider
 */
export function provideService(qname, provider) {
  services.set(qname, provider);
}

/**
 * What the provider for the interface with the qname makes, failing if
 * there's no provider or it makes something else.
 *
 * @template T
 * @param {string} qname
 * @param {new (...args: any[]) => T} type the interface
 * @return {T}
 */
export function linkService(qname, type) {
  const provider = services.get(qname);
  const implementation = provider?.();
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
