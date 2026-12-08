import { ChangeDetectionStrategy, Component, input, output } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { Icon } from '../../design/icon/icon';
import type { ViewTypeDefinition } from '../../core/registry/viewTypeDefinition';
import { isIconName, type IconName } from '../../design/icon/iconSet';

@Component({
  selector: 'crisol-view-switcher',
  imports: [Icon, TranslocoPipe],
  template: `
    @for (view of views(); track view.viewType) {
      <button
        type="button"
        class="grid h-6.5 w-8 place-items-center rounded-sm hover:bg-sunken"
        [class.bg-sunken]="view.viewType === active()"
        [attr.aria-pressed]="view.viewType === active()"
        [attr.aria-label]="view.label | transloco"
        [attr.title]="view.label | transloco"
        (click)="selected.emit(view.viewType)"
      >
        <crisol-icon [name]="iconOf(view)" />
      </button>
    }
  `,
  host: {
    class: 'inline-flex gap-0.5 rounded-md border border-line-strong bg-surface p-0.5',
    role: 'group',
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ViewSwitcher {
  readonly views = input.required<ViewTypeDefinition[]>();
  readonly active = input.required<string>();
  readonly selected = output<string>();

  protected iconOf(view: ViewTypeDefinition): IconName {
    return isIconName(view.icon) ? view.icon : 'list';
  }
}
