import { ChangeDetectionStrategy, Component, computed, inject, input, signal } from '@angular/core';
import { QueryClient } from '@tanstack/angular-query';
import { ErrorDescriber } from '../../core/api/errorDescriber';
import { RecordApi } from '../../core/api/recordApi';
import type { ServerRecord } from '../../core/api/types/recordValues';
import { Toggle } from '../../design/toggle/toggle';
import { ToastStore } from '../../design/toast/toastStore';
import type { ListColumn } from './listColumn';

/** Odoo's `boolean_toggle` in a list: a switch that saves the record at once, without opening it. */
@Component({
  selector: 'crisol-boolean-toggle-cell',
  imports: [Toggle],
  template: `
    <button
      crisol-toggle
      [checked]="checked()"
      [disabled]="readonly() || saving()"
      [attr.aria-label]="column().label"
      (click)="$event.stopPropagation()"
      (checkedChange)="save($event)"
    ></button>
  `,
  host: { class: 'inline-flex align-middle' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class BooleanToggleCell {
  private readonly recordApi = inject(RecordApi);
  private readonly queryClient = inject(QueryClient);
  private readonly toastStore = inject(ToastStore);
  private readonly errorDescriber = inject(ErrorDescriber);

  readonly column = input.required<ListColumn>();
  readonly record = input.required<ServerRecord>();
  readonly readonly = input(false);

  protected readonly saving = signal(false);
  protected readonly checked = computed(() => this.record()[this.column().name] === true);

  protected async save(checked: boolean): Promise<void> {
    const column = this.column();
    this.saving.set(true);
    try {
      await this.recordApi.write(column.model, [this.record().id], { [column.name]: checked });
    } catch (error) {
      this.toastStore.show('danger', this.errorDescriber.describe(error));
    } finally {
      await this.queryClient.invalidateQueries({ queryKey: RecordApi.modelKey(column.model) });
      this.saving.set(false);
    }
  }
}
