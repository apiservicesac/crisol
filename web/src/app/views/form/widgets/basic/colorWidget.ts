import { ChangeDetectionStrategy, Component, computed } from '@angular/core';
import { FieldWidget } from '../fieldWidget';

/** Odoo's `color` widget of a char field holding a hex color (`#1f3a5f`): a swatch to pick it and its code. */
@Component({
  selector: 'crisol-color-widget',
  template: `
    <label class="inline-flex items-center gap-2">
      <input
        type="color"
        class="size-7 cursor-pointer rounded-sm border border-line bg-surface p-0.5 disabled:cursor-default"
        [id]="inputId()"
        [value]="color() || '#000000'"
        [disabled]="readonly()"
        [attr.aria-label]="field().string"
        (input)="setValue(inputValue($event))"
      />
      <span class="font-mono text-sm text-muted">{{ color() }}</span>
    </label>
  `,
  host: { class: 'block' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ColorWidget extends FieldWidget {
  protected readonly color = computed(() => {
    const value = this.value();
    return typeof value === 'string' ? value : '';
  });
}
