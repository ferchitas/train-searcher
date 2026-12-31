import { MoneyPipe } from './money.pipe';

describe('MoneyPipe', () => {
  const pipe = new MoneyPipe();

  it.each([
    [3100, '31,00 €'],
    [0, '0,00 €'],
    [5, '0,05 €'],
    [1999, '19,99 €'],
    [123456, '1234,56 €'],
    [-250, '-2,50 €'],
  ])('formats %i cents as %s', (cents, expected) => {
    expect(pipe.transform(cents)).toBe(expected);
  });

  it('formats a contract Money', () => {
    expect(pipe.transform({ cents: 4550, currency: 'EUR' })).toBe('45,50 €');
  });

  it.each([null, undefined])('formats %s as empty', (value) => {
    expect(pipe.transform(value)).toBe('');
  });
});
