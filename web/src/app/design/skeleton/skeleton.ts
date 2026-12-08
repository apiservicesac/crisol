import { ChangeDetectionStrategy, Component } from '@angular/core';

@Component({
  selector: 'crisol-skeleton',
  template: '',
  host: { class: 'block animate-pulse rounded-sm bg-skeleton', 'aria-hidden': 'true' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class Skeleton {}
