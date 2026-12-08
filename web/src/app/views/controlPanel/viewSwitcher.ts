import { ChangeDetectionStrategy, Component, input, output } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { ButtonGroup } from '../../design/buttonGroup/buttonGroup';
import { Icon } from '../../design/icon/icon';
import type { ViewTypeDefinition } from '../../core/registry/viewTypeDefinition';
import { isIconName, type IconName } from '../../design/icon/iconSet';

/** The view switcher: one icon per view type joined in one box, the current one tinted. */
@Component({
  selector: 'crisol-view-switcher',
  imports: [ButtonGroup, Icon, TranslocoPipe],
  template: `
    <crisol-button-group [wide]="true">
      @for (view of views(); track view.viewType) {
        <button
          type="button"
          [attr.aria-pressed]="view.viewType === active()"
          [attr.aria-label]="view.label | transloco"
          [attr.title]="view.label | transloco"
          (click)="selected.emit(view.viewType)"
        >
          <crisol-icon [name]="iconOf(view)" />
        </button>
      }
    </crisol-button-group>
  `,
  host: { class: 'contents' },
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
