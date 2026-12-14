import { ChangeDetectionStrategy, Component, computed, input, output } from '@angular/core';
import { MenuTrigger } from '@angular/aria/menu';
import { Icon } from '../../design/icon/icon';
import { MenuItem } from '../../design/menu/menuItem';
import { MenuPanel } from '../../design/menu/menuPanel';
import type { PivotHeader } from './pivotHeader';

export interface GroupableField {
  key: string;
  label: string;
}

@Component({
  selector: 'crisol-pivot-header-button',
  imports: [Icon, MenuItem, MenuPanel, MenuTrigger],
  template: `
    @if (header().total) {
      <span class="font-medium">{{ header().label }}</span>
    } @else if (needsGroupBy()) {
      <button type="button" [class]="buttonClasses" ngMenuTrigger [menu]="panel.menu">
        <crisol-icon name="expandGroup" [size]="14" class="text-muted" />{{ header().label }}
      </button>
      <crisol-menu-panel #panel width="min-w-48" (itemSelected)="choose($event)">
        @for (field of groupableFields(); track field.key) {
          <crisol-menu-item [value]="field.key">{{ field.label }}</crisol-menu-item>
        }
      </crisol-menu-panel>
    } @else {
      <button type="button" [class]="buttonClasses" (click)="toggled.emit()">
        <crisol-icon [name]="header().expanded ? 'collapseGroup' : 'expandGroup'" [size]="14" class="text-muted" />{{
          header().label
        }}
      </button>
    }
  `,
  host: { class: 'relative block' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class PivotHeaderButton {
  readonly header = input.required<PivotHeader>();
  readonly groupByCount = input.required<number>();
  readonly groupableFields = input.required<GroupableField[]>();
  readonly toggled = output();
  readonly grouped = output<string>();

  protected readonly buttonClasses =
    'inline-flex max-w-72 items-center gap-1.5 truncate rounded-sm px-1 py-0.5 text-left font-medium ' +
    'text-ink transition-colors duration-100 hover:bg-hover';
  protected readonly needsGroupBy = computed(
    () => !this.header().expanded && this.header().depth >= this.groupByCount(),
  );

  protected choose(value: string | undefined): void {
    if (value) {
      this.grouped.emit(value);
    }
  }
}
