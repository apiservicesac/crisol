import { Directive } from '@angular/core';

@Directive({
  selector: 'input[crisolSearchInput]',
  host: {
    class:
      'h-full min-w-15 flex-1 border-0 bg-transparent px-0.5 outline-none placeholder:text-placeholder ' +
      'focus-visible:shadow-none',
  },
})
export class SearchInput {}
