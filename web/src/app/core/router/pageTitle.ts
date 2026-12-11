import { Injectable, inject } from '@angular/core';
import { Title } from '@angular/platform-browser';

@Injectable({ providedIn: 'root' })
export class PageTitle {
  static readonly brand = 'Crisol';
  private readonly title = inject(Title);

  show(screen: string | null): void {
    this.title.setTitle(screen ? `${screen} - ${PageTitle.brand}` : PageTitle.brand);
  }
}
