import { ChangeDetectionStrategy, Component, input, output } from '@angular/core';
import { Icon } from '../icon/icon';

/**
 * Odoo's priority stars: one star per level above the lowest, filled up to the current one. Clicking a star sets its
 * level, clicking the current one again clears it; read-only stars only show it.
 */
@Component({
  selector: 'crisol-priority-stars',
  imports: [Icon],
  template: `
    @for (label of labels(); track $index; let index = $index) {
      <button
        type="button"
        class="grid size-6 place-items-center rounded-sm disabled:cursor-default"
        [class]="index < level() ? 'text-tag-3 [&_svg]:fill-current' : 'text-line-strong hover:text-tag-3'"
        [disabled]="readonly()"
        [attr.aria-label]="label"
        [attr.title]="label"
        [attr.aria-pressed]="index < level()"
        (click)="$event.stopPropagation(); picked.emit(index + 1 === level() ? 0 : index + 1)"
      >
        <crisol-icon name="star" [size]="16" />
      </button>
    }
  `,
  host: { class: 'inline-flex items-center', role: 'group' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class PriorityStars {
  /** The name of each level above the lowest, one star each. */
  readonly labels = input.required<readonly string[]>();
  /** How many stars are filled. */
  readonly level = input(0);
  readonly readonly = input(false);
  readonly picked = output<number>();
}
