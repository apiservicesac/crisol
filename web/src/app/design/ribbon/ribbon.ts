import { ChangeDetectionStrategy, Component, computed, input } from '@angular/core';

export type RibbonTone = 'success' | 'danger' | 'warning' | 'info' | 'accent';

/** Odoo's `web_ribbon`: a band across the top right corner of the sheet, such as Archived or Paid. */
@Component({
  selector: 'crisol-ribbon',
  template: `<span [class]="bandClasses()">{{ title() }}</span>`,
  host: { class: 'pointer-events-none absolute top-0 right-0 z-10 size-28 overflow-hidden', 'aria-hidden': 'false' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class Ribbon {
  private static readonly toneClasses: Record<RibbonTone, string> = {
    success: 'bg-success',
    danger: 'bg-danger',
    warning: 'bg-warning',
    info: 'bg-info',
    accent: 'bg-accent',
  };

  readonly title = input.required<string>();
  readonly tone = input<RibbonTone>('success');

  protected readonly bandClasses = computed(
    () =>
      'absolute top-6 -right-9 block w-40 rotate-45 py-1 text-center text-xs font-semibold tracking-wide text-on-accent uppercase shadow-float ' +
      Ribbon.toneClasses[this.tone()],
  );
}
