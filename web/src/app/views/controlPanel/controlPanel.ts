import { ChangeDetectionStrategy, Component, computed, input } from '@angular/core';

@Component({
  selector: 'crisol-control-panel',
  template: `
    <div class="flex min-h-control min-w-0 items-center gap-2"><ng-content select="[panelStart]" /></div>
    <div class="hidden min-w-0 md:block"><ng-content select="[panelCenter]" /></div>
    <div class="ml-auto flex items-center justify-end gap-2"><ng-content select="[panelEnd]" /></div>
  `,
  host: { '[class]': 'classes()' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ControlPanel {
  readonly centerWidth = input<'search' | 'auto'>('search');

  protected readonly classes = computed(
    () =>
      'relative flex shrink-0 flex-wrap items-center gap-2 px-3 pt-2.5 pb-3 md:grid md:gap-3 md:px-4 ' +
      (this.centerWidth() === 'search'
        ? 'md:grid-cols-[minmax(0,1fr)_minmax(280px,464px)_minmax(0,1fr)]'
        : 'md:grid-cols-[minmax(0,1fr)_auto_minmax(0,1fr)]'),
  );
}
