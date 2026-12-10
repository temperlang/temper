import {
  Box,
  Packet,
  feed,
  held,
  heldHex,
  heldIf,
  keep,
  keepAll,
  keepMaybe,
  keptAllHex,
  same,
} from "./bytes-host/index.js";

/** @param {Uint8Array} b */
const hex = (b) => Array.from(b, (x) => x.toString(16).padStart(2, "0")).join("");

const given = new Uint8Array([1, 2, 3]);
keep(given);
given[0] = 9;
console.log(`keep ${heldHex()}`);
keepMaybe(given);
given[1] = 9;
console.log(`keepMaybe ${heldHex()}`);
const box = new Box(given);
given[2] = 9;
console.log(`Box ${box.hex()}`);

held()[0] = 0;
console.log(`held ${heldHex()}`);
const maybe = heldIf(true);
if (maybe !== null) {
  maybe[0] = 0;
}
console.log(`heldIf ${heldHex()} ${heldIf(false)}`);
box.bytes[0] = 0;
console.log(`Box.bytes ${box.hex()}`);

const mine = new Uint8Array([4, 5]);
console.log(`same ${same(mine) === mine}`);
const parts = [new Uint8Array([6]), new Uint8Array([7])];
keepAll(parts);
parts[0][0] = 0;
parts[1] = new Uint8Array([0]);
console.log(`keepAll ${keptAllHex()}`);
const packet = new Packet(given);
given[0] = 1;
packet.payload[0] = 0;
console.log(`Packet.payload ${hex(packet.payload)}`);

class Keeper {
  /** @type {Uint8Array | null} */
  data = null;

  /** @param {Uint8Array} data */
  take(data) {
    this.data = data;
    data[0] = 0;
  }
}
feed(new Keeper());
console.log(`Sink ${heldHex()}`);
