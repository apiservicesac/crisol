import { ChangeDetectionStrategy, Component, input } from '@angular/core';
import { Icon } from '../icon/icon';

/** The room for a sign-in page's message: empty, or the failure in the danger tone on one line. */
@Component({
  selector: 'crisol-auth-alert',
  imports: [Icon],
  template: `
    @if (message(); as text) {
      <p
        class="m-0 flex items-center gap-2 rounded-md bg-danger-soft px-2.5 py-1.5 text-sm leading-[1.3] text-danger"
        role="alert"
      >
        <crisol-icon name="error" class="shrink-0" [size]="14" /><span>{{ text }}</span>
      </p>
    }
  `,
  host: { class: 'mt-3 mb-1 block min-h-3.5' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class AuthAlert {
  readonly message = input<string | null>(null);
}
