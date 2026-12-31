import { Pipe, PipeTransform } from '@angular/core';

import type { components } from '../../core/api/schema';

type Money = components['schemas']['Money'];

/**
 * Formats euro cents as `"31,00 €"` (FR-021), matching the backend format.
 * Uses integer arithmetic only, so there are no floating-point rounding errors.
 */
@Pipe({ name: 'money' })
export class MoneyPipe implements PipeTransform {
  /**
   * @param value amount in cents or a contract `Money`
   * @returns formatted amount, or `''` when there is no amount
   */
  transform(value: Money | number | null | undefined): string {
    if (value === null || value === undefined) {
      return '';
    }
    const cents = typeof value === 'number' ? value : value.cents;
    const sign = cents < 0 ? '-' : '';
    const abs = Math.abs(Math.trunc(cents));
    const euros = Math.trunc(abs / 100);
    const rest = String(abs % 100).padStart(2, '0');
    return `${sign}${euros},${rest} €`;
  }
}
