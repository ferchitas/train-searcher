import { ClockTimePipe } from './clock-time.pipe';

describe('ClockTimePipe', () => {
  const pipe = new ClockTimePipe();

  it('keeps same-day times as they are', () => {
    expect(pipe.transform('07:05')).toBe('07:05');
    expect(pipe.transform('23:59', 0)).toBe('23:59');
  });

  it('marks next-day arrivals', () => {
    expect(pipe.transform('00:30', 1)).toBe('00:30 (+1)');
  });

  it.each([null, undefined, ''])('formats %o as empty', (value) => {
    expect(pipe.transform(value, 1)).toBe('');
  });
});
