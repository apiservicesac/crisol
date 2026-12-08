import { Directive } from '@angular/core';

/** The text input inside a `crisol-search-box`: no frame of its own, it takes the remaining width. */
@Directive({
  selector: 'input[crisolSearchInput]',
  host: { class: 'min-w-0 flex-1 bg-transparent outline-none placeholder:text-subtle' },
})
export class SearchInput {}
