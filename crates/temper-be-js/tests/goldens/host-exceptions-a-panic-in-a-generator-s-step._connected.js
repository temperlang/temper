// @ts-check

/**
 * @param {number} n
 * @returns {number}
 */
export const hostFails = (n) => {
  throw new TypeError("host io failed", { cause: new Error("disk full") });
};

/** @returns {Promise<number>} */
export const hostBroken = () => Promise.reject(new TypeError("host promise broken"));
