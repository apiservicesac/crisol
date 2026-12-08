import { ChangeDetectionStrategy, Component, computed } from '@angular/core';
import { PriorityStars } from '../../../../design/priorityStars/priorityStars';
import { FieldWidget } from '../fieldWidget';

/** Odoo's `widget="priority"` of a selection: a star per value above the first, filled up to the record's. */
@Component({
  selector: 'crisol-priority-widget',
  imports: [PriorityStars],
  template: `
    <crisol-priority-stars
      [labels]="labels()"
      [level]="level()"
      [readonly]="readonly()"
      [attr.aria-label]="field().string"
      (picked)="pick($event)"
    />
  `,
  host: { class: 'flex min-h-7.5 items-center' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class PriorityWidget extends FieldWidget {
  private readonly values = computed(() => (this.field().selection ?? []).map(([value]) => value));
  protected readonly labels = computed(() => (this.field().selection ?? []).slice(1).map(([, label]) => label));
  protected readonly level = computed(() => Math.max(this.values().indexOf(String(this.value() ?? '')), 0));

  protected pick(level: number): void {
    this.setValue(this.values()[level] ?? false);
  }
}
