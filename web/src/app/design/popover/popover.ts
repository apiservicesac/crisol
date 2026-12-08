import { ChangeDetectionStrategy, Component, computed, input, model } from '@angular/core';

export type PopoverAlign = 'start' | 'end';

/**
 * A popover under its trigger (place both in a `relative` wrapper): 12 pixel corners, a hairline and the overlay
 * shadow, 4 pixels below. A click outside or Escape closes it. Its content brings its own padding.
 */
@Component({
  selector: 'crisol-popover',
  template: `@if (open()) {
    <div class="fixed inset-0 z-20" aria-hidden="true" (click)="open.set(false)"></div>
    <div role="dialog" [class]="panelClasses()" [attr.aria-label]="label()" (keydown.escape)="open.set(false)">
      <ng-content />
    </div>
  }`,
  host: { class: 'contents', '(document:keydown.escape)': 'open.set(false)' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class Popover {
  readonly open = model(false);
  readonly label = input.required<string>();
  readonly align = input<PopoverAlign>('start');
  readonly width = input('min-w-45');

  protected readonly panelClasses = computed(
    () =>
      `absolute top-full z-30 mt-1 max-h-[min(70vh,520px)] animate-pop-in overflow-auto rounded-xl border border-line ` +
      `bg-surface text-base font-normal text-ink shadow-overlay ${this.width()} ` +
      (this.align() === 'end' ? 'right-0 origin-top-right' : 'left-0 origin-top-left'),
  );
}
