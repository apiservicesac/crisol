import { Injectable, inject } from '@angular/core';
import { Title } from '@angular/platform-browser';

/** The browser tab's title: the screen shown (the action, the record) before the brand, as Odoo's. */
@Injectable({ providedIn: 'root' })
export class PageTitle {
  static readonly brand = 'Crisol';
  private readonly title = inject(Title);

  show(screen: string | null): void {
    this.title.setTitle(screen ? `${screen} - ${PageTitle.brand}` : PageTitle.brand);
  }
}
