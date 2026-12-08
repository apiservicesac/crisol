import { ChangeDetectionStrategy, Component, computed, input } from '@angular/core';

export type BadgeTone = 'neutral' | 'accent' | 'info' | 'warning' | 'success' | 'danger';

/** A state badge: a rounded pill in a soft tone (neutral has a hairline). */
@Component({
  selector: 'crisol-badge',
  template: `<ng-content />`,
  host: { '[class]': 'classes()' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class Badge {
  private static readonly toneClasses: Record<BadgeTone, string> = {
    neutral: 'bg-sunken text-muted shadow-[inset_0_0_0_1px_var(--color-line)]',
    accent: 'bg-accent-soft text-accent',
    info: 'bg-info-soft text-info',
    warning: 'bg-warning-soft text-warning',
    success: 'bg-success-soft text-success',
    danger: 'bg-danger-soft text-danger',
  };

  readonly tone = input<BadgeTone>('neutral');

  protected readonly classes = computed(
    () =>
      `inline-flex h-5 max-w-full items-center truncate rounded-full px-2 text-xs font-medium whitespace-nowrap ` +
      Badge.toneClasses[this.tone()],
  );
}
