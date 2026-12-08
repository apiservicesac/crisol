import { ChangeDetectionStrategy, Component, computed, inject, input, signal } from '@angular/core';
import { ErrorReporter } from '../../../core/feedback/errorReporter';
import { RecordMutations } from '../../../core/data/recordMutations';
import type { ServerRecord } from '../../../core/api/types/recordValues';
import { Checkbox } from '../../../design/checkbox/checkbox';
import { Toggle } from '../../../design/toggle/toggle';
import type { ListColumn } from '../listColumn';

/**
 * A boolean a list changes in place: Odoo's `boolean_toggle` switch, or the checkbox of an editable list's column.
 * Either saves the record at once, without opening or editing the row.
 */
@Component({
  selector: 'crisol-boolean-cell',
  imports: [Checkbox, Toggle],
  template: `
    @if (appearance() === 'toggle') {
      <button
        crisol-toggle
        [checked]="checked()"
        [disabled]="readonly() || saving()"
        [attr.aria-label]="column().label"
        (click)="$event.stopPropagation()"
        (checkedChange)="save($event)"
      ></button>
    } @else {
      <crisol-checkbox
        [checked]="checked()"
        [disabled]="readonly() || saving()"
        [label]="column().label"
        (checkedChange)="save($event)"
      />
    }
  `,
  host: { class: 'inline-flex align-middle' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class BooleanCell {
  private readonly mutations = inject(RecordMutations);
  private readonly errorReporter = inject(ErrorReporter);

  readonly column = input.required<ListColumn>();
  readonly record = input.required<ServerRecord>();
  readonly readonly = input(false);
  readonly appearance = input<'toggle' | 'checkbox'>('toggle');

  protected readonly saving = signal(false);
  protected readonly checked = computed(() => this.record()[this.column().name] === true);

  protected async save(checked: boolean): Promise<void> {
    const column = this.column();
    const saved = await this.errorReporter.attempt(
      () => this.mutations.write(column.model, [this.record().id], { [column.name]: checked }),
      this.saving,
    );
    if (!saved) {
      // The checkbox shows the stored value again.
      await this.mutations.refresh(column.model);
    }
  }
}
