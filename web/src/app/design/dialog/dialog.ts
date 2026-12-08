import { ChangeDetectionStrategy, Component, input } from '@angular/core';

/** Frame of a modal opened with the CDK `Dialog` service: title, body and an actions row, the primary one first on the left, as Odoo. */
@Component({
  selector: 'crisol-dialog',
  template: `
    <h2 class="px-5 pt-5 text-lg font-semibold" [id]="titleId()">{{ title() }}</h2>
    <div class="px-5 pt-2 pb-5 text-base text-muted"><ng-content /></div>
    <div class="flex flex-wrap justify-start gap-2 border-t border-line bg-sunken px-5 py-3">
      <ng-content select="[dialogActions]" />
    </div>
  `,
  host: { class: 'block dialog-sm overflow-hidden rounded-lg bg-surface shadow-overlay' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class Dialog {
  readonly title = input.required<string>();
  readonly titleId = input<string | null>(null);
}
