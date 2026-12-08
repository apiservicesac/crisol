import { CdkConnectedOverlay, CdkOverlayOrigin } from '@angular/cdk/overlay';
import { ChangeDetectionStrategy, Component, input, signal } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import type { ArchElement } from '../../core/api/types/viewArch';
import { IconButton } from '../../design/iconButton/iconButton';
import { FormNode } from './nodes/formNode';

/** On a phone, the form header's buttons after the first, as Odoo's: a «⋯» button opening them one under another. */
@Component({
  selector: 'crisol-header-overflow',
  imports: [CdkConnectedOverlay, CdkOverlayOrigin, FormNode, IconButton, TranslocoPipe],
  template: `
    <button
      crisol-icon-button
      type="button"
      cdkOverlayOrigin
      #origin="cdkOverlayOrigin"
      icon="more"
      variant="light"
      [label]="'form.moreActions' | transloco"
      [attr.aria-expanded]="open()"
      (click)="open.set(!open())"
    ></button>
    <ng-template
      cdkConnectedOverlay
      [cdkConnectedOverlayOrigin]="origin"
      [cdkConnectedOverlayOpen]="open()"
      (overlayOutsideClick)="open.set(false)"
      (detach)="open.set(false)"
    >
      <div
        class="mt-1 flex w-56 flex-col items-stretch gap-1 animate-pop-in rounded-xl border border-line bg-surface p-2 shadow-overlay [&_button]:w-full"
        (click)="open.set(false)"
        (keydown.escape)="open.set(false)"
        role="presentation"
      >
        @for (button of buttons(); track $index) {
          <crisol-form-node [node]="button" />
        }
      </div>
    </ng-template>
  `,
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class HeaderOverflow {
  readonly buttons = input.required<ArchElement[]>();
  protected readonly open = signal(false);
}
