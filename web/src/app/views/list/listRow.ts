import { NgTemplateOutlet } from '@angular/common';
import { ChangeDetectionStrategy, Component, computed, input, output, type TemplateRef } from '@angular/core';
import { ExpressionEvaluator } from '../../core/arch/expressions/expressionEvaluator';
import type { ServerRecord } from '../../core/api/types/serverRecord';
import { Checkbox } from '../../design/checkbox/checkbox';
import type { ListColumn } from './listColumn';
import { ListCell } from './cells/listCell';

export interface RowActionsContext {
  $implicit: ServerRecord;
}

@Component({
  selector: 'tr[crisol-list-row]',
  imports: [Checkbox, ListCell, NgTemplateOutlet],
  template: `
    @if (selectable()) {
      <td class="h-row w-11 border-b border-line pl-4" (click)="$event.stopPropagation()">
        <crisol-checkbox [checked]="selected()" [label]="recordName()" (checkedChange)="toggled.emit($event)" />
      </td>
    }
    @for (column of columns(); track column.name) {
      <td crisol-list-cell [column]="column" [record]="record()" [first]="column.name === leadColumn()"></td>
    }
    <td class="border-b border-line pr-2.5 text-right whitespace-nowrap" (click)="stopWhenActions($event)">
      @if (actions(); as template) {
        <ng-container *ngTemplateOutlet="template; context: { $implicit: record() }" />
      }
    </td>
  `,
  host: {
    class:
      'cursor-pointer outline-none [&>td]:transition-colors [&>td]:duration-75 hover:[&>td]:bg-row-hover ' +
      'focus-visible:[&>td]:bg-row-hover focus-visible:shadow-[inset_2px_0_var(--color-accent)]',
    tabindex: '0',
    '[attr.aria-label]': 'recordName()',
    '[class]': 'stateClasses()',
    '(click)': 'opened.emit()',
    '(keydown.enter)': 'openFromKeyboard($event)',
    '(keydown.space)': 'openFromKeyboard($event)',
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ListRow {
  readonly record = input.required<ServerRecord>();
  readonly columns = input.required<ListColumn[]>();
  protected readonly leadColumn = computed(() => this.columns().find((column) => !column.handle)?.name ?? null);
  readonly selected = input(false);
  readonly selectable = input(true);
  readonly actions = input<TemplateRef<RowActionsContext> | null>(null);
  readonly mutedWhen = input<string | undefined>(undefined);
  protected readonly muted = computed(() => ExpressionEvaluator.evaluateModifier(this.mutedWhen(), this.record()));
  protected readonly stateClasses = computed(
    () => `${this.selected() ? '[&>td]:bg-accent-soft!' : ''} ${this.muted() ? '[&>td]:text-subtle!' : ''}`,
  );
  readonly toggled = output<boolean>();
  readonly opened = output();

  protected readonly recordName = computed(() => {
    const name = this.record()['name'];
    return typeof name === 'string' ? name : null;
  });

  protected openFromKeyboard(event: Event): void {
    if (event.target === event.currentTarget) {
      event.preventDefault();
      this.opened.emit();
    }
  }

  protected stopWhenActions(event: Event): void {
    if (this.actions()) {
      event.stopPropagation();
    }
  }
}
