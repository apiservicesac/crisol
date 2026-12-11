import { ChangeDetectionStrategy, Component, input, output } from '@angular/core';
import { Icon } from '../icon/icon';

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
  readonly labels = input.required<readonly string[]>();
  readonly level = input(0);
  readonly readonly = input(false);
  readonly picked = output<number>();
}
