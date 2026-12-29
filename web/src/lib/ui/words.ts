const numbers = new Intl.NumberFormat("en");

/** "1 row", or "1,204 rows". */
export const count = (amount: number, one: string, many = `${one}s`) =>
  `${numbers.format(amount)} ${amount === 1 ? one : many}`;

const round = (value: number) => numbers.format(Number(value.toPrecision(1)));

/** "about 0.5 s". An estimate, so it has one digit that counts. */
export const duration = (milliseconds: number) => {
  if (milliseconds < 1) {
    return "under 1 ms";
  }
  if (milliseconds < 100) {
    return `about ${round(milliseconds)} ms`;
  }
  return milliseconds < 60_000
    ? `about ${round(milliseconds / 1000)} s`
    : `about ${count(Number((milliseconds / 60_000).toPrecision(1)), "minute")}`;
};
