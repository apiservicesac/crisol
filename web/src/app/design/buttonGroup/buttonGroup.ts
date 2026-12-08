import { ChangeDetectionStrategy, Component, computed, input } from '@angular/core';

/**
 * Icon buttons joined in one hairline box (the pager, the view switcher): 34 pixels each (36 with `wide`), split by
 * hairlines, the pressed one (`aria-pressed`) tinted, a disabled one faded.
 */
@Component({
  selector: 'crisol-button-group',
  template: `<ng-content />`,
  host: { role: 'group', '[class]': 'classes()' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ButtonGroup {
  private static readonly classes =
    'inline-flex h-control overflow-hidden rounded-md border border-line-strong bg-surface ' +
    '[&>button]:grid [&>button]:h-full [&>button]:place-items-center [&>button]:border-0 [&>button]:bg-transparent ' +
    '[&>button]:text-ink [&>button]:transition-colors [&>button]:duration-120 [&>button:hover]:bg-sunken ' +
    '[&>button+button]:border-l [&>button+button]:border-line-strong [&>button[aria-pressed=true]]:bg-hover-strong ' +
    '[&>button:disabled]:cursor-default [&>button:disabled]:bg-transparent [&>button:disabled]:text-subtle ' +
    '[&>button:disabled]:opacity-40';

  readonly wide = input(false);

  protected readonly classes = computed(
    () => `${ButtonGroup.classes} ${this.wide() ? '[&>button]:w-9' : '[&>button]:w-8.5'}`,
  );
}
