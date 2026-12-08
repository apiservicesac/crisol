import { CdkConnectedOverlay, CdkOverlayOrigin } from '@angular/cdk/overlay';
import { ChangeDetectionStrategy, Component, input, signal } from '@angular/core';

/**
 * Odoo's field help: a superscript «?» after a label that shows the help in a popover while pointed at or focused,
 * with the technical name under it (developer mode).
 */
@Component({
  selector: 'crisol-help-tip',
  imports: [CdkConnectedOverlay, CdkOverlayOrigin],
  template: `
    <button
      type="button"
      cdkOverlayOrigin
      #origin="cdkOverlayOrigin"
      class="ml-0.5 cursor-help align-top text-[10px] leading-[1.2] font-semibold text-accent"
      [attr.aria-label]="help() || technicalName()"
      (mouseenter)="open.set(true)"
      (mouseleave)="open.set(false)"
      (focus)="open.set(true)"
      (blur)="open.set(false)"
    >
      ?
    </button>
    <ng-template cdkConnectedOverlay [cdkConnectedOverlayOrigin]="origin" [cdkConnectedOverlayOpen]="open()">
      <div
        class="mt-1 max-w-80 rounded-xl border border-line bg-surface px-3 py-2 text-sm shadow-overlay"
        role="tooltip"
      >
        @if (help()) {
          <p>{{ help() }}</p>
        }
        @if (technicalName()) {
          <p class="font-mono text-xs text-muted" [class.mt-1]="help()">{{ technicalName() }}</p>
        }
      </div>
    </ng-template>
  `,
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class HelpTip {
  readonly help = input('');
  readonly technicalName = input('');
  protected readonly open = signal(false);
}
