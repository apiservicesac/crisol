import { Injectable, signal } from '@angular/core';

@Injectable({ providedIn: 'root' })
export class Viewport {
  private readonly phoneQuery = matchMedia('(max-width: 767.98px)');
  readonly isPhone = signal(this.phoneQuery.matches);

  constructor() {
    this.phoneQuery.addEventListener('change', (event) => {
      this.isPhone.set(event.matches);
    });
  }
}
