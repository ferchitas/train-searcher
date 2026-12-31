import { Component } from '@angular/core';
import { TestBed } from '@angular/core/testing';

import { ClockTimePipe } from './clock-time.pipe';
import { MoneyPipe } from './money.pipe';

@Component({
  imports: [ClockTimePipe, MoneyPipe],
  template: `{{ 3100 | money }} · {{ '00:30' | clockTime: 1 }}`,
})
class HostComponent {}

describe('format pipes in templates', () => {
  it('render through the template', () => {
    const fixture = TestBed.createComponent(HostComponent);
    fixture.detectChanges();

    expect((fixture.nativeElement as HTMLElement).textContent).toBe('31,00 € · 00:30 (+1)');
  });
});
