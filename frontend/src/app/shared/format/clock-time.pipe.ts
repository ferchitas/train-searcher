import { Pipe, PipeTransform } from '@angular/core';

/** Formats an `HH:MM` time, adding `(+N)` when it falls N days later. */
@Pipe({ name: 'clockTime' })
export class ClockTimePipe implements PipeTransform {
  /**
   * @param value time as `HH:MM`
   * @param dayOffset days after the travel date (contract `arrivalDayOffset`)
   * @returns formatted time, e.g. `"00:30 (+1)"`, or `''` when there is no time
   */
  transform(value: string | null | undefined, dayOffset = 0): string {
    if (!value) {
      return '';
    }
    return dayOffset > 0 ? `${value} (+${dayOffset})` : value;
  }
}
