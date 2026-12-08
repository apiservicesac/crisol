import { Directive } from '@angular/core';

/** The label above a field of the login and password pages. */
@Directive({
  selector: 'label[crisolFieldLabel]',
  host: { class: 'mb-1.5 block text-sm font-medium' },
})
export class FieldLabel {}
