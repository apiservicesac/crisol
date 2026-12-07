import { NgTemplateOutlet } from '@angular/common';
import { ChangeDetectionStrategy, Component, computed, input, output, type TemplateRef } from '@angular/core';
import { evaluateModifier } from '../../core/arch/expressions/expressionEvaluator';
import type { ServerRecord } from '../../core/api/types/recordValues';
import { Checkbox } from '../../design/checkbox/checkbox';
import type { ListColumn } from './listColumn';
import { ListCell } from './cells/listCell';

/** What a row offers at its end: the object buttons of a one2many line, its trash. */
export interface RowActionsContext {
  $implicit: ServerRecord;
}

/** A row of a list in read mode: its selection checkbox (when the list selects), one cell per column, its actions. */
@Component({
  selector: 'tr[crisol-list-row]',
  imports: [Checkbox, ListCell, NgTemplateOutlet],
  template: `
    @if (selectable()) {
      <td class="h-10 w-11 border-b border-line pl-3.5" (click)="$event.stopPropagation()">
        <crisol-checkbox [checked]="selected()" [label]="recordName()" (checkedChange)="toggled.emit($event)" />
      </td>
    }
    @for (column of columns(); track column.name) {
      <td crisol-list-cell [column]="column" [record]="record()"></td>
    }
    <td class="border-b border-line px-1 text-right whitespace-nowrap" (click)="stopWhenActions($event)">
      @if (actions(); as template) {
        <ng-container *ngTemplateOutlet="template; context: { $implicit: record() }" />
      }
    </td>
  `,
  host: {
    class: 'cursor-pointer hover:bg-canvas',
    '[class.bg-accent-soft]': 'selected()',
    '[class.text-muted]': 'muted()',
    '(click)': 'opened.emit()',
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ListRow {
  readonly record = input.required<ServerRecord>();
  readonly columns = input.required<ListColumn[]>();
  readonly selected = input(false);
  readonly selectable = input(true);
  readonly actions = input<TemplateRef<RowActionsContext> | null>(null);
  /** The list arch's `decoration-muted` (`not active`): the row reads muted when it holds for the record. */
  readonly mutedWhen = input<string | undefined>(undefined);
  protected readonly muted = computed(() => evaluateModifier(this.mutedWhen(), this.record()));
  readonly toggled = output<boolean>();
  readonly opened = output();

  protected readonly recordName = computed(() => {
    const name = this.record()['name'];
    return typeof name === 'string' ? name : null;
  });

  /** A click on a row's actions does not open the row. */
  protected stopWhenActions(event: Event): void {
    if (this.actions()) {
      event.stopPropagation();
    }
  }
}
