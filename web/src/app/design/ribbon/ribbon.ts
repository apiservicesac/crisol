import { ChangeDetectionStrategy, Component, computed, input } from '@angular/core';

export type RibbonTone = 'success' | 'danger' | 'warning' | 'info' | 'accent';

/**
 * The `web_ribbon` widget: a band across the top right corner of the sheet, such as Archived or Paid; under the smart
 * buttons when the sheet has them.
 */
@Component({
  selector: 'crisol-ribbon',
  template: `<span [class]="bandClasses()">{{ title() }}</span>`,
  host: {
    class: 'pointer-events-none absolute top-0 right-0 z-3 size-37.5 overflow-hidden in-[.has-stat-buttons]:top-12.25',
  },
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
      'absolute top-7.5 -right-10.5 block w-50 rotate-45 py-1.25 text-center text-[12.5px] font-semibold ' +
      'tracking-[0.06em] text-on-accent uppercase shadow-[0_2px_6px_rgb(0_0_0/0.15)] dark:text-canvas ' +
      Ribbon.toneClasses[this.tone()],
  );
}
