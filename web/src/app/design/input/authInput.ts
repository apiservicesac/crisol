import { Directive } from '@angular/core';

/** The boxed 38 pixel field of the sign-in pages: a hairline box that darkens under the pointer, accent on focus. */
@Directive({
  selector: 'input[crisolAuthInput]',
  host: {
    class:
      'h-9.5 w-full min-w-0 rounded-md border border-line-strong bg-surface px-2.5 text-base text-ink outline-none ' +
      'transition-[border-color,box-shadow] duration-120 ease-out placeholder:text-placeholder ' +
      'hover:border-[color-mix(in_srgb,var(--color-ink)_28%,var(--color-line-strong))] focus:border-accent ' +
      'focus:shadow-focus aria-invalid:border-[color-mix(in_srgb,var(--color-danger)_60%,var(--color-line-strong))]',
  },
})
export class AuthInput {}
