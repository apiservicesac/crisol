import { Directive, input } from '@angular/core';

@Directive({
  selector: '[crisolTooltip]',
  host: {
    '[attr.title]': 'crisolTooltip()',
    '[attr.aria-description]': 'crisolTooltip()',
  },
})
export class Tooltip {
  readonly crisolTooltip = input.required<string>();
}
