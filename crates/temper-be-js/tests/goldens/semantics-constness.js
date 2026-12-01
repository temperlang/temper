{
  let nci = 1;
  console.log(`nci = ${nci}`);
  nci = 2;
  console.log(`nci = ${nci}`);
  /** @type {number} */
  let nc;
  nc = 1;
  console.log(`nc = ${nc}`);
  nc = 2;
  console.log(`nc = ${nc}`);
  {
    let i = 0;
    while (i < 3) {
      /** @type {number} */
      let ncl;
      ncl = i;
      console.log(`ncl = ${ncl}`);
      i = (i + 1) | 0;
    }
  }
  const ci = 1;
  console.log(`ci = ${ci}`);
  console.log("failed to set ci");
  console.log(`ci = ${ci}`);
  /** @type {number} */
  let c;
  c = 1;
  console.log(`c = ${c}`);
  console.log("failed to set c");
  console.log(`c = ${c}`);
  {
    let i2 = 0;
    while (i2 < 3) {
      /** @type {number} */
      let cl;
      cl = i2;
      console.log(`cl = ${cl}`);
      i2 = (i2 + 1) | 0;
    }
  }
}
