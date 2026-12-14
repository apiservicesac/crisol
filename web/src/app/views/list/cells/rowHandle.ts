import { ChangeDetectionStrategy, Component } from '@angular/core';
import { CdkDragHandle } from '@angular/cdk/drag-drop';
import { Icon } from '../../../design/icon/icon';

@Component({
  selector: 'crisol-row-handle',
  imports: [Icon],
  hostDirectives: [CdkDragHandle],
  template: `<crisol-icon name="grip" [size]="14" />`,
  host: {
    class: 'grid h-full w-8 cursor-grab place-items-center text-subtle hover:text-muted active:cursor-grabbing',
    'aria-hidden': 'true',
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class RowHandle {}
