
/**
 * The methods that only stand for an interface's abstract ones.
 * @type {WeakSet<object>}
 */
const abstractMethods = new WeakSet();

/**
 * Says which of an interface's methods are abstract, for `type` to never
 * copy one over a method that has a body.
 *
 * @param {{ prototype: any }} iface
 * @param {string[]} names
 * @returns {void}
 */
export const markAbstract = (iface, ...names) => {
  for (const name of names) {
    abstractMethods.add(iface.prototype[name]);
  }
};

/**
 * What an interface's abstract method does, if a host class that extends
 * the interface doesn't define it.
 *
 * @param {string} name `Interface.method`
 * @returns {never}
 */
export const unimplementedMethod = (name) => {
  throw new TypeError(`${name} is abstract, and the object's class doesn't define it`);
};

/**
 * Copies a prototype's own members onto another's, but no abstract method
 * over one with a body, so a default wins whichever interface comes first.
 *
 * @param {any} target
 * @param {any} source
 * @returns {void}
 */
const copyMembers = (target, source) => {
  for (const key of Reflect.ownKeys(source)) {
    const member = /** @type {PropertyDescriptor} */ (
      Object.getOwnPropertyDescriptor(source, key)
    );
    const present = Object.getOwnPropertyDescriptor(target, key);
    if (present && abstractMethods.has(member.value) && !abstractMethods.has(present.value)) {
      continue;
    }
    Object.defineProperty(target, key, member);
  }
};

/**
 * A temper Super-Type.
 *
 * Returns a `Union`.
 * Temper types always extend a Union made by this function.
 * Only takes temper types as inputs.
 *
 * Examples:
 *
 * Basic usage with multiple inheritance.
 * ```js
 * class Plant extends type() {}
 * class Potato extends type(Plant) {}
 * class Snack extends type() {}
 * class Fry extends type(Potato, Snack) {}
 * ```
 *
 * The following will not work because Basic does not extend `type()`.
 * ```
 * class Basic {}
 * class Sub extends type(Basic) {}
 * ```
 *
 * The following will work.
 * ```
 * class Pet extends type() {}
 * class Dog extends Pet {}
 * ```
 *
 * type()
 * @param {typeof Union} superTypes
 * @return {Union}
 */
export const type = (...superTypes) => {
  const key = Symbol();

  class Union {
    static [Symbol.hasInstance] = (instance) => {
      return typeof instance === 'object' && instance !== null && key in instance;
    };
  }

  Union.prototype[key] = null;

  for (const superType of superTypes.reverse()) {
    let proto = Object.getPrototypeOf(superType.prototype);
    for (const sym of Object.getOwnPropertySymbols(proto)) {
      Union.prototype[sym] = null;
    }
    copyMembers(Union.prototype, proto);
    copyMembers(Union.prototype, superType.prototype);
  }

  return Union;
};
