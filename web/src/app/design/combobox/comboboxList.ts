import { ChangeDetectionStrategy, Component, input, output } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { Icon } from '../icon/icon';
import { Skeleton } from '../skeleton/skeleton';
import type { ComboboxCommand, ComboboxOption } from './comboboxItems';

/**
 * The list of a combobox: a 4 pixel rounded panel with a light shadow and a thin scrollbar, its choices (the current
 * one bold with a tick, the highlighted one tinted) and then its commands in the accent. Rows are numbered choices
 * first; `chosen` and `hovered` give that number.
 */
@Component({
  selector: 'crisol-combobox-list',
  imports: [Icon, Skeleton, TranslocoPipe],
  template: `
    @if (loading()) {
      <div class="flex flex-col gap-2 px-1.5 py-1.5" aria-busy="true">
        <crisol-skeleton class="h-3.5 w-40" />
        <crisol-skeleton class="h-3.5 w-28" />
      </div>
    } @else if (errorText(); as error) {
      <div class="flex min-h-7 items-center px-1.5 text-danger">{{ error }}</div>
    } @else {
      @for (option of options(); track option.key; let index = $index) {
        <div
          role="option"
          class="flex min-h-7 cursor-pointer items-center gap-2 rounded-xs px-1.5 py-1 leading-[1.4]"
          [class.bg-hover]="index === activeIndex()"
          [class.font-semibold]="option.key === currentKey()"
          [id]="rowId(index)"
          [attr.aria-selected]="option.key === currentKey()"
          (mousedown)="$event.preventDefault()"
          (mousemove)="hovered.emit(index)"
          tabindex="-1"
          (click)="chosen.emit(index)"
          (keydown.enter)="chosen.emit(index)"
        >
          <span class="min-w-0 flex-1">{{ option.label }}</span>
          @if (option.key === currentKey()) {
            <crisol-icon name="check" class="ml-auto text-accent" [size]="13" [strokeWidth]="2" />
          }
        </div>
      } @empty {
        @if (commands().length === 0) {
          <div class="flex min-h-7 items-center px-1.5 text-subtle">{{ 'combobox.empty' | transloco }}</div>
        }
      }
      @for (command of commands(); track command.key; let index = $index) {
        @let row = options().length + index;
        <div
          role="option"
          class="flex min-h-7 cursor-pointer items-center rounded-xs px-1.5 py-1 leading-[1.4] text-accent"
          [class.bg-hover]="row === activeIndex()"
          [id]="rowId(row)"
          [attr.aria-selected]="false"
          (mousedown)="$event.preventDefault()"
          (mousemove)="hovered.emit(row)"
          tabindex="-1"
          (click)="chosen.emit(row)"
          (keydown.enter)="chosen.emit(row)"
        >
          {{ command.label }}
        </div>
      }
    }
  `,
  host: {
    role: 'listbox',
    class:
      'block max-h-80 w-max min-w-full animate-pop-in overflow-y-auto rounded-sm border border-line bg-surface p-1 ' +
      'text-base shadow-combobox scrollbar-thin',
    '[id]': 'listId()',
    '[attr.aria-label]': 'ariaLabel()',
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ComboboxList {
  readonly listId = input.required<string>();
  readonly ariaLabel = input<string | null>(null);
  readonly options = input<readonly ComboboxOption[]>([]);
  readonly commands = input<readonly ComboboxCommand[]>([]);
  readonly currentKey = input<string | null>(null);
  readonly activeIndex = input(-1);
  readonly loading = input(false);
  readonly errorText = input<string | null>(null);
  readonly chosen = output<number>();
  readonly hovered = output<number>();

  rowId(index: number): string {
    return `${this.listId()}-row-${String(index)}`;
  }
}
