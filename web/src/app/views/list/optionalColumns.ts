import { ChangeDetectionStrategy, Component, ElementRef, inject, input, output, signal } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { Checkbox } from '../../design/checkbox/checkbox';
import { Icon } from '../../design/icon/icon';
import type { ListColumn } from './listColumn';

@Component({
  selector: 'crisol-optional-columns',
  imports: [Checkbox, Icon, TranslocoPipe],
  template: `
    <button
      type="button"
      class="grid size-7 place-items-center rounded-sm text-muted hover:bg-sunken hover:text-ink"
      [attr.aria-expanded]="open()"
      [attr.aria-label]="'list.optionalColumns' | transloco"
      [attr.title]="'list.optionalColumns' | transloco"
      (click)="open.set(!open())"
    >
      <crisol-icon name="chevronDown" [size]="16" />
    </button>
    @if (open()) {
      <div class="absolute top-full right-0 z-30 mt-1 w-56 rounded-lg border border-line bg-surface p-2 shadow-overlay">
        <p class="px-2.5 pt-1 pb-2 text-xs font-semibold text-subtle">{{ 'list.optionalColumns' | transloco }}</p>
        @for (column of columns(); track column.name) {
          <div class="flex items-center gap-2 rounded-sm px-2.5 py-1.75 font-normal text-ink hover:bg-sunken">
            <crisol-checkbox
              [inputId]="'optional-column-' + column.name"
              [checked]="shown().includes(column.name)"
              (checkedChange)="toggled.emit(column.name)"
            />
            <label class="flex-1 cursor-pointer" [for]="'optional-column-' + column.name">{{ column.label }}</label>
          </div>
        }
      </div>
    }
  `,
  host: {
    class: 'relative inline-flex',
    '(document:pointerdown)': 'closeOnOutsideClick($event)',
    '(keydown.escape)': 'open.set(false)',
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class OptionalColumns {
  private readonly host = inject<ElementRef<HTMLElement>>(ElementRef);
  readonly columns = input.required<ListColumn[]>();
  readonly shown = input.required<string[]>();
  readonly toggled = output<string>();
  protected readonly open = signal(false);

  protected closeOnOutsideClick(event: PointerEvent): void {
    if (event.target instanceof Node && !this.host.nativeElement.contains(event.target)) {
      this.open.set(false);
    }
  }
}
