import { ChangeDetectionStrategy, Component, computed, input } from '@angular/core';

export type RibbonTone = 'success' | 'danger' | 'warning' | 'info' | 'accent';

@Component({
  selector: 'crisol-ribbon',
  template: `<span [class]="bandClasses()">{{ title() }}</span>`,
  host: {
    class: 'pointer-events-none absolute top-0 right-0 z-3 size-40 overflow-hidden in-[.has-stat-buttons]:top-12.25',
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
      'absolute -top-10 left-3 block h-10 w-56.5 origin-bottom-left rotate-45 text-center text-[15px] leading-10 ' +
      'font-bold tracking-[0.02em] text-on-accent uppercase dark:text-canvas ' +
      Ribbon.toneClasses[this.tone()],
  );
}
