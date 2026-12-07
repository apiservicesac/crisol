import { ChangeDetectionStrategy, Component, input, output } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { Icon } from '../../design/icon/icon';
import type { CollectionViewType } from '../search/collectionState';

@Component({
  selector: 'crisol-view-switcher',
  imports: [Icon, TranslocoPipe],
  template: `
    @for (viewType of viewTypes(); track viewType) {
      <button
        type="button"
        class="grid h-7.5 w-8.5 place-items-center text-muted hover:text-ink"
        [class.bg-accent-soft]="viewType === active()"
        [class.text-accent]="viewType === active()"
        [attr.aria-pressed]="viewType === active()"
        [attr.aria-label]="'views.' + viewType | transloco"
        [attr.title]="'views.' + viewType | transloco"
        (click)="selected.emit(viewType)"
      >
        <crisol-icon [name]="viewType" />
      </button>
    }
  `,
  host: {
    class: 'inline-flex overflow-hidden rounded-md border border-line-strong',
    role: 'group',
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ViewSwitcher {
  readonly viewTypes = input.required<CollectionViewType[]>();
  readonly active = input.required<CollectionViewType>();
  readonly selected = output<CollectionViewType>();
}
